//! The shared decoder for encoded requests (C1, steps 1 to 5 of the check
//! order). The command line tool and the browser bridge both call it, so they
//! cannot diverge (BR1.1 to BR1.5, BR1.7, NFR10.8, NFR10.16).
//!
//! The order is fixed and stops at the first problem: size, UTF-8, JSON
//! validity of the whole document, the nesting-depth limit, repeated keys (at
//! any depth), root object, version, (from 0.2) the operation, unknown fields,
//! then the shape of each field in the contract's fixed order with the spelling
//! of integer tokens checked before any number conversion.
//!
//! **Contract 0.2.** A `0.1` request is read exactly as before, and `operation`
//! is an unknown field in it. A `0.2` request may name its operation (step 3b;
//! `grid` when omitted), and the unknown-field and shape checks then follow the
//! operation's own fields. The decoder stops at step 5: it keeps the entries of
//! `points` and `sampleRates` as supplied, and an exact integer as canonical
//! text of any length, so the counts, the ranges, a zero denominator and the
//! `2^127 - 1` bound are step 6 value checks that `EngineApi` owns. Each step
//! runs over every point before the next starts, so the order of the faults is
//! the order of the steps, and within a step the lowest index is found first.
//! An error found after step 3 identifies a supported version carries that
//! version; an error before that carries `0.1` (D2).
//!
//! **Contract 0.3.** The operations a request may name depend on its version
//! ([`ContractVersion::operations`]): `locate` and `offset` exist from `0.3`
//! only, so a `0.2` request that names one is refused at step 3b exactly as it
//! always was, and a `0.1` request still has an unknown field `operation`. The
//! entries of `times` and `items` are read like the entries of `points`: kept
//! as supplied, their exact integers as canonical text (a duration's numerator
//! as canonical signed text), and their counts, ranges, units and bounds are
//! step 6 value checks.
//!
//! **Contract 0.4.** `phase`, `unphase`, `coincidence`, `window` and `count`
//! exist from `0.4` only (a `0.3` request that names one keeps the `0.3`
//! `allowed-value` error, a `0.2` request the `0.2` one, and a `0.1` request an
//! unknown field `operation`). Step 4 checks the fields the operation defines,
//! then the nested objects in order (`window`; `cycleLength` and its `amount`;
//! the entries of `cycleLengths`; `anchor` and its form; the entries of
//! `points` or `items`). Step 5 reads, in the field table's order, an instant
//! (exactly one of a coordinate, a frame with an optional remainder, and
//! seconds, judged before its parts: `item-form`), a cycle length, a window,
//! and the `cycle` and `phase` of an `unphase` item. The ranges and counts
//! (the window's order and endpoint and size, a cycle length above zero, a
//! phase below 1, the units, `assign`, the counts of `cycleLengths`, `points`
//! and `items`, the range of `count`), the bar and origin of a position,
//! `unit-mix` and every bound are step 6 and 7 checks for the engine.
//!
//! **Contract 0.7.** Every operation may carry `changes` (an unknown field at
//! 0.1 to 0.6; [`ContractVersion::timeline_changes`] is the one gate). It is
//! read after `sampleRate` and before the operation's own fields. Unlike the
//! other lists, the decoder judges the written form of each entry's `tempo`,
//! `meter` and `beatGrouping` with the rules of the top-level members of the same
//! name (see the `changes` module), so that the first fault is found in the
//! documented order: the count, then each entry in order.
//!
//! **Contract 0.8.** `pulses` and `pulse-count` exist from `0.8` only. Step 4
//! checks their nested objects in the order `window`, `cycleLength` and its
//! `amount`, `anchor` and its form; step 5 reads the timeline, `window`,
//! `cycleLength`, the optional `anchor`, `assign` and (`pulses` only)
//! `frameRounding`. `divisions` is an unknown field in both. The values (a
//! cycle length above zero, the anchor's limits, the window and the count) are
//! the engine's.
//!
//! **Nesting depth.** Depth is the number of JSON objects and arrays open at
//! the same time. The root value (the request's top-level object) is depth 1,
//! each object or array inside another adds 1, and scalars add no level. At
//! most [`limits::JSON_NESTING_DEPTH`] (64) levels are accepted; level 65 is
//! `limit-exceeded` with the limit name `json-nesting-depth`. A document that is
//! not valid JSON is `not-json` however deep it is, and valid JSON is never
//! called `not-json` because of its depth: validity and depth are both read by
//! the iterative reader in [`crate::scan`] before anything recursive runs, so
//! no input can overflow the stack.
//!
//! `serde_json` then hands back each value's exact text (`RawValue`) for the
//! documents within the limit. The decoder builds a small tree from those
//! texts, so repeated keys can be seen (a JSON map would silently keep the
//! last) and integer tokens keep their spelling and size.

use std::collections::HashSet;

use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::value::RawValue;

use crate::error::ContractError;
use crate::limits;
use crate::messages::{Expected, ValueKind};
use crate::number::WholeNumber;
use crate::request::{
    AnyRequest, CoincidenceRequest, CoordinateInput, CountRequest, CycleLengthInput, DurationInput,
    ExactText, FractionInput, GridRequest, InstantInput, LocateRequest, Meter, OffsetItem,
    OffsetRequest, Operation, PhaseRequest, PulseCountRequest, PulsesRequest, ReexpressPoint,
    ReexpressRequest, ResolveRequest, SignedExactText, SignedFractionInput, Tempo, TimeInput,
    TimelineChange, UnphaseItem, UnphaseRequest, WindowRequest, WindowSpec,
};
use crate::scan;
use crate::version::{ContractVersion, PositionDomain};

mod changes;

/// The fields of a `0.1` request, in the order of the checks.
const ROOT_FIELDS: [&str; 9] = [
    "version",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "startBar",
    "barCount",
    "divisions",
    "frameRounding",
];
/// The fields of a `0.2` grid request: the `0.1` fields and `operation`.
const GRID_FIELDS: [&str; 10] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "startBar",
    "barCount",
    "divisions",
    "frameRounding",
];
const RESOLVE_FIELDS: [&str; 9] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "points",
    "divisions",
    "frameRounding",
];
const REEXPRESS_FIELDS: [&str; 9] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "points",
    "sampleRates",
    "frameRounding",
];
const LOCATE_FIELDS: [&str; 9] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "times",
    "divisions",
    "frameRounding",
];
const OFFSET_FIELDS: [&str; 9] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "items",
    "divisions",
    "frameRounding",
];
const WINDOW_FIELDS: [&str; 10] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "window",
    "divisions",
    "assign",
    "frameRounding",
];
const COUNT_FIELDS: [&str; 9] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "window",
    "divisions",
    "assign",
];
const PHASE_FIELDS: [&str; 9] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "cycleLength",
    "anchor",
    "points",
];
const UNPHASE_FIELDS: [&str; 11] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "cycleLength",
    "anchor",
    "items",
    "divisions",
    "frameRounding",
];
const COINCIDENCE_FIELDS: [&str; 11] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "cycleLengths",
    "anchor",
    "count",
    "divisions",
    "frameRounding",
];
/// The fields of a `pulses` request (0.8): no `divisions`.
const PULSES_FIELDS: [&str; 11] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "window",
    "cycleLength",
    "anchor",
    "assign",
    "frameRounding",
];
/// The fields of a `pulse-count` request (0.8): a `pulses` request without
/// `frameRounding`.
const PULSE_COUNT_FIELDS: [&str; 10] = [
    "version",
    "operation",
    "tempo",
    "meter",
    "beatGrouping",
    "sampleRate",
    "window",
    "cycleLength",
    "anchor",
    "assign",
];
const TEMPO_FIELDS: [&str; 3] = ["value", "note", "dotted"];
const METER_FIELDS: [&str; 2] = ["numerator", "denominator"];
const COORDINATE_FIELDS: [&str; 3] = ["bar", "span", "fraction"];
const FRACTION_FIELDS: [&str; 2] = ["numerator", "denominator"];
const REEXPRESS_POINT_FIELDS: [&str; 3] = ["coordinate", "frame", "remainder"];
const TIME_FIELDS: [&str; 3] = ["frame", "remainder", "seconds"];
const OFFSET_ITEM_FIELDS: [&str; 2] = ["from", "by"];
const DURATION_FIELDS: [&str; 2] = ["amount", "unit"];
const WINDOW_SPEC_FIELDS: [&str; 2] = ["firstFrame", "endFrameExclusive"];
const INSTANT_FIELDS: [&str; 4] = ["coordinate", "frame", "remainder", "seconds"];
const UNPHASE_ITEM_FIELDS: [&str; 2] = ["cycle", "phase"];

