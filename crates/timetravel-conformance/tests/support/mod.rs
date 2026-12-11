//! Shared by the conformance tests: the version table, the seeded generator, the corpus
//! builders and the oracles.
//!
//! Every expectation here comes from the decoder, the engine and the version table below,
//! which is written out as literals from the contract's own version history. Nothing in
//! this module reads a validator's verdict to decide what a document should do, so a
//! schema that drifts cannot move its own expectation.
#![allow(
    dead_code,
    reason = "each test file uses a different part of this shared module"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use jsonschema::Validator;
use serde_json::{Value, json};
use timetravel_contract::{decode_any_request, encode_answer_outcome, encode_error};

pub mod judges;

// ---------------------------------------------------------------------------------------
// The version table (literals; see docs/wire-reference.md, "Which version defines which
// operation", "Positions before bar 1 (from 0.6)" and "Tempo and meter maps (from 0.7)").
// ---------------------------------------------------------------------------------------

/// The minor numbers of the eight contract versions, `0.1` to `0.8`.
pub const MINORS: [u32; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

/// The version in which each operation first exists.
pub const OPERATION_INTRO: [(&str, u32); 12] = [
    ("grid", 1),
    ("resolve", 2),
    ("reexpress", 2),
    ("locate", 3),
    ("offset", 3),
    ("window", 4),
    ("count", 4),
    ("phase", 4),
    ("unphase", 4),
    ("coincidence", 4),
    ("pulses", 8),
    ("pulse-count", 8),
];

/// The version in which a request may carry an `operation` member at all.
pub const OPERATION_MEMBER_INTRO: u32 = 2;
/// The version in which a tempo may be written as a ratio, `p/q`.
pub const RATIO_TEMPO_INTRO: u32 = 5;
/// The version in which positions may lie before bar 1 (a signed frame, a bar below 1).
pub const SIGNED_POSITION_INTRO: u32 = 6;
/// The version in which a request may carry `changes`.
pub const CHANGES_INTRO: u32 = 7;

/// The version in which each kind of outcome document first exists.
pub const KIND_INTRO: [(&str, u32); 13] = [
    ("error", 1),
    ("grid-result", 1),
    ("resolve-result", 2),
    ("reexpress-result", 2),
    ("locate-result", 3),
    ("offset-result", 3),
    ("window-result", 4),
    ("count-result", 4),
    ("phase-result", 4),
    ("unphase-result", 4),
    ("coincidence-result", 4),
    ("pulses-result", 8),
    ("pulse-count-result", 8),
];

/// The version a kind of outcome first exists in, or `None` for a kind that is no outcome.
pub fn kind_intro(kind: &str) -> Option<u32> {
    KIND_INTRO
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, intro)| *intro)
}

/// `0.N` for the minor number `N`.
pub fn version_text(minor: u32) -> String {
    format!("0.{minor}")
}

/// The minor number of a version written `0.N`.
pub fn minor_of(version: &str) -> Option<u32> {
    version.strip_prefix("0.")?.parse().ok()
}

/// The name of the request schema file (without `.schema.json`) of a version.
pub fn request_schema_name(minor: u32) -> String {
    if minor == 1 {
        "grid-request-0.1".to_owned()
    } else {
        format!("request-0.{minor}")
    }
}

/// The name of the outcome schema file (without `.schema.json`) of a version.
pub fn outcome_schema_name(minor: u32) -> String {
    format!("outcome-0.{minor}")
}

/// The names of all sixteen schema files, the table of what the repository must hold.
pub fn all_schema_names() -> Vec<String> {
    let mut names: Vec<String> = MINORS.iter().map(|m| request_schema_name(*m)).collect();
    names.extend(MINORS.iter().map(|m| outcome_schema_name(*m)));
    names
}

// ---------------------------------------------------------------------------------------
// Files and validators
// ---------------------------------------------------------------------------------------

