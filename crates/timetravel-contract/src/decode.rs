//! The shared decoder for encoded requests (C1, steps 1 to 5 of the check
//! order). The command line tool and the browser bridge both call it, so they
//! cannot diverge (BR1.1 to BR1.5, BR1.7, NFR10.8, NFR10.16).
//!
//! The order is fixed and stops at the first problem: size, UTF-8, JSON
//! validity of the whole document, the nesting-depth limit, repeated keys (at
//! any depth), root object, version, unknown fields, then the shape of each
//! field in the contract's fixed order with the spelling of integer tokens
//! checked before any number conversion.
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
use crate::request::{GridRequest, Meter, Tempo};
use crate::scan;
use crate::version::ContractVersion;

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
const TEMPO_FIELDS: [&str; 3] = ["value", "note", "dotted"];
const METER_FIELDS: [&str; 2] = ["numerator", "denominator"];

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

fn reject_unknown(members: &Members, allowed: &[&str], prefix: &str) -> Result<(), ContractError> {
    match members
        .iter()
        .find(|(key, _)| !allowed.contains(&key.as_str()))
    {
        Some((key, _)) => Err(ContractError::unknown_field(&format!("{prefix}{key}"))),
        None => Ok(()),
    }
}

/// Step 4: a field the version does not define, at any depth. The root is
/// checked first, in document order, then `tempo` and `meter`.
fn check_unknown_fields(root: &Members) -> Result<(), ContractError> {
    reject_unknown(root, &ROOT_FIELDS, "")?;
    if let Some(Node::Object(tempo)) = member(root, "tempo") {
        reject_unknown(tempo, &TEMPO_FIELDS, "tempo.")?;
    }
    if let Some(Node::Object(meter)) = member(root, "meter") {
        reject_unknown(meter, &METER_FIELDS, "meter.")?;
    }
    Ok(())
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

/// Step 5: the shape of each field, in the contract's fixed order.
fn read_request(version: ContractVersion, root: &Members) -> Result<GridRequest, ContractError> {
    let tempo = read_tempo(root)?;
    let meter = read_meter(root)?;
    let beat_grouping = whole_numbers(
        required(root, "beatGrouping", "beatGrouping")?,
        "beatGrouping",
    )?;
    let sample_rate = whole_number(required(root, "sampleRate", "sampleRate")?, "sampleRate")?;
    let start_bar = whole_number(required(root, "startBar", "startBar")?, "startBar")?;
    let bar_count = whole_number(required(root, "barCount", "barCount")?, "barCount")?;
    let divisions = whole_numbers(required(root, "divisions", "divisions")?, "divisions")?;
    let frame_rounding = match member(root, "frameRounding") {
        Some(node) => Some(text(node, "frameRounding")?),
        None => None,
    };
    Ok(GridRequest {
        version,
        tempo,
        meter,
        beat_grouping,
        sample_rate,
        start_bar,
        bar_count,
        divisions,
        frame_rounding,
    })
}

/// Decodes one encoded request: the bytes of one UTF-8 JSON document.
///
/// The byte limit is checked here too, so a caller that has the whole input in
/// hand cannot skip it; the command line tool also enforces it while reading,
/// so it never holds an oversized input.
///
/// # Errors
/// The first problem found, as one [`ContractError`] (BR1.7): `limit-exceeded`
/// for size or for nesting deeper than 64 levels, `malformed-request`,
/// `invalid-field` or `unsupported-version`.
pub fn decode_request(input: &[u8]) -> Result<GridRequest, ContractError> {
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
    let Node::Object(members) = &root else {
        return Err(ContractError::not_an_object());
    };
    let version = check_version(members)?;
    check_unknown_fields(members)?;
    read_request(version, members)
}