type Members = [(String, Node)];

/// One JSON value. A number keeps its exact token text.
#[derive(Debug)]
enum Node {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(Vec<Node>),
    Object(Vec<(String, Node)>),
}

impl Node {
    const fn kind(&self) -> ValueKind {
        match self {
            Self::Null => ValueKind::Nothing,
            Self::Bool(_) => ValueKind::TrueOrFalse,
            Self::Number(_) => ValueKind::Number,
            Self::Text(_) => ValueKind::Text,
            Self::List(_) => ValueKind::List,
            Self::Object(_) => ValueKind::Object,
        }
    }
}

enum ParseFailure {
    NotJson,
    /// Valid JSON, nested beyond [`limits::JSON_NESTING_DEPTH`].
    TooDeep,
    DuplicateKey(String),
}

/// The members of one JSON object, as the exact text of each value, in
/// document order and with any repeats kept.
struct RawMembers(Vec<(String, Box<RawValue>)>);

impl<'de> Deserialize<'de> for RawMembers {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Collect;

        impl<'de> Visitor<'de> for Collect {
            type Value = RawMembers;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawMembers, A::Error> {
                let mut members = Vec::new();
                while let Some(entry) = map.next_entry::<String, Box<RawValue>>()? {
                    members.push(entry);
                }
                Ok(RawMembers(members))
            }
        }

        deserializer.deserialize_map(Collect)
    }
}

/// `open` counts this object among the containers open around its members.
fn parse_object(raw: &str, open: usize) -> Result<Node, ParseFailure> {
    let RawMembers(members) = serde_json::from_str(raw).map_err(|_| ParseFailure::NotJson)?;
    let mut seen = HashSet::new();
    let mut parsed = Vec::with_capacity(members.len());
    for (key, value) in members {
        // Check the key before descending, so the earliest repeat in the
        // document is the one reported.
        if !seen.insert(key.clone()) {
            return Err(ParseFailure::DuplicateKey(key));
        }
        let node = parse_value(value.get(), open)?;
        parsed.push((key, node));
    }
    Ok(Node::Object(parsed))
}

/// `open` is the number of objects and arrays already open around `raw` (0 for
/// the root value). The document was measured before this runs, so the depth
/// check here is a guard that keeps the recursion bounded, never the reason a
/// document is refused.
fn parse_value(raw: &str, open: usize) -> Result<Node, ParseFailure> {
    let first = raw.as_bytes().first();
    if matches!(first, Some(b'{' | b'[')) && open + 1 > limits::JSON_NESTING_DEPTH {
        return Err(ParseFailure::TooDeep);
    }
    match first {
        Some(b'{') => parse_object(raw, open + 1),
        Some(b'[') => {
            let items: Vec<Box<RawValue>> =
                serde_json::from_str(raw).map_err(|_| ParseFailure::NotJson)?;
            let nodes = items
                .iter()
                .map(|item| parse_value(item.get(), open + 1))
                .collect::<Result<Vec<Node>, ParseFailure>>()?;
            Ok(Node::List(nodes))
        }
        Some(b'"') => serde_json::from_str(raw)
            .map(Node::Text)
            .map_err(|_| ParseFailure::NotJson),
        Some(b't') => Ok(Node::Bool(true)),
        Some(b'f') => Ok(Node::Bool(false)),
        Some(b'n') => Ok(Node::Null),
        Some(_) => Ok(Node::Number(raw.to_owned())),
        None => Err(ParseFailure::NotJson),
    }
}

/// Steps 2 and 3: the text must be one valid JSON document within the nesting
/// limit, with no repeated key.
fn parse_document(text: &str) -> Result<Node, ParseFailure> {
    // The iterative reader validates the whole document (and refuses anything
    // after it) and measures its depth before any of it is interpreted, so
    // neither a very deep document nor an invalid one is ever walked.
    match scan::nesting_depth(text) {
        None => return Err(ParseFailure::NotJson),
        Some(depth) if depth > limits::JSON_NESTING_DEPTH => return Err(ParseFailure::TooDeep),
        Some(_) => {}
    }
    let whole: Box<RawValue> = serde_json::from_str(text).map_err(|_| ParseFailure::NotJson)?;
    parse_value(whole.get(), 0)
}

fn member<'a>(members: &'a Members, key: &str) -> Option<&'a Node> {
    members
        .iter()
        .find_map(|(name, node)| (name == key).then_some(node))
}

fn required<'a>(members: &'a Members, key: &str, path: &str) -> Result<&'a Node, ContractError> {
    member(members, key).ok_or_else(|| ContractError::required(path))
}

fn text(node: &Node, path: &str) -> Result<String, ContractError> {
    match node {
        Node::Text(value) => Ok(value.clone()),
        other => Err(ContractError::wrong_type(
            path,
            Expected::Text,
            other.kind(),
        )),
    }
}

fn boolean(node: &Node, path: &str) -> Result<bool, ContractError> {
    match node {
        Node::Bool(value) => Ok(*value),
        other => Err(ContractError::wrong_type(
            path,
            Expected::TrueOrFalse,
            other.kind(),
        )),
    }
}

/// An integer field: the token's spelling is checked before any conversion.
fn whole_number(node: &Node, path: &str) -> Result<WholeNumber, ContractError> {
    match node {
        Node::Number(token) => {
            WholeNumber::parse(token).ok_or_else(|| ContractError::whole_number(path))
        }
        other => Err(ContractError::wrong_type(
            path,
            Expected::WholeNumber,
            other.kind(),
        )),
    }
}

fn object<'a>(node: &'a Node, path: &str) -> Result<&'a Members, ContractError> {
    match node {
        Node::Object(members) => Ok(members),
        other => Err(ContractError::wrong_type(
            path,
            Expected::Object,
            other.kind(),
        )),
    }
}