/// The repository root.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Reads and parses one committed schema.
pub fn load_schema(name: &str) -> Value {
    let path = repo_root().join(format!("docs/schema/{name}.schema.json"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: not JSON: {e}"))
}

/// Compiles a schema as Draft-07. With the validator's default features off there is no
/// retriever, so a remote reference fails here rather than reaching for the network.
pub fn build_validator(name: &str, schema: &Value) -> Validator {
    jsonschema::draft7::options()
        .build(schema)
        .unwrap_or_else(|e| panic!("{name}: does not compile: {e}"))
}

/// One deliberate weakening of an in-memory copy of a schema, for the sensitivity checks
/// (`tests/sensitivity.rs`): the corpus checks must notice each one.
pub struct Weakening {
    /// The schema file, without `.schema.json`, such as `request-0.8`.
    pub schema: &'static str,
    /// A JSON Pointer to the node edited.
    pub pointer: &'static str,
    pub edit: Edit,
}

/// What a weakening does at its pointer.
pub enum Edit {
    /// Add a value to the array there (widen an enumeration, add an allowed member).
    Push(Value),
    /// Replace the node there (loosen a bound).
    Set(Value),
    /// Remove an array entry equal to this value (drop a required member).
    RemoveItem(Value),
    /// Remove the member at the pointer (drop `additionalProperties`).
    RemoveMember,
}

impl Weakening {
    fn apply(&self, schema: &mut Value) {
        let missing = || -> ! { panic!("{}: nothing at {}", self.schema, self.pointer) };
        match &self.edit {
            Edit::Push(value) => schema
                .pointer_mut(self.pointer)
                .and_then(Value::as_array_mut)
                .unwrap_or_else(|| missing())
                .push(value.clone()),
            Edit::Set(value) => {
                *schema
                    .pointer_mut(self.pointer)
                    .unwrap_or_else(|| missing()) = value.clone()
            }
            Edit::RemoveItem(value) => {
                let list = schema
                    .pointer_mut(self.pointer)
                    .and_then(Value::as_array_mut)
                    .unwrap_or_else(|| missing());
                let before = list.len();
                list.retain(|item| item != value);
                assert!(
                    list.len() < before,
                    "{}: {value} is not in {}",
                    self.schema,
                    self.pointer
                );
            }
            Edit::RemoveMember => {
                let (parent, key) = self.pointer.rsplit_once('/').unwrap_or_else(|| missing());
                schema
                    .pointer_mut(parent)
                    .and_then(Value::as_object_mut)
                    .and_then(|object| object.remove(key))
                    .unwrap_or_else(|| missing());
            }
        }
    }
}

/// The sixteen compiled validators.
pub struct Validators {
    request: Vec<Validator>,
    outcome: Vec<Validator>,
}

impl Validators {
    /// Compiles every committed schema.
    pub fn load() -> Self {
        Self::load_weakened(&[])
    }

    /// Compiles every committed schema after applying `weakenings` to the in-memory copies
    /// (nothing is written). A weakening that finds nothing to change is a mistake in the
    /// test and panics, so a sensitivity check cannot pass by weakening nothing.
    pub fn load_weakened(weakenings: &[Weakening]) -> Self {
        let mut applied = vec![false; weakenings.len()];
        let mut build = |name: String| {
            let mut schema = load_schema(&name);
            for (index, weakening) in weakenings.iter().enumerate() {
                if weakening.schema == name {
                    weakening.apply(&mut schema);
                    applied[index] = true;
                }
            }
            build_validator(&name, &schema)
        };
        let request: Vec<Validator> = MINORS
            .iter()
            .map(|m| build(request_schema_name(*m)))
            .collect();
        let outcome: Vec<Validator> = MINORS
            .iter()
            .map(|m| build(outcome_schema_name(*m)))
            .collect();
        assert!(
            applied.iter().all(|done| *done),
            "a weakening names a schema that does not exist"
        );
        Self { request, outcome }
    }

    /// The request schema of version `0.minor`.
    pub fn request(&self, minor: u32) -> &Validator {
        &self.request[minor as usize - 1]
    }

    /// The outcome schema of version `0.minor`.
    pub fn outcome(&self, minor: u32) -> &Validator {
        &self.outcome[minor as usize - 1]
    }
}

// ---------------------------------------------------------------------------------------
// The seeded generator
// ---------------------------------------------------------------------------------------

/// A small fixed-seed generator (a 64-bit linear congruential generator, the constants of
/// Knuth's MMIX, as in the engine's `pulses_properties.rs`), so every run sees the same
/// documents.
pub struct Lcg(u64);

impl Lcg {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 11
    }

    /// A number in `0..bound` (`bound` must not be 0).
    pub fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next_u64() % u64::try_from(bound).expect("a small bound"))
            .expect("fits")
    }

    /// One element of a non-empty slice.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

