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
    AnyRequest, CoordinateInput, ExactText, FractionInput, GridRequest, Meter, Operation,
    ReexpressPoint, ReexpressRequest, ResolveRequest, Tempo,
};
use crate::scan;
use crate::version::ContractVersion;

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
const TEMPO_FIELDS: [&str; 3] = ["value", "note", "dotted"];
const METER_FIELDS: [&str; 2] = ["numerator", "denominator"];
const COORDINATE_FIELDS: [&str; 3] = ["bar", "span", "fraction"];
const FRACTION_FIELDS: [&str; 2] = ["numerator", "denominator"];
const REEXPRESS_POINT_FIELDS: [&str; 3] = ["coordinate", "frame", "remainder"];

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
/// value that is not text, `null` included, is `wrong-type`, and other text is
/// `allowed-value`.
fn read_operation(root: &Members) -> Result<Operation, ContractError> {
    match member(root, "operation") {
        None => Ok(Operation::Grid),
        Some(Node::Text(name)) => {
            Operation::from_name(name).ok_or_else(ContractError::operation_allowed_value)
        }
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
            Operation::Grid => {}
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

/// Step 4: a field the version does not define, at any depth. The root is
/// checked first, in document order, then `tempo` and `meter`; from `0.2` then
/// each entry of `points`, in order, with its nested objects. In a `0.1`
/// request the defined fields are the `0.1` ones, so `operation` is unknown.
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
    };
    reject_unknown(root, allowed, "", operation)?;
    if let Some(Node::Object(tempo)) = member(root, "tempo") {
        reject_unknown(tempo, &TEMPO_FIELDS, "tempo.", operation)?;
    }
    if let Some(Node::Object(meter)) = member(root, "meter") {
        reject_unknown(meter, &METER_FIELDS, "meter.", operation)?;
    }
    reject_unknown_in_points(root, operation)
}

fn read_tempo(root: &Members) -> Result<Tempo, ContractError> {
    let tempo = object(required(root, "tempo", "tempo")?, "tempo")?;
    let value = text(required(tempo, "value", "tempo.value")?, "tempo.value")?;
    let note = text(required(tempo, "note", "tempo.note")?, "tempo.note")?;
    let dotted = match member(tempo, "dotted") {
        Some(node) => boolean(node, "tempo.dotted")?,
        None => false,
    };
    Ok(Tempo {
        value,
        note,
        dotted,
    })
}

fn read_meter(root: &Members) -> Result<Meter, ContractError> {
    let meter = object(required(root, "meter", "meter")?, "meter")?;
    let numerator = whole_number(
        required(meter, "numerator", "meter.numerator")?,
        "meter.numerator",
    )?;
    let denominator = whole_number(
        required(meter, "denominator", "meter.denominator")?,
        "meter.denominator",
    )?;
    Ok(Meter {
        numerator,
        denominator,
    })
}

/// The timeline fields every operation shares, in their fixed order.
struct Timeline {
    tempo: Tempo,
    meter: Meter,
    beat_grouping: Vec<WholeNumber>,
    sample_rate: WholeNumber,
}

fn read_timeline(root: &Members) -> Result<Timeline, ContractError> {
    let tempo = read_tempo(root)?;
    let meter = read_meter(root)?;
    let beat_grouping = whole_numbers(
        required(root, "beatGrouping", "beatGrouping")?,
        "beatGrouping",
    )?;
    let sample_rate = whole_number(required(root, "sampleRate", "sampleRate")?, "sampleRate")?;
    Ok(Timeline {
        tempo,
        meter,
        beat_grouping,
        sample_rate,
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
    let timeline = read_timeline(root)?;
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
fn read_reexpress_point(node: &Node, path: &str) -> Result<ReexpressPoint, ContractError> {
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
            let frame = exact_text(frame, &frame_path)?;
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
    let timeline = read_timeline(root)?;
    let points = list(required(root, "points", "points")?, "points")?
        .iter()
        .enumerate()
        .map(|(index, point)| read_coordinate(point, &format!("points[{index}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let divisions = match member(root, "divisions") {
        Some(node) => whole_numbers(node, "divisions")?,
        None => Vec::new(),
    };
    let frame_rounding = read_frame_rounding(root)?;
    Ok(ResolveRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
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
    let timeline = read_timeline(root)?;
    let points = list(required(root, "points", "points")?, "points")?
        .iter()
        .enumerate()
        .map(|(index, point)| read_reexpress_point(point, &format!("points[{index}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let sample_rates = whole_numbers(required(root, "sampleRates", "sampleRates")?, "sampleRates")?;
    let frame_rounding = read_frame_rounding(root)?;
    Ok(ReexpressRequest {
        version,
        tempo: timeline.tempo,
        meter: timeline.meter,
        beat_grouping: timeline.beat_grouping,
        sample_rate: timeline.sample_rate,
        points,
        sample_rates,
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

/// Steps 1 to 5 for a request of any operation; with `grid_only` a `0.2`
/// request that names another operation is refused at step 3b.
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
    let operation = read_operation(&root).map_err(carry)?;
    if grid_only && operation != Operation::Grid {
        return Err(carry(ContractError::operation_allowed_value()));
    }
    check_unknown_fields(&root, &version, operation).map_err(carry)?;
    let request = match operation {
        Operation::Grid => read_grid(version, &root).map(AnyRequest::Grid),
        Operation::Resolve => read_resolve(version, &root).map(AnyRequest::Resolve),
        Operation::Reexpress => read_reexpress(version, &root).map(AnyRequest::Reexpress),
    };
    request.map_err(carry)
}

/// Decodes one encoded request of any operation: the bytes of one UTF-8 JSON
/// document.
///
/// A `0.1` request decodes exactly as [`decode_request`] decodes it, and
/// `operation` is an unknown field in it. A `0.2` request names its operation
/// in `operation` (`grid` when omitted, step 3b), and then its operation's own
/// fields are checked, unknown fields first and shapes second.
///
/// The decoder stops at step 5. It keeps every entry of `points` and
/// `sampleRates`, and every exact integer as canonical text of any length, so
/// the counts, the ranges and the `2^127 - 1` bound are for `EngineApi`.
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
/// A `0.2` grid request (`operation` omitted or `"grid"`) decodes to the same
/// request type; a `0.2` request that names `resolve` or `reexpress` is refused
/// with `allowed-value` on `operation`, because this is the grid-only entry
/// (use [`decode_any_request`] for the others). A `0.1` request is read exactly
/// as it always was.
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
        AnyRequest::Resolve(_) | AnyRequest::Reexpress(_) => {
            Err(ContractError::operation_allowed_value())
        }
    }
}