fn whole_numbers(node: &Node, path: &str) -> Result<Vec<WholeNumber>, ContractError> {
    let Node::List(items) = node else {
        return Err(ContractError::wrong_type(path, Expected::List, node.kind()));
    };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| whole_number(item, &format!("{path}[{index}]")))
        .collect()
}

/// Step 3: the version.
fn check_version(root: &Members) -> Result<ContractVersion, ContractError> {
    let node = required(root, "version", "version")?;
    let requested = text(node, "version")?;
    let version = ContractVersion::parse(&requested)
        .ok_or_else(|| ContractError::version_format(&requested))?;
    if version.is_supported() {
        Ok(version)
    } else {
        Err(ContractError::unsupported_version(&requested))
    }
}

/// Step 3b (from 0.2): the operation. It is optional and defaults to `grid`; a
/// value that is not text, `null` included, is `wrong-type`, and other text that
/// the request's version does not define is `allowed-value`, with that
/// version's own set in the message.
fn read_operation(root: &Members, version: &ContractVersion) -> Result<Operation, ContractError> {
    match member(root, "operation") {
        None => Ok(Operation::Grid),
        Some(Node::Text(name)) => Operation::from_name(name)
            .filter(|operation| version.operations().contains(operation))
            .ok_or_else(|| ContractError::operation_allowed_value_in(version)),
        Some(other) => Err(ContractError::wrong_type(
            "operation",
            Expected::Text,
            other.kind(),
        )),
    }
}

/// The first member of `members` that is not in `allowed`, as an
/// `unknown-field` error with the path `prefix` + the key. A `grid` request
/// (every `0.1` request included) gets the `0.1` wording, and `resolve` and
/// `reexpress` name the operation.
fn reject_unknown(
    members: &Members,
    allowed: &[&str],
    prefix: &str,
    operation: Operation,
) -> Result<(), ContractError> {
    match members
        .iter()
        .find(|(key, _)| !allowed.contains(&key.as_str()))
    {
        Some((key, _)) => Err(ContractError::unknown_field_for(
            operation,
            &format!("{prefix}{key}"),
        )),
        None => Ok(()),
    }
}

/// A coordinate object (a `resolve` point, or the `coordinate` of a `reexpress`
/// point) and its `fraction`; `prefix` ends with a dot.
fn reject_unknown_in_coordinate(
    node: &Node,
    prefix: &str,
    operation: Operation,
) -> Result<(), ContractError> {
    if let Node::Object(fields) = node {
        reject_unknown(fields, &COORDINATE_FIELDS, prefix, operation)?;
        if let Some(Node::Object(fraction)) = member(fields, "fraction") {
            reject_unknown(
                fraction,
                &FRACTION_FIELDS,
                &format!("{prefix}fraction."),
                operation,
            )?;
        }
    }
    Ok(())
}