// ---------------------------------------------------------------------------------------
// Findings: all the defects of one test, reported together
// ---------------------------------------------------------------------------------------

/// The defects a test found, so one run shows all of them, not the first.
#[derive(Default)]
pub struct Findings(Vec<String>);

impl Findings {
    pub fn push(&mut self, message: String) {
        self.0.push(message);
    }

    /// How many defects were found.
    pub fn count(&self) -> usize {
        self.0.len()
    }

    /// The first defect found, for a message.
    pub fn first(&self) -> Option<&str> {
        self.0.first().map(String::as_str)
    }

    /// Fails with the count and the first lines when anything was found.
    pub fn assert_none(&self, what: &str) {
        if self.0.is_empty() {
            return;
        }
        let shown: Vec<&str> = self.0.iter().take(25).map(String::as_str).collect();
        panic!(
            "{what}: {} finding(s); first {}:\n  {}",
            self.0.len(),
            shown.len(),
            shown.join("\n  ")
        );
    }
}

/// A short form of a document for a message.
pub fn brief(text: &str) -> String {
    const LIMIT: usize = 160;
    if text.len() <= LIMIT {
        return text.to_owned();
    }
    let mut end = LIMIT;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}... ({} bytes)", &text[..end], text.len())
}

// ---------------------------------------------------------------------------------------
// Request documents and the decoder oracle
// ---------------------------------------------------------------------------------------

/// One request document, as the bytes the decoder reads and, when they are JSON, the value
/// a schema judges.
#[derive(Clone)]
pub struct Doc {
    pub source: String,
    pub bytes: Vec<u8>,
    pub value: Option<Value>,
}

impl Doc {
    pub fn from_bytes(source: String, bytes: Vec<u8>) -> Self {
        let value = serde_json::from_slice(&bytes).ok();
        Self {
            source,
            bytes,
            value,
        }
    }

    pub fn from_value(source: String, value: Value) -> Self {
        Self {
            source,
            bytes: value.to_string().into_bytes(),
            value: Some(value),
        }
    }

    /// The minor number of the version the document names, when it names one as `0.N`.
    pub fn version(&self) -> Option<u32> {
        self.value
            .as_ref()?
            .get("version")?
            .as_str()
            .and_then(minor_of)
    }
}

/// Why the decoder refused a request.
#[derive(Debug, Clone)]
pub struct Refusal {
    pub code: String,
    pub rule: Option<String>,
    pub field: Option<String>,
    pub limit: Option<String>,
}

impl Refusal {
    pub fn describe(&self) -> String {
        format!(
            "{} rule={} field={} limit={}",
            self.code,
            self.rule.as_deref().unwrap_or("-"),
            self.field.as_deref().unwrap_or("-"),
            self.limit.as_deref().unwrap_or("-")
        )
    }
}