/// Each entry of `points` that is an object, in order, followed by its nested
/// objects (`fraction`; or, in `reexpress`, `coordinate` with its `fraction`,
/// then `remainder`). An entry or a list of the wrong type is a step 5 fault.
fn reject_unknown_in_points(root: &Members, operation: Operation) -> Result<(), ContractError> {
    let Some(Node::List(points)) = member(root, "points") else {
        return Ok(());
    };
    for (index, point) in points.iter().enumerate() {
        let path = format!("points[{index}].");
        match operation {
            Operation::Grid
            | Operation::Locate
            | Operation::Offset
            | Operation::Phase
            | Operation::Unphase
            | Operation::Coincidence
            | Operation::Window
            | Operation::Count
            | Operation::Pulses
            | Operation::PulseCount => {}
            Operation::Resolve => reject_unknown_in_coordinate(point, &path, operation)?,
            Operation::Reexpress => {
                let Node::Object(fields) = point else {
                    continue;
                };
                reject_unknown(fields, &REEXPRESS_POINT_FIELDS, &path, operation)?;
                if let Some(coordinate) = member(fields, "coordinate") {
                    reject_unknown_in_coordinate(
                        coordinate,
                        &format!("{path}coordinate."),
                        operation,
                    )?;
                }
                if let Some(Node::Object(remainder)) = member(fields, "remainder") {
                    reject_unknown(
                        remainder,
                        &FRACTION_FIELDS,
                        &format!("{path}remainder."),
                        operation,
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// A fraction object nested in an entry, named `name` (`remainder`, `seconds`,
/// `fraction`, `amount`); `prefix` is the entry's path with a dot.
fn reject_unknown_in_named_fraction(
    fields: &Members,
    name: &str,
    prefix: &str,
    operation: Operation,
) -> Result<(), ContractError> {
    if let Some(Node::Object(fraction)) = member(fields, name) {
        reject_unknown(
            fraction,
            &FRACTION_FIELDS,
            &format!("{prefix}{name}."),
            operation,
        )?;
    }
    Ok(())
}

/// Each entry of `times` (`locate`) that is an object, in order, followed by its
/// `remainder` or `seconds` (contract 0.3).
fn reject_unknown_in_times(root: &Members, operation: Operation) -> Result<(), ContractError> {
    let Some(Node::List(times)) = member(root, "times") else {
        return Ok(());
    };
    for (index, time) in times.iter().enumerate() {
        let Node::Object(fields) = time else {
            continue;
        };
        let path = format!("times[{index}].");
        reject_unknown(fields, &TIME_FIELDS, &path, operation)?;
        reject_unknown_in_named_fraction(fields, "remainder", &path, operation)?;
        reject_unknown_in_named_fraction(fields, "seconds", &path, operation)?;
    }
    Ok(())
}

/// Each entry of `items` (`offset`) that is an object, in order, followed by its
/// `from`, the `fraction` of `from`, then `by` and its `amount` (contract 0.3).
fn reject_unknown_in_items(root: &Members, operation: Operation) -> Result<(), ContractError> {
    let Some(Node::List(items)) = member(root, "items") else {
        return Ok(());
    };
    for (index, item) in items.iter().enumerate() {
        let Node::Object(fields) = item else {
            continue;
        };
        let path = format!("items[{index}].");
        reject_unknown(fields, &OFFSET_ITEM_FIELDS, &path, operation)?;
        if let Some(from) = member(fields, "from") {
            reject_unknown_in_coordinate(from, &format!("{path}from."), operation)?;
        }
        if let Some(Node::Object(by)) = member(fields, "by") {
            let by_path = format!("{path}by.");
            reject_unknown(by, &DURATION_FIELDS, &by_path, operation)?;
            reject_unknown_in_named_fraction(by, "amount", &by_path, operation)?;
        }
    }
    Ok(())
}

/// Step 4 for the nested parts of a 0.4 request: the `window` object (contract
/// 0.4).
fn reject_unknown_in_window(root: &Members, operation: Operation) -> Result<(), ContractError> {
    if let Some(Node::Object(window)) = member(root, "window") {
        reject_unknown(window, &WINDOW_SPEC_FIELDS, "window.", operation)?;
    }
    Ok(())
}

/// A cycle length object (`cycleLength`, or an entry of `cycleLengths`) and its
/// `amount`; `prefix` is its path with a dot.
fn reject_unknown_in_cycle_length(
    node: &Node,
    prefix: &str,
    operation: Operation,
) -> Result<(), ContractError> {
    if let Node::Object(fields) = node {
        // A cycle length has the two fields of a duration: `amount` and `unit`.
        reject_unknown(fields, &DURATION_FIELDS, prefix, operation)?;
        reject_unknown_in_named_fraction(fields, "amount", prefix, operation)?;
    }
    Ok(())
}

/// An instant object (the `anchor`, or an entry of `points` in `phase`): its
/// own fields, then its `coordinate` with the coordinate's `fraction`, then its
/// `remainder` and its `seconds`; `prefix` is its path with a dot.
fn reject_unknown_in_instant(
    node: &Node,
    prefix: &str,
    operation: Operation,
) -> Result<(), ContractError> {
    if let Node::Object(fields) = node {
        reject_unknown(fields, &INSTANT_FIELDS, prefix, operation)?;
        if let Some(coordinate) = member(fields, "coordinate") {
            reject_unknown_in_coordinate(coordinate, &format!("{prefix}coordinate."), operation)?;
        }
        reject_unknown_in_named_fraction(fields, "remainder", prefix, operation)?;
        reject_unknown_in_named_fraction(fields, "seconds", prefix, operation)?;
    }
    Ok(())
}

/// The `anchor` of `phase`, `unphase` and `coincidence`.
fn reject_unknown_in_anchor(root: &Members, operation: Operation) -> Result<(), ContractError> {
    match member(root, "anchor") {
        Some(anchor) => reject_unknown_in_instant(anchor, "anchor.", operation),
        None => Ok(()),
    }
}

/// The `cycleLength` of `phase` and `unphase`.
fn reject_unknown_in_the_cycle_length(
    root: &Members,
    operation: Operation,
) -> Result<(), ContractError> {
    match member(root, "cycleLength") {
        Some(cycle) => reject_unknown_in_cycle_length(cycle, "cycleLength.", operation),
        None => Ok(()),
    }
}

/// Each entry of `points` in a `phase` request, in order: an instant.
fn reject_unknown_in_instants(root: &Members, operation: Operation) -> Result<(), ContractError> {
    let Some(Node::List(points)) = member(root, "points") else {
        return Ok(());
    };
    for (index, point) in points.iter().enumerate() {
        reject_unknown_in_instant(point, &format!("points[{index}]."), operation)?;
    }
    Ok(())
}

/// Each entry of `items` in an `unphase` request that is an object, in order,
/// followed by its `phase` fraction.
fn reject_unknown_in_unphase_items(
    root: &Members,
    operation: Operation,
) -> Result<(), ContractError> {
    let Some(Node::List(items)) = member(root, "items") else {
        return Ok(());
    };
    for (index, item) in items.iter().enumerate() {
        let Node::Object(fields) = item else {
            continue;
        };
        let path = format!("items[{index}].");
        reject_unknown(fields, &UNPHASE_ITEM_FIELDS, &path, operation)?;
        reject_unknown_in_named_fraction(fields, "phase", &path, operation)?;
    }
    Ok(())
}

/// Each entry of `cycleLengths` in a `coincidence` request, in order.
fn reject_unknown_in_cycle_lengths(
    root: &Members,
    operation: Operation,
) -> Result<(), ContractError> {
    let Some(Node::List(cycles)) = member(root, "cycleLengths") else {
        return Ok(());
    };
    for (index, cycle) in cycles.iter().enumerate() {
        reject_unknown_in_cycle_length(cycle, &format!("cycleLengths[{index}]."), operation)?;
    }
    Ok(())
}

/// Step 4: a field the version does not define, at any depth. The root is
/// checked first, in document order, then `tempo` and `meter`; from `0.2` then
/// each entry of `points`, in order, with its nested objects; from `0.3` the
/// entries of `times` (`locate`) or `items` (`offset`) in the same way; from
/// `0.4` the nested objects of the new operations, in the order of their field
/// table (`window`; `cycleLength` and its `amount`; the entries of
/// `cycleLengths`; `anchor` and its form; the entries of `points` or `items`
/// and their parts). In a `0.1` request the defined fields are the `0.1` ones,
/// so `operation` is unknown.
fn check_unknown_fields(
    root: &Members,
    version: &ContractVersion,
    operation: Operation,
) -> Result<(), ContractError> {
    let allowed: &[&str] = match (version.is_0_1(), operation) {
        (true, _) => &ROOT_FIELDS,
        (false, Operation::Grid) => &GRID_FIELDS,
        (false, Operation::Resolve) => &RESOLVE_FIELDS,
        (false, Operation::Reexpress) => &REEXPRESS_FIELDS,
        (false, Operation::Locate) => &LOCATE_FIELDS,
        (false, Operation::Offset) => &OFFSET_FIELDS,
        (false, Operation::Phase) => &PHASE_FIELDS,
        (false, Operation::Unphase) => &UNPHASE_FIELDS,
        (false, Operation::Coincidence) => &COINCIDENCE_FIELDS,
        (false, Operation::Window) => &WINDOW_FIELDS,
        (false, Operation::Count) => &COUNT_FIELDS,
        (false, Operation::Pulses) => &PULSES_FIELDS,
        (false, Operation::PulseCount) => &PULSE_COUNT_FIELDS,
    };
    // From 0.7 `changes` is a member of every operation; before it, it is an
    // unknown field like any other (the one place a version selects this is
    // `ContractVersion::timeline_changes`).
    let changes_allowed = version.timeline_changes();
    let defined = |key: &str| allowed.contains(&key) || (changes_allowed && key == "changes");
    if let Some((key, _)) = root.iter().find(|(key, _)| !defined(key)) {
        return Err(ContractError::unknown_field_for(operation, key));
    }
    if let Some(Node::Object(tempo)) = member(root, "tempo") {
        reject_unknown(tempo, &TEMPO_FIELDS, "tempo.", operation)?;
    }
    if let Some(Node::Object(meter)) = member(root, "meter") {
        reject_unknown(meter, &METER_FIELDS, "meter.", operation)?;
    }
    match operation {
        Operation::Grid => Ok(()),
        Operation::Resolve | Operation::Reexpress => reject_unknown_in_points(root, operation),
        Operation::Locate => reject_unknown_in_times(root, operation),
        Operation::Offset => reject_unknown_in_items(root, operation),
        Operation::Window | Operation::Count => reject_unknown_in_window(root, operation),
        Operation::Pulses | Operation::PulseCount => {
            reject_unknown_in_window(root, operation)?;
            reject_unknown_in_the_cycle_length(root, operation)?;
            reject_unknown_in_anchor(root, operation)
        }
        Operation::Phase => {
            reject_unknown_in_the_cycle_length(root, operation)?;
            reject_unknown_in_anchor(root, operation)?;
            reject_unknown_in_instants(root, operation)
        }
        Operation::Unphase => {
            reject_unknown_in_the_cycle_length(root, operation)?;
            reject_unknown_in_anchor(root, operation)?;
            reject_unknown_in_unphase_items(root, operation)
        }
        Operation::Coincidence => {
            reject_unknown_in_cycle_lengths(root, operation)?;
            reject_unknown_in_anchor(root, operation)
        }
    }
}

fn read_tempo(root: &Members, prefix: &str) -> Result<Tempo, ContractError> {
    let tempo_path = format!("{prefix}tempo");
    let value_path = format!("{tempo_path}.value");
    let note_path = format!("{tempo_path}.note");
    let dotted_path = format!("{tempo_path}.dotted");
    let tempo = object(required(root, "tempo", &tempo_path)?, &tempo_path)?;
    let value = text(required(tempo, "value", &value_path)?, &value_path)?;
    let note = text(required(tempo, "note", &note_path)?, &note_path)?;
    let dotted = match member(tempo, "dotted") {
        Some(node) => boolean(node, &dotted_path)?,
        None => false,
    };
    Ok(Tempo {
        value,
        note,
        dotted,
    })
}

fn read_meter(root: &Members, prefix: &str) -> Result<Meter, ContractError> {
    let meter_path = format!("{prefix}meter");
    let numerator_path = format!("{meter_path}.numerator");
    let denominator_path = format!("{meter_path}.denominator");
    let meter = object(required(root, "meter", &meter_path)?, &meter_path)?;
    let numerator = whole_number(
        required(meter, "numerator", &numerator_path)?,
        &numerator_path,
    )?;
    let denominator = whole_number(
        required(meter, "denominator", &denominator_path)?,
        &denominator_path,
    )?;
    Ok(Meter {
        numerator,
        denominator,
    })
}

/// A `beatGrouping` list, read at `prefix` (empty at the top level, an entry's
/// `changes[i].` in `changes`).
fn read_beat_grouping(root: &Members, prefix: &str) -> Result<Vec<WholeNumber>, ContractError> {
    let path = format!("{prefix}beatGrouping");
    whole_numbers(required(root, "beatGrouping", &path)?, &path)
}

/// The timeline fields every operation shares, in their fixed order: from 0.7
/// the `changes` come last, straight after `sampleRate`.
struct Timeline {
    tempo: Tempo,
    meter: Meter,
    beat_grouping: Vec<WholeNumber>,
    sample_rate: WholeNumber,
    changes: Vec<TimelineChange>,
}

fn read_timeline(
    root: &Members,
    version: &ContractVersion,
    operation: Operation,
) -> Result<Timeline, ContractError> {
    let tempo = read_tempo(root, "")?;
    let meter = read_meter(root, "")?;
    let beat_grouping = read_beat_grouping(root, "")?;
    let sample_rate = whole_number(required(root, "sampleRate", "sampleRate")?, "sampleRate")?;
    let changes = if version.timeline_changes() {
        match changes::read_changes(root, operation, version.tempo_forms()) {
            Ok(changes) => changes,
            // A fault in the top-level definition comes before a fault in
            // `changes`: it is the one the engine reports first.
            Err(error) => {
                changes::check_top_level(
                    &tempo,
                    &meter,
                    &beat_grouping,
                    &sample_rate,
                    version.tempo_forms(),
                )?;
                return Err(error);
            }
        }
    } else {
        Vec::new()
    };
    Ok(Timeline {
        tempo,
        meter,
        beat_grouping,
        sample_rate,
        changes,
    })
}

/// The optional `frameRounding`, last in every operation.
fn read_frame_rounding(root: &Members) -> Result<Option<String>, ContractError> {
    match member(root, "frameRounding") {
        Some(node) => Ok(Some(text(node, "frameRounding")?)),
        None => Ok(None),
    }
}

/// Step 5 for a grid request: the shape of each field, in the contract's fixed
/// order.
fn read_grid(version: ContractVersion, root: &Members) -> Result<GridRequest, ContractError> {
    let timeline = read_timeline(root, &version, Operation::Grid)?;
    let start_bar = whole_number(required(root, "startBar", "startBar")?, "startBar")?;
    let bar_count = whole_number(required(root, "barCount", "barCount")?, "barCount")?;
    let divisions = whole_numbers(required(root, "divisions", "divisions")?, "divisions")?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(GridRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        start_bar,
        bar_count,
        divisions,
        frame_rounding,
    })
}

/// An exact integer of a `0.2` request: canonical decimal text, kept at any
/// length. Text in another spelling is `decimal-text`; anything that is not
/// text is `wrong-type`.
fn exact_text(node: &Node, path: &str) -> Result<ExactText, ContractError> {
    match node {
        Node::Text(value) => {
            ExactText::parse(value).ok_or_else(|| ContractError::decimal_text(path))
        }
        other => Err(ContractError::wrong_type(
            path,
            Expected::Text,
            other.kind(),
        )),
    }
}

/// A frame, or another position written as a whole number of frames: signed
/// canonical text from 0.6 ([`PositionDomain::Signed`]), canonical unsigned text
/// (`decimal-text` for a sign) before it.
fn position_text(
    node: &Node,
    path: &str,
    domain: PositionDomain,
) -> Result<SignedExactText, ContractError> {
    match domain {
        PositionDomain::Signed => signed_exact_text(node, path),
        PositionDomain::NonNegative => exact_text(node, path).map(SignedExactText::from),
    }
}

/// An amount of seconds: a signed numerator from 0.6, an unsigned one before it.
fn read_seconds(
    node: &Node,
    path: &str,
    domain: PositionDomain,
) -> Result<SignedFractionInput, ContractError> {
    match domain {
        PositionDomain::Signed => read_signed_fraction(node, path),
        PositionDomain::NonNegative => {
            read_fraction(node, path).map(|fraction| SignedFractionInput {
                numerator: SignedExactText::from(fraction.numerator),
                denominator: fraction.denominator,
            })
        }
    }
}

fn list<'a>(node: &'a Node, path: &str) -> Result<&'a [Node], ContractError> {
    match node {
        Node::List(items) => Ok(items),
        other => Err(ContractError::wrong_type(
            path,
            Expected::List,
            other.kind(),
        )),
    }
}

/// A fraction object: the numerator, then the denominator.
fn read_fraction(node: &Node, path: &str) -> Result<FractionInput, ContractError> {
    let fields = object(node, path)?;
    let numerator_path = format!("{path}.numerator");
    let denominator_path = format!("{path}.denominator");
    let numerator = exact_text(
        required(fields, "numerator", &numerator_path)?,
        &numerator_path,
    )?;
    let denominator = exact_text(
        required(fields, "denominator", &denominator_path)?,
        &denominator_path,
    )?;
    Ok(FractionInput {
        numerator,
        denominator,
    })
}

/// A coordinate object: `bar`, `span`, then `fraction` with its parts.
fn read_coordinate(node: &Node, path: &str) -> Result<CoordinateInput, ContractError> {
    let fields = object(node, path)?;
    let bar_path = format!("{path}.bar");
    let span_path = format!("{path}.span");
    let fraction_path = format!("{path}.fraction");
    let bar = whole_number(required(fields, "bar", &bar_path)?, &bar_path)?;
    let span = whole_number(required(fields, "span", &span_path)?, &span_path)?;
    let fraction = read_fraction(
        required(fields, "fraction", &fraction_path)?,
        &fraction_path,
    )?;
    Ok(CoordinateInput {
        bar,
        span,
        fraction,
    })
}

/// A `reexpress` point: exactly one of `{ coordinate }` and
/// `{ frame, remainder? }`, judged before the parts of the form.
fn read_reexpress_point(
    node: &Node,
    path: &str,
    domain: PositionDomain,
) -> Result<ReexpressPoint, ContractError> {
    let fields = object(node, path)?;
    match (
        member(fields, "coordinate"),
        member(fields, "frame"),
        member(fields, "remainder"),
    ) {
        (Some(coordinate), None, None) => Ok(ReexpressPoint::Coordinate(read_coordinate(
            coordinate,
            &format!("{path}.coordinate"),
        )?)),
        (None, Some(frame), remainder) => {
            let frame_path = format!("{path}.frame");
            let frame = position_text(frame, &frame_path, domain)?;
            let remainder = match remainder {
                Some(node) => Some(read_fraction(node, &format!("{path}.remainder"))?),
                None => None,
            };
            Ok(ReexpressPoint::Frame { frame, remainder })
        }
        _ => Err(ContractError::item_form(path)),
    }
}

/// Step 5 for `resolve`: the timeline, then `points` and each entry, then the
/// optional `divisions` and `frameRounding`.
fn read_resolve(version: ContractVersion, root: &Members) -> Result<ResolveRequest, ContractError> {
    let timeline = read_timeline(root, &version, Operation::Resolve)?;
    let points = list(required(root, "points", "points")?, "points")?
        .iter()
        .enumerate()
        .map(|(index, point)| read_coordinate(point, &format!("points[{index}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let divisions = read_optional_divisions(root)?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(ResolveRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        points,
        divisions,
        frame_rounding,
    })
}

/// Step 5 for `reexpress`: the timeline, then `points` and each entry, then
/// `sampleRates` and each entry, then the optional `frameRounding`.
fn read_reexpress(
    version: ContractVersion,
    root: &Members,
) -> Result<ReexpressRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Reexpress)?;
    let points = list(required(root, "points", "points")?, "points")?
        .iter()
        .enumerate()
        .map(|(index, point)| read_reexpress_point(point, &format!("points[{index}]"), domain))
        .collect::<Result<Vec<_>, _>>()?;
    let sample_rates = whole_numbers(required(root, "sampleRates", "sampleRates")?, "sampleRates")?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(ReexpressRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        points,
        sample_rates,
        frame_rounding,
    })
}

/// A signed exact integer of a `0.3` request: canonical decimal text with an
/// optional leading `-`, kept at any length. Text in another spelling (`-0`,
/// `+1`, a leading zero) is `decimal-text`; anything that is not text is
/// `wrong-type`.
fn signed_exact_text(node: &Node, path: &str) -> Result<SignedExactText, ContractError> {
    match node {
        Node::Text(value) => {
            SignedExactText::parse(value).ok_or_else(|| ContractError::signed_decimal_text(path))
        }
        other => Err(ContractError::wrong_type(
            path,
            Expected::Text,
            other.kind(),
        )),
    }
}

/// A signed fraction object: the numerator, then the denominator.
fn read_signed_fraction(node: &Node, path: &str) -> Result<SignedFractionInput, ContractError> {
    let fields = object(node, path)?;
    let numerator_path = format!("{path}.numerator");
    let denominator_path = format!("{path}.denominator");
    let numerator = signed_exact_text(
        required(fields, "numerator", &numerator_path)?,
        &numerator_path,
    )?;
    let denominator = exact_text(
        required(fields, "denominator", &denominator_path)?,
        &denominator_path,
    )?;
    Ok(SignedFractionInput {
        numerator,
        denominator,
    })
}

/// A `locate` time: exactly one of `{ frame, remainder? }` and `{ seconds }`,
/// judged before the parts of the form (`item-form` at the time).
fn read_time(node: &Node, path: &str, domain: PositionDomain) -> Result<TimeInput, ContractError> {
    let fields = object(node, path)?;
    match (
        member(fields, "frame"),
        member(fields, "remainder"),
        member(fields, "seconds"),
    ) {
        (Some(frame), remainder, None) => {
            let frame = position_text(frame, &format!("{path}.frame"), domain)?;
            let remainder = match remainder {
                Some(node) => Some(read_fraction(node, &format!("{path}.remainder"))?),
                None => None,
            };
            Ok(TimeInput::Frame { frame, remainder })
        }
        (None, None, Some(seconds)) => Ok(TimeInput::Seconds(read_seconds(
            seconds,
            &format!("{path}.seconds"),
            domain,
        )?)),
        _ => Err(ContractError::item_form(path)),
    }
}

/// The `by` of an `offset` item: the `amount`, then the `unit`, which is kept as
/// written (whether it is one of the five is a value check).
fn read_duration(node: &Node, path: &str) -> Result<DurationInput, ContractError> {
    let fields = object(node, path)?;
    let amount_path = format!("{path}.amount");
    let unit_path = format!("{path}.unit");
    let amount = read_signed_fraction(required(fields, "amount", &amount_path)?, &amount_path)?;
    let unit = text(required(fields, "unit", &unit_path)?, &unit_path)?;
    Ok(DurationInput { amount, unit })
}

/// One `offset` item: `from`, then `by`.
fn read_offset_item(node: &Node, path: &str) -> Result<OffsetItem, ContractError> {
    let fields = object(node, path)?;
    let from_path = format!("{path}.from");
    let by_path = format!("{path}.by");
    let from = read_coordinate(required(fields, "from", &from_path)?, &from_path)?;
    let by = read_duration(required(fields, "by", &by_path)?, &by_path)?;
    Ok(OffsetItem { from, by })
}

/// The optional `divisions` of `resolve`, `locate` and `offset`.
fn read_optional_divisions(root: &Members) -> Result<Vec<WholeNumber>, ContractError> {
    match member(root, "divisions") {
        Some(node) => whole_numbers(node, "divisions"),
        None => Ok(Vec::new()),
    }
}

/// Step 5 for `locate`: the timeline, then `times` and each entry, then the
/// optional `divisions` and `frameRounding`.
fn read_locate(version: ContractVersion, root: &Members) -> Result<LocateRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Locate)?;
    let times = list(required(root, "times", "times")?, "times")?
        .iter()
        .enumerate()
        .map(|(index, time)| read_time(time, &format!("times[{index}]"), domain))
        .collect::<Result<Vec<_>, _>>()?;
    let divisions = read_optional_divisions(root)?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(LocateRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        times,
        divisions,
        frame_rounding,
    })
}

/// Step 5 for `offset`: the timeline, then `items` and each entry, then the
/// optional `divisions` and `frameRounding`.
fn read_offset(version: ContractVersion, root: &Members) -> Result<OffsetRequest, ContractError> {
    let timeline = read_timeline(root, &version, Operation::Offset)?;
    let items = list(required(root, "items", "items")?, "items")?
        .iter()
        .enumerate()
        .map(|(index, item)| read_offset_item(item, &format!("items[{index}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let divisions = read_optional_divisions(root)?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(OffsetRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        items,
        divisions,
        frame_rounding,
    })
}

/// An instant (the `anchor`, or an entry of `points` in `phase`, from 0.4):
/// exactly one of `{ coordinate }`, `{ frame, remainder? }` and `{ seconds }`,
/// judged before the parts of the form (`item-form` at the instant). The parts
/// are then read in order: the coordinate's `bar`, `span` and `fraction`; the
/// `frame` and its `remainder`; the `seconds`.
fn read_instant(
    node: &Node,
    path: &str,
    domain: PositionDomain,
) -> Result<InstantInput, ContractError> {
    let fields = object(node, path)?;
    match (
        member(fields, "coordinate"),
        member(fields, "frame"),
        member(fields, "remainder"),
        member(fields, "seconds"),
    ) {
        (Some(coordinate), None, None, None) => {
            read_coordinate(coordinate, &format!("{path}.coordinate")).map(InstantInput::Coordinate)
        }
        (None, Some(frame), remainder, None) => {
            let frame = position_text(frame, &format!("{path}.frame"), domain)?;
            let remainder = match remainder {
                Some(node) => Some(read_fraction(node, &format!("{path}.remainder"))?),
                None => None,
            };
            Ok(InstantInput::Frame { frame, remainder })
        }
        (None, None, None, Some(seconds)) => {
            read_seconds(seconds, &format!("{path}.seconds"), domain).map(InstantInput::Seconds)
        }
        _ => Err(ContractError::instant_item_form(path)),
    }
}

/// The optional `anchor` of `phase`, `unphase` and `coincidence`.
fn read_anchor(
    root: &Members,
    domain: PositionDomain,
) -> Result<Option<InstantInput>, ContractError> {
    match member(root, "anchor") {
        Some(node) => read_instant(node, "anchor", domain).map(Some),
        None => Ok(None),
    }
}

/// A cycle length (`cycleLength`, or an entry of `cycleLengths`): the `amount`
/// (an unsigned fraction: numerator, then denominator), then the `unit`, which
/// is kept as written (whether it is one of the five is a value check).
fn read_cycle_length(node: &Node, path: &str) -> Result<CycleLengthInput, ContractError> {
    let fields = object(node, path)?;
    let amount_path = format!("{path}.amount");
    let unit_path = format!("{path}.unit");
    let amount = read_fraction(required(fields, "amount", &amount_path)?, &amount_path)?;
    let unit = text(required(fields, "unit", &unit_path)?, &unit_path)?;
    Ok(CycleLengthInput { amount, unit })
}

/// The `window` of `window` and `count`: `firstFrame`, then
/// `endFrameExclusive`, each canonical decimal text.
fn read_window_spec(root: &Members, domain: PositionDomain) -> Result<WindowSpec, ContractError> {
    let window = object(required(root, "window", "window")?, "window")?;
    let first_path = "window.firstFrame";
    let end_path = "window.endFrameExclusive";
    let first_frame = position_text(
        required(window, "firstFrame", first_path)?,
        first_path,
        domain,
    )?;
    let end_frame_exclusive = position_text(
        required(window, "endFrameExclusive", end_path)?,
        end_path,
        domain,
    )?;
    Ok(WindowSpec {
        first_frame,
        end_frame_exclusive,
    })
}

/// The optional `assign` of `window` and `count`, kept as written (whether it
/// is `time` or `nearest-frame` is a value check).
fn read_assign(root: &Members) -> Result<Option<String>, ContractError> {
    match member(root, "assign") {
        Some(node) => Ok(Some(text(node, "assign")?)),
        None => Ok(None),
    }
}

/// Step 5 for `window`: the timeline, then `window`, the optional `divisions`,
/// `assign` and `frameRounding`.
fn read_window(version: ContractVersion, root: &Members) -> Result<WindowRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Window)?;
    let window = read_window_spec(root, domain)?;
    let divisions = read_optional_divisions(root)?;
    let assign = read_assign(root)?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(WindowRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        window,
        divisions,
        assign,
        frame_rounding,
    })
}