fn refusal_of(wire: &Value) -> Refusal {
    let text = |key: &str| wire.get(key).and_then(Value::as_str).map(str::to_owned);
    Refusal {
        code: text("code").unwrap_or_default(),
        rule: text("rule"),
        field: text("field"),
        limit: wire
            .get("limit")
            .and_then(|l| l.get("name"))
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}

/// The decoder's verdict on one request: how it is shaped (members, types, spellings and
/// the version gates the decoder owns), not the value rules the engine applies afterwards.
pub fn decode_verdict(bytes: &[u8]) -> Result<(), Refusal> {
    match decode_any_request(bytes) {
        Ok(_) => Ok(()),
        Err(error) => {
            let wire: Value =
                serde_json::from_str(&encode_error(&error)).expect("an error is JSON");
            Err(refusal_of(&wire))
        }
    }
}

/// The decoder's verdict on a value, read as the compact text of that value.
pub fn decode_value(value: &Value) -> Result<(), Refusal> {
    decode_verdict(value.to_string().as_bytes())
}

/// A copy of a request value that names the version `0.minor`.
pub fn with_version(value: &Value, minor: u32) -> Value {
    let mut copy = value.clone();
    if let Some(object) = copy.as_object_mut() {
        object.insert("version".to_owned(), Value::String(version_text(minor)));
    }
    copy
}

// ---------------------------------------------------------------------------------------
// What a request uses, and the version each use needs (the table, applied)
// ---------------------------------------------------------------------------------------

/// The features a request document uses, each with the version it first exists in. A
/// feature a schema of an earlier version cannot have is what its negatives are made of.
pub fn features(value: &Value) -> Vec<(String, u32)> {
    let mut found = Vec::new();
    if let Some(operation) = value.get("operation") {
        found.push(("operation-member".to_owned(), OPERATION_MEMBER_INTRO));
        if let Some((name, intro)) = operation
            .as_str()
            .and_then(|name| OPERATION_INTRO.iter().find(|(n, _)| *n == name))
        {
            found.push((format!("operation:{name}"), *intro));
        }
    }
    if value.get("changes").is_some() {
        found.push(("changes".to_owned(), CHANGES_INTRO));
    }
    if uses_ratio_tempo(value) {
        found.push(("ratio-tempo".to_owned(), RATIO_TEMPO_INTRO));
    }
    if uses_signed(value, None) {
        found.push(("signed-position".to_owned(), SIGNED_POSITION_INTRO));
    }
    found
}

/// The version a document needs: the latest of its features, and 1 when it has none.
pub fn needed_version(value: &Value) -> u32 {
    features(value)
        .iter()
        .map(|(_, intro)| *intro)
        .max()
        .unwrap_or(1)
}

fn uses_ratio_tempo(value: &Value) -> bool {
    match value {
        Value::Object(members) => {
            let ratio = members
                .get("tempo")
                .and_then(|t| t.get("value"))
                .and_then(Value::as_str)
                .is_some_and(|text| text.contains('/'));
            ratio || members.values().any(uses_ratio_tempo)
        }
        Value::Array(items) => items.iter().any(uses_ratio_tempo),
        _ => false,
    }
}

/// Whether a request writes a position as the signed text of 0.6: a negative frame, window
/// bound or seconds numerator, or a bar below 1. A signed duration amount (`by.amount`)
/// exists from 0.3 and is not one of these.
fn uses_signed(value: &Value, key: Option<&str>) -> bool {
    match value {
        Value::Object(members) => members.iter().any(|(k, v)| {
            let signed_seconds = k == "seconds"
                && v.get("numerator")
                    .and_then(Value::as_str)
                    .is_some_and(|text| text.starts_with('-'));
            signed_seconds || uses_signed(v, Some(k))
        }),
        Value::Array(items) => items.iter().any(|v| uses_signed(v, key)),
        Value::String(text) => {
            text.starts_with('-')
                && matches!(key, Some("frame" | "firstFrame" | "endFrameExclusive"))
        }
        Value::Number(number) => {
            matches!(key, Some("bar" | "startBar")) && number.as_i64().is_some_and(|n| n < 1)
        }
        _ => false,
    }
}

/// The operation a request document names (`grid` when it names none).
pub fn operation_of(value: &Value) -> String {
    value
        .get("operation")
        .and_then(Value::as_str)
        .unwrap_or("grid")
        .to_owned()
}

// ---------------------------------------------------------------------------------------
// The request corpus: existing fixtures, read; pulse cases, built
// ---------------------------------------------------------------------------------------

/// Directories whose `.json` files carry a `request` member (the grid and operation
/// examples), relative to the repository root.
const REQUEST_DIRS: [&str; 20] = [
    "fixtures/grid",
    "fixtures/viewer",
    "fixtures/envelope",
    "fixtures/resolve",
    "fixtures/reexpress",
    "fixtures/locate",
    "fixtures/offset",
    "fixtures/window",
    "fixtures/count",
    "fixtures/phase",
    "fixtures/unphase",
    "fixtures/coincidence",
    "fixtures/contract-0.5/grid",
    "fixtures/contract-0.5/ops",
    "fixtures/contract-0.6/grid",
    "fixtures/contract-0.6/ops",
    "fixtures/contract-0.7/grid",
    "fixtures/contract-0.7/ops",
    "fixtures/contract-0.8/grid",
    "fixtures/contract-0.8/ops",
];

/// Directories whose `.json` files carry a raw `input` (a boundary case and its error).
const RAW_DIRS: [&str; 5] = [
    "fixtures/raw",
    "fixtures/contract-0.5/raw",
    "fixtures/contract-0.6/raw",
    "fixtures/contract-0.7/raw",
    "fixtures/contract-0.8/raw",
];

fn json_files(dir: &str) -> Vec<PathBuf> {
    let path = repo_root().join(dir);
    let mut files: Vec<PathBuf> = fs::read_dir(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
}

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn decode_hex(text: &str) -> Vec<u8> {
    let digits: Vec<u8> = text
        .bytes()
        .map(|b| match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => panic!("not a hex digit: {b}"),
        })
        .collect();
    digits
        .chunks(2)
        .map(|pair| pair[0] * 16 + pair[1])
        .collect()
}

fn relative(path: &Path) -> String {
    let root = repo_root();
    path.strip_prefix(&root)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// The requests of the committed fixtures, read and never written: the matrix, the seeded
/// compatibility variants of 0.2 to 0.7, the grid and operation examples and the raw cases.
pub fn fixture_requests() -> Vec<Doc> {
    let mut docs = Vec::new();
    let mut lines = vec!["fixtures/matrix/requests.jsonl".to_owned()];
    lines.extend((2..=7).map(|n| format!("fixtures/compat/generated-0-{n}.jsonl")));
    for file in lines {
        let text =
            fs::read_to_string(repo_root().join(&file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        for (index, line) in text
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
        {
            docs.push(Doc::from_bytes(
                format!("{file}:{}", index + 1),
                line.as_bytes().to_vec(),
            ));
        }
    }
    for dir in REQUEST_DIRS {
        for path in json_files(dir) {
            let fixture = read_json(&path);
            let request = fixture
                .get("request")
                .unwrap_or_else(|| panic!("{}: no request member", path.display()));
            docs.push(Doc::from_value(relative(&path), request.clone()));
        }
    }
    for dir in RAW_DIRS {
        for path in json_files(dir) {
            let fixture = read_json(&path);
            let input = fixture
                .get("input")
                .unwrap_or_else(|| panic!("{}: no input member", path.display()));
            let bytes = match (input.get("text"), input.get("bytesHex")) {
                (Some(Value::String(text)), _) => text.clone().into_bytes(),
                (_, Some(Value::String(hex))) => decode_hex(hex),
                _ => panic!(
                    "{}: an input with neither text nor bytesHex",
                    path.display()
                ),
            };
            docs.push(Doc::from_bytes(relative(&path), bytes));
        }
    }
    docs
}

/// The expected outcome documents the committed fixtures record, read and never written.
pub fn recorded_outcomes() -> Vec<(String, Value)> {
    let mut found = Vec::new();
    for dir in REQUEST_DIRS.iter().chain(RAW_DIRS.iter()) {
        for path in json_files(dir) {
            let fixture = read_json(&path);
            if let Some(expected) = fixture.get("expected") {
                found.push((relative(&path), expected.clone()));
            }
        }
    }
    found
}

/// Pulse cases (contract 0.8), built here from the plan's A2 shapes and a fixed seed: both
/// operations over the three kinds of timeline (one tempo, a ratio tempo, a tempo and meter
/// change), the five cycle-length units, the four anchor forms, both assignments and windows
/// on either side of the origin.
pub fn pulse_cases() -> Vec<Doc> {
    let timelines = [
        json!({"tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000}),
        json!({"tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100}),
        json!({"tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000,
            "changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]}),
    ];
    let units = ["frames", "seconds", "whole-notes", "bars", "spans"];
    let anchors = [
        None,
        Some(
            json!({"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}),
        ),
        Some(json!({"frame":"0"})),
        Some(json!({"seconds":{"numerator":"3","denominator":"2"}})),
    ];
    let mut rng = Lcg::new(0x0A2_0000_0008);
    let mut docs = Vec::new();
    for operation in ["pulses", "pulse-count"] {
        for index in 0..60 {
            let mut request = rng.pick(&timelines).clone();
            let object = request.as_object_mut().expect("an object");
            object.insert("version".to_owned(), json!("0.8"));
            object.insert("operation".to_owned(), json!(operation));
            let amount = rng.below(9) + 1;
            let denominator = rng.below(8) + 1;
            object.insert(
                "cycleLength".to_owned(),
                json!({"amount":{"numerator":amount.to_string(),"denominator":denominator.to_string()},"unit":rng.pick(&units)}),
            );
            if let Some(anchor) = rng.pick(&anchors) {
                object.insert("anchor".to_owned(), anchor.clone());
            }
            let first = i64::try_from(rng.below(20_000)).expect("small") - 5_000;
            let length = i64::try_from(rng.below(150_000)).expect("small");
            object.insert(
                "window".to_owned(),
                json!({"firstFrame":first.to_string(),"endFrameExclusive":(first + length).to_string()}),
            );
            match rng.below(3) {
                1 => {
                    object.insert("assign".to_owned(), json!("time"));
                }
                2 => {
                    object.insert("assign".to_owned(), json!("nearest-frame"));
                }
                _ => {}
            }
            if operation == "pulses" && rng.below(2) == 0 {
                object.insert("frameRounding".to_owned(), json!("nearest"));
            }
            docs.push(Doc::from_value(
                format!("built:pulse-case-{operation}-{index}"),
                request,
            ));
        }
    }
    docs
}

/// Every request document of the corpus: the fixtures and the built pulse cases.
pub fn request_corpus() -> Vec<Doc> {
    let mut docs = fixture_requests();
    docs.extend(pulse_cases());
    docs
}

/// The library's verdict on a request: the whole path (decode, then every value rule, then
/// the derived values), so it is the oracle for what a request may say, not only for how it
/// is shaped. The answer is computed and dropped.
pub fn library_verdict(bytes: &[u8]) -> Result<(), Refusal> {
    match timetravel_engine::api::answer_any_encoded(bytes) {
        Ok(_) => Ok(()),
        Err(error) => {
            let wire: Value =
                serde_json::from_str(&encode_error(&error)).expect("an error is JSON");
            Err(refusal_of(&wire))
        }
    }
}

/// Whether the library answers a request with a result.
pub fn library_accepts_value(value: &Value) -> bool {
    library_verdict(value.to_string().as_bytes()).is_ok()
}

/// A request the library answers with a result, at the version it names.
pub struct Accepted<'a> {
    pub doc: &'a Doc,
    pub value: &'a Value,
    pub native: u32,
    /// The encoded answer is larger than `HEAVY_ANSWER_BYTES`, so replaying the request at
    /// seven other versions would dominate the run; such a request is checked at its own
    /// version only. The size is a property of the request, not of the machine.
    pub heavy: bool,
}

/// An answer encoded to more than this many bytes marks its request as heavy.
pub const HEAVY_ANSWER_BYTES: usize = 256 * 1024;

/// The corpus documents the library answers with a result, as the canonical compact text of
/// their value (so the spelling the JSON reader normalises, such as `-0`, is judged as the
/// schema sees it).
pub fn accepted_requests(docs: &[Doc]) -> Vec<Accepted<'_>> {
    docs.iter()
        .filter_map(|doc| {
            let value = doc.value.as_ref()?;
            let native = doc.version().filter(|v| MINORS.contains(v))?;
            let answer =
                timetravel_engine::api::answer_any_encoded(value.to_string().as_bytes()).ok()?;
            Some(Accepted {
                doc,
                value,
                native,
                heavy: timetravel_contract::encode_answer(&answer).len() > HEAVY_ANSWER_BYTES,
            })
        })
        .collect()
}

/// The request corpus, built once for all the tests of one test binary.
pub fn shared_corpus() -> &'static [Doc] {
    static CORPUS: std::sync::OnceLock<Vec<Doc>> = std::sync::OnceLock::new();
    CORPUS.get_or_init(request_corpus)
}

/// The library-answered requests of the shared corpus, computed once.
pub fn shared_accepted() -> &'static [Accepted<'static>] {
    static ACCEPTED: std::sync::OnceLock<Vec<Accepted<'static>>> = std::sync::OnceLock::new();
    ACCEPTED.get_or_init(|| accepted_requests(shared_corpus()))
}

/// An answer larger than this is counted and skipped, not validated eight times over.
pub const CAP_BYTES: usize = 512 * 1024;

/// The library's answer to every request of the corpus, the refused ones included, and the
/// number skipped for size. Computed once for all the tests of one test binary.
pub fn shared_answers() -> &'static (Vec<Answered>, usize) {
    static ANSWERS: std::sync::OnceLock<(Vec<Answered>, usize)> = std::sync::OnceLock::new();
    ANSWERS.get_or_init(|| {
        let mut kept = Vec::new();
        let mut skipped = 0_usize;
        for doc in shared_corpus() {
            match answer_of(&doc.source, &doc.bytes, CAP_BYTES) {
                Some(answer) => kept.push(answer),
                None => skipped += 1,
            }
        }
        (kept, skipped)
    })
}

/// Up to `per_group` request values of each operation among the eligible ones, chosen by the
/// seeded generator.
pub fn sample_per_operation<'a>(
    accepted: &'a [Accepted<'a>],
    eligible: impl Fn(&Accepted<'_>) -> bool,
    per_group: usize,
    rng: &mut Lcg,
) -> Vec<&'a Value> {
    let mut groups: BTreeMap<String, Vec<&'a Value>> = BTreeMap::new();
    for item in accepted.iter().filter(|item| eligible(item)) {
        groups
            .entry(operation_of(item.value))
            .or_default()
            .push(item.value);
    }
    let mut chosen = Vec::new();
    for group in groups.values_mut() {
        for _ in 0..per_group.min(group.len()) {
            let index = rng.below(group.len());
            chosen.push(group.swap_remove(index));
        }
    }
    chosen
}

// ---------------------------------------------------------------------------------------
// Structural mutations of a JSON value
// ---------------------------------------------------------------------------------------

/// The JSON Pointer of every node below the root.
pub fn node_pointers(value: &Value) -> Vec<String> {
    fn walk(value: &Value, prefix: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(members) => {
                for (key, child) in members {
                    let pointer = format!("{prefix}/{}", key.replace('~', "~0").replace('/', "~1"));
                    out.push(pointer.clone());
                    walk(child, &pointer, out);
                }
            }
            Value::Array(items) => {
                for (index, child) in items.iter().enumerate() {
                    let pointer = format!("{prefix}/{index}");
                    out.push(pointer.clone());
                    walk(child, &pointer, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(value, "", &mut out);
    out
}

/// The JSON Pointer of every object node, the root (`""`) included.
pub fn object_pointers(value: &Value) -> Vec<String> {
    let mut out = vec![String::new()];
    out.extend(
        node_pointers(value)
            .into_iter()
            .filter(|p| value.pointer(p).is_some_and(Value::is_object)),
    );
    out
}

/// The value of another JSON type: the mutation "wrong type".
pub fn other_type(value: &Value) -> Value {
    match value {
        Value::Number(_) | Value::Bool(_) | Value::Null => json!("x"),
        Value::String(_) => json!(7),
        Value::Array(_) => json!({}),
        Value::Object(_) => json!([]),
    }
}

/// A copy with the node at `pointer` replaced by a value of another type.
pub fn mutate_wrong_type(value: &Value, pointer: &str) -> Value {
    let mut copy = value.clone();
    if let Some(node) = copy.pointer_mut(pointer) {
        *node = other_type(node);
    }
    copy
}

/// A copy with the member at `pointer` removed, or `None` when it is not an object member.
pub fn mutate_remove_member(value: &Value, pointer: &str) -> Option<Value> {
    let (parent, key) = pointer.rsplit_once('/')?;
    let key = key.replace("~1", "/").replace("~0", "~");
    let mut copy = value.clone();
    copy.pointer_mut(parent)?.as_object_mut()?.remove(&key)?;
    Some(copy)
}

/// A copy with an unknown member added to the object at `pointer`.
pub fn mutate_add_unknown_member(value: &Value, pointer: &str) -> Option<Value> {
    let mut copy = value.clone();
    copy.pointer_mut(pointer)?
        .as_object_mut()?
        .insert("zz-unknown".to_owned(), json!(1));
    Some(copy)
}

// ---------------------------------------------------------------------------------------
// Answers: what the library says to each request
// ---------------------------------------------------------------------------------------

/// One answer of the library, a result or an error, as the wire document it encodes to.
pub struct Answered {
    pub source: String,
    pub kind: String,
    pub version: u32,
    pub value: Value,
    pub bytes: usize,
}

/// The library's answer to a request, as the wire document, or `None` when it exceeds
/// `cap_bytes` (a large answer is skipped and counted, not validated).
pub fn answer_of(source: &str, request: &[u8], cap_bytes: usize) -> Option<Answered> {
    let outcome = timetravel_engine::api::answer_any_encoded(request);
    let text = encode_answer_outcome(&outcome);
    if text.len() > cap_bytes {
        return None;
    }
    let value: Value = serde_json::from_str(&text).expect("an answer is JSON");
    let kind = value.get("kind")?.as_str()?.to_owned();
    let version = value.get("version")?.as_str().and_then(minor_of)?;
    Some(Answered {
        source: source.to_owned(),
        kind,
        version,
        value,
        bytes: text.len(),
    })
}