/// Step 5 for `count`: the timeline, then `window`, the optional `divisions`
/// and `assign` (it has no `frameRounding`).
fn read_count(version: ContractVersion, root: &Members) -> Result<CountRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Count)?;
    let window = read_window_spec(root, domain)?;
    let divisions = read_optional_divisions(root)?;
    let assign = read_assign(root)?;
    Ok(CountRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        window,
        divisions,
        assign,
    })
}

/// Step 5 for `pulses`: the timeline (`changes` included), then `window`,
/// `cycleLength`, the optional `anchor`, the optional `assign` and the optional
/// `frameRounding`.
fn read_pulses(version: ContractVersion, root: &Members) -> Result<PulsesRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Pulses)?;
    let window = read_window_spec(root, domain)?;
    let cycle_length =
        read_cycle_length(required(root, "cycleLength", "cycleLength")?, "cycleLength")?;
    let anchor = read_anchor(root, domain)?;
    let assign = read_assign(root)?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(PulsesRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        window,
        cycle_length,
        anchor,
        assign,
        frame_rounding,
    })
}

/// Step 5 for `pulse-count`: as `pulses`, without `frameRounding`.
fn read_pulse_count(
    version: ContractVersion,
    root: &Members,
) -> Result<PulseCountRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::PulseCount)?;
    let window = read_window_spec(root, domain)?;
    let cycle_length =
        read_cycle_length(required(root, "cycleLength", "cycleLength")?, "cycleLength")?;
    let anchor = read_anchor(root, domain)?;
    let assign = read_assign(root)?;
    Ok(PulseCountRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        window,
        cycle_length,
        anchor,
        assign,
    })
}

/// Step 5 for `phase`: the timeline, then `cycleLength`, the optional `anchor`,
/// then `points` and each instant.
fn read_phase(version: ContractVersion, root: &Members) -> Result<PhaseRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Phase)?;
    let cycle_length =
        read_cycle_length(required(root, "cycleLength", "cycleLength")?, "cycleLength")?;
    let anchor = read_anchor(root, domain)?;
    let points = list(required(root, "points", "points")?, "points")?
        .iter()
        .enumerate()
        .map(|(index, point)| read_instant(point, &format!("points[{index}]"), domain))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PhaseRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        cycle_length,
        anchor,
        points,
    })
}

/// One `unphase` item: the `cycle` (signed canonical text), then the `phase`
/// (an unsigned fraction: numerator, then denominator).
fn read_unphase_item(node: &Node, path: &str) -> Result<UnphaseItem, ContractError> {
    let fields = object(node, path)?;
    let cycle_path = format!("{path}.cycle");
    let phase_path = format!("{path}.phase");
    let cycle = signed_exact_text(required(fields, "cycle", &cycle_path)?, &cycle_path)?;
    let phase = read_fraction(required(fields, "phase", &phase_path)?, &phase_path)?;
    Ok(UnphaseItem { cycle, phase })
}

/// Step 5 for `unphase`: the timeline, then `cycleLength`, the optional
/// `anchor`, `items` and each entry, then the optional `divisions` and
/// `frameRounding`.
fn read_unphase(version: ContractVersion, root: &Members) -> Result<UnphaseRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Unphase)?;
    let cycle_length =
        read_cycle_length(required(root, "cycleLength", "cycleLength")?, "cycleLength")?;
    let anchor = read_anchor(root, domain)?;
    let items = list(required(root, "items", "items")?, "items")?
        .iter()
        .enumerate()
        .map(|(index, item)| read_unphase_item(item, &format!("items[{index}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let divisions = read_optional_divisions(root)?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(UnphaseRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        cycle_length,
        anchor,
        items,
        divisions,
        frame_rounding,
    })
}

/// Step 5 for `coincidence`: the timeline, then `cycleLengths` and each entry,
/// the optional `anchor`, `count`, `divisions` and `frameRounding`.
fn read_coincidence(
    version: ContractVersion,
    root: &Members,
) -> Result<CoincidenceRequest, ContractError> {
    let domain = version.position_domain();
    let timeline = read_timeline(root, &version, Operation::Coincidence)?;
    let cycle_lengths = list(
        required(root, "cycleLengths", "cycleLengths")?,
        "cycleLengths",
    )?
    .iter()
    .enumerate()
    .map(|(index, cycle)| read_cycle_length(cycle, &format!("cycleLengths[{index}]")))
    .collect::<Result<Vec<_>, _>>()?;
    let anchor = read_anchor(root, domain)?;
    let count = match member(root, "count") {
        Some(node) => Some(whole_number(node, "count")?),
        None => None,
    };
    let divisions = read_optional_divisions(root)?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(CoincidenceRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        changes: timeline.changes,
        cycle_lengths,
        anchor,
        count,
        divisions,
        frame_rounding,
    })
}

/// Steps 1 to 3: the size, the document and the version. It returns the
/// identified version and the root object's members.
fn open(input: &[u8]) -> Result<(ContractVersion, Vec<(String, Node)>), ContractError> {
    if input.len() > limits::REQUEST_BYTES {
        return Err(ContractError::request_bytes());
    }
    if input.is_empty() {
        return Err(ContractError::empty_input());
    }
    let document = std::str::from_utf8(input).map_err(|_| ContractError::not_utf8())?;
    let root = parse_document(document).map_err(|failure| match failure {
        ParseFailure::NotJson => ContractError::not_json(),
        ParseFailure::TooDeep => ContractError::json_nesting_depth(),
        ParseFailure::DuplicateKey(key) => ContractError::duplicate_key(&key),
    })?;
    let Node::Object(members) = root else {
        return Err(ContractError::not_an_object());
    };
    let version = check_version(&members)?;
    Ok((version, members))
}

/// Steps 1 to 5 for a request of any operation; with `grid_only` a request of
/// version `0.2` or later that names another operation is refused at step 3b.
fn decode(input: &[u8], grid_only: bool) -> Result<AnyRequest, ContractError> {
    let (version, root) = open(input)?;
    if version.is_0_1() {
        // A 0.1 request is the grid request it always was: `operation` is an
        // unknown field, and every error carries 0.1.
        check_unknown_fields(&root, &version, Operation::Grid)?;
        return read_grid(version, &root).map(AnyRequest::Grid);
    }
    // From here the version is identified: every error carries it (D2).
    let identified = version.clone();
    let carry = |error: ContractError| error.at_version(&identified);
    let operation = read_operation(&root, &version).map_err(carry)?;
    if grid_only && operation != Operation::Grid {
        return Err(carry(ContractError::operation_allowed_value_in(&version)));
    }
    check_unknown_fields(&root, &version, operation).map_err(carry)?;
    let request = match operation {
        Operation::Grid => read_grid(version, &root).map(AnyRequest::Grid),
        Operation::Resolve => read_resolve(version, &root).map(AnyRequest::Resolve),
        Operation::Reexpress => read_reexpress(version, &root).map(AnyRequest::Reexpress),
        Operation::Locate => read_locate(version, &root).map(AnyRequest::Locate),
        Operation::Offset => read_offset(version, &root).map(AnyRequest::Offset),
        Operation::Phase => read_phase(version, &root).map(AnyRequest::Phase),
        Operation::Unphase => read_unphase(version, &root).map(AnyRequest::Unphase),
        Operation::Coincidence => read_coincidence(version, &root).map(AnyRequest::Coincidence),
        Operation::Window => read_window(version, &root).map(AnyRequest::Window),
        Operation::Count => read_count(version, &root).map(AnyRequest::Count),
        Operation::Pulses => read_pulses(version, &root).map(AnyRequest::Pulses),
        Operation::PulseCount => read_pulse_count(version, &root).map(AnyRequest::PulseCount),
    };
    request.map_err(carry)
}

/// Decodes one encoded request of any operation: the bytes of one UTF-8 JSON
/// document.
///
/// A `0.1` request decodes exactly as [`decode_request`] decodes it, and
/// `operation` is an unknown field in it. A `0.2` or `0.3` request names its
/// operation in `operation` (`grid` when omitted, step 3b), and then its
/// operation's own fields are checked, unknown fields first and shapes second.
/// The operations a request may name depend on its version: `locate` and
/// `offset` exist from `0.3` only, so a `0.2` request that names one is refused
/// with the `0.2` `allowed-value` error, whatever else it holds.
///
/// The decoder stops at step 5. It keeps every entry of `points`, `times`,
/// `items` and `sampleRates`, and every exact integer as canonical text of any
/// length, so the counts, the ranges, the units and the `2^127 - 1` bound are
/// for `EngineApi`.
///
/// # Errors
/// The first problem found, as one [`ContractError`] (BR1.7). It carries the
/// request's version once that is identified as a supported one, and `0.1`
/// before.
pub fn decode_any_request(input: &[u8]) -> Result<AnyRequest, ContractError> {
    decode(input, false)
}

/// Decodes one encoded **grid** request: the bytes of one UTF-8 JSON document.
///
/// The byte limit is checked here too, so a caller that has the whole input in
/// hand cannot skip it; the command line tool also enforces it while reading,
/// so it never holds an oversized input.
///
/// A `0.2` or `0.3` grid request (`operation` omitted or `"grid"`) decodes to
/// the same request type; a request of those versions that names another
/// operation is refused with `allowed-value` on `operation`, because this is
/// the grid-only entry (use [`decode_any_request`] for the others). A `0.1`
/// request is read exactly as it always was.
///
/// # Errors
/// The first problem found, as one [`ContractError`] (BR1.7): `limit-exceeded`
/// for size or for nesting deeper than 64 levels, `malformed-request`,
/// `invalid-field` or `unsupported-version`.
pub fn decode_request(input: &[u8]) -> Result<GridRequest, ContractError> {
    match decode(input, true)? {
        AnyRequest::Grid(request) => Ok(request),
        // Unreachable by construction (the grid-only decode refuses the other
        // operations first); an error, never a panic.
        AnyRequest::Resolve(_)
        | AnyRequest::Reexpress(_)
        | AnyRequest::Locate(_)
        | AnyRequest::Offset(_)
        | AnyRequest::Phase(_)
        | AnyRequest::Unphase(_)
        | AnyRequest::Coincidence(_)
        | AnyRequest::Window(_)
        | AnyRequest::Count(_)
        | AnyRequest::Pulses(_)
        | AnyRequest::PulseCount(_) => Err(ContractError::operation_allowed_value()),
    }
}
