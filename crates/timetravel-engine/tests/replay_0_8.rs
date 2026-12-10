//! Contract 0.8: the rewritten-version check of the compatibility replay, with the exception classes
//! counted and checked apart.
//!
//! **Two checks, never one.** The *as-written* check sends every recorded request unchanged to this build and
//! requires the recorded answer; it runs in `compat_0_2.rs` to `compat_0_8.rs` and its only differences are the
//! classes L and A below. This file is the *rewritten-version* check: every request that names its own
//! version exactly once is sent again naming `"0.8"`; the 0.8 answer, with `"version":"0.8"` written back to
//! the original version, must equal the record (an error by exact text, a result by byte length and SHA-256).
//! The records are the generated requests and examples of 0.1 to 0.3 (16, 414 and 421 requests), the 0.4
//! record, the 0.5 baseline, the 0.6 baseline and **the frozen 0.7 baseline** (`outcomes-0-7.tsv` with
//! `generated-0-7.jsonl`, 70 requests that all name 0.7 once). The 821 matrix requests are replayed at 0.8 by
//! the cross-surface matrix (`crates/timetravel-cli/tests/matrix.rs`).
//!
//! **The exception classes.** A line outside the rewrite is never skipped: each class has its own explicit
//! expected response, is counted apart and is printed apart (`--nocapture`). A line is in one class only
//! (priority C, L, A, P, G, N, O), so a line in two is counted once by the class that decides its response.
//!
//! * **L**, supported-list changes: a recorded answer that lists the supported versions for a request that
//!   names a still unsupported version. From 0.8 it lists eight. As written only: two substring replacements
//!   of the recorded text, each once, equal a literal and the live answer; the frozen record is never
//!   rewritten.
//! * **A**, version-activation probes: the requests that name `"0.8"` today (the live fixtures
//!   `tempo-ratio-at-0-6`, which the 0.5 baseline records as E2 and the 0.6 baseline as a live line, and
//!   `version-0-7-is-unsupported`). As written they are answered at 0.8 (the design retargets the live files
//!   to `"0.9"`, which this test also accepts: then the live line is the eight-name unsupported-version
//!   refusal and the original bytes are the committed fixture of `fixtures/contract-0.8/grid/` for the
//!   version probe and, for the 400/3 probe, the committed 0.7 fixture with the version written back).
//! * **G**, inherited gating lines: lines that do not name their own version exactly once (the three of the
//!   0.4 record that name an older version with an operation, the four ratio tempos at 0.1 to 0.4 of the 0.5
//!   baseline and the malformed version `"99"` of the 0.6 baseline). Constants by label, asserted equal to the
//!   scan; each is checked as written and rewritten to 0.8 against its explicit expectation.
//! * **P**, the 54 position-domain lines of 0.6 (the keys of `fixtures/contract-0.6/e3-expected.tsv`):
//!   rewritten to 0.8 each equals its 0.6 expected outcome with the version written back.
//! * **C**, the 30 `c06/changes/*` probes, the only recorded requests of 0.1 to 0.6 that carry `changes`: as
//!   written (naming 0.6) the exact recorded `unknown-field` error at `changes`; rewritten to 0.8 each equals
//!   its explicit response in `fixtures/contract-0.7/changes-probes-expected.tsv`.
//! * **N** (new), requests that name `pulses` or `pulse-count`: no frozen record holds one, so the class is
//!   empty on purpose (count 0, asserted) and no rewritten request may answer with a pulses result.
//! * **O** (new, found while writing this file), operation-set refusals: the recorded refusal of an operation
//!   that the request's own version does not define (`raw/operation-not-in-0-4`) names that version's
//!   operation set in its message; at 0.8 the set has twelve names, so the rewritten line equals the record
//!   with only that message and the version changed.
//!
//! Red state: the shipped build does not support `"0.8"`, so every rewritten check fails today with
//! `unsupported-version`; the scan itself, the as-written checks of L, C and G and the N class pass.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::fixtures::{
    parse_grid_fixture, parse_operation_example, parse_raw_input_case,
};
use timetravel_contract::{Outcome, encode_answer_outcome};
use timetravel_engine::api::{answer_any_encoded, answer_encoded};

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;
use compat_sha256::sha256_hex;

/// The version the records are rewritten to.
const TARGET: &str = "0.8";

const OPERATIONS_0_4: [&str; 5] = ["window", "count", "phase", "unphase", "coincidence"];
const GENERATED_PER_OPERATION_0_4: usize = 80;
const RECORDS: [&str; 7] = ["0-1", "0-2", "0-3", "0-4", "0-5", "0-6", "0-7"];
const SUPPORTED: [&str; 8] = ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"];

/// The lines of the 0.4 record that do not name 0.4 exactly once: the three that name an operation their own
/// version did not recognise and the one with an unsupported version (also class L).
const G_0_4: [&str; 4] = [
    "raw/operation-count-in-0-1-request",
    "raw/operation-phase-in-0-2-request",
    "raw/operation-window-in-0-3-request",
    "raw/version-99-0",
];

/// The lines of the 0.5 baseline that do not name 0.5 exactly once: the ratio tempo at 0.1 to 0.4 and the
/// probe E2 (class A from 0.8).
const G_0_5: [&str; 5] = [
    "c05/raw/tempo-ratio-at-0-1",
    "c05/raw/tempo-ratio-at-0-2",
    "c05/raw/tempo-ratio-at-0-3",
    "c05/raw/tempo-ratio-at-0-4",
    "c05/raw/tempo-ratio-at-0-6",
];

/// The lines of the 0.6 baseline that do not name 0.6 exactly once: the two class A probes, the two class L
/// lines (an unsupported version) and the malformed version `"99"`.
const G_0_6: [&str; 5] = [
    "c06/raw/version-0-7-is-unsupported",
    "live/contract-0.5/raw/tempo-ratio-at-0-6",
    "live/raw/unsupported-version-0-9",
    "live/raw/version-99",
    "live/raw/version-99-0",
];

/// The class A lines: the three records of the live request that names 0.8 (E2 in the 0.5 baseline, the two
/// probes of the 0.6 baseline).
const CLASS_A_LABELS: [&str; 3] = [
    "c05/raw/tempo-ratio-at-0-6",
    "c06/raw/version-0-7-is-unsupported",
    "live/contract-0.5/raw/tempo-ratio-at-0-6",
];

/// The explicit expectation of each class G line when it is rewritten to 0.8, by label, as a summary of the
/// answer: a result kind, or `error` with its code, rule or limit name and field. The three lines of the 0.4
/// record name an older version (0.1 to 0.3) with an operation that version does not know; rewritten to 0.8
/// the operation is defined and the request is judged on its own content. The ratio tempos named at 0.1 to
/// 0.4 are accepted at 0.8. The malformed version `"99"` is replaced like any other and judged on its own
/// content. Each also equals the answer to the same request naming 0.7, with the version written forward.
const G_REWRITTEN_EXPECTATIONS: [(&str, &str); 8] = [
    ("raw/operation-count-in-0-1-request", "count-result"),
    ("raw/operation-phase-in-0-2-request", "phase-result"),
    ("raw/operation-window-in-0-3-request", "window-result"),
    ("c05/raw/tempo-ratio-at-0-1", "grid-result"),
    ("c05/raw/tempo-ratio-at-0-2", "grid-result"),
    ("c05/raw/tempo-ratio-at-0-3", "grid-result"),
    ("c05/raw/tempo-ratio-at-0-4", "grid-result"),
    ("live/raw/version-99", "grid-result"),
];

/// The single refusal of the records that names a version's operation set, and what it must say at 0.8.
const OPERATION_SET_LABEL: &str = "raw/operation-not-in-0-4";
const OPERATION_SET_RECORDED: &str = "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.";
const OPERATION_SET_0_8: &str = r#"{"kind":"error","version":"0.8","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window, count, pulses or pulse-count."}"#;

/// The counts of the scan, by record (0.1 to 0.7): lines of class L, A, G apart from L and A, O, the lines
/// the rewrite covers, and all lines.
const L_PER_RECORD: [usize; 7] = [1, 1, 3, 1, 0, 2, 0];
const A_PER_RECORD: [usize; 7] = [0, 0, 0, 0, 1, 2, 0];
const G_ONLY_PER_RECORD: [usize; 7] = [0, 0, 0, 3, 4, 1, 0];
const O_PER_RECORD: [usize; 7] = [0, 0, 0, 1, 0, 0, 0];
const REWRITTEN_PER_RECORD: [usize; 7] = [16, 414, 421, 504, 289, 294, 70];
const LINES_PER_RECORD: [usize; 7] = [869, 457, 945, 512, 339, 329, 70];
const A_TOTAL: usize = 3;
const P_TOTAL: usize = 54;
const C_TOTAL: usize = 30;
const N_TOTAL: usize = 0;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    let path = root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn lines_of(relative: &str) -> Vec<String> {
    read(relative).lines().map(str::to_owned).collect()
}

struct Line {
    label: String,
    kind: String,
    length: usize,
    digest: String,
    /// The SHA-256 of the request bytes, or `-` (only the 0.6 baseline records it).
    request_digest: Option<String>,
    /// The full text of an error (the last column).
    text: Option<String>,
}

fn parse_lines(content: &str, has_request_digest: bool) -> Vec<Line> {
    content
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            let kind = columns[1].to_owned();
            Line {
                label: columns[0].to_owned(),
                length: columns[2].parse().expect("a length"),
                digest: columns[3].to_owned(),
                request_digest: has_request_digest.then(|| columns[4].to_owned()),
                text: (kind == "error")
                    .then(|| (*columns.last().expect("a last column")).to_owned()),
                kind,
            }
        })
        .collect()
}

fn record(name: &str) -> Vec<Line> {
    parse_lines(
        &read(&format!("fixtures/compat/outcomes-{name}.tsv")),
        name == "0-6",
    )
}

fn generated_of(name: &str) -> Vec<String> {
    match name {
        "0-1" => Vec::new(),
        other => lines_of(&format!("fixtures/compat/generated-{other}.jsonl")),
    }
}

fn answer_text(input: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(input.as_bytes()))
}

/// The value of `"name":"..."` in an error text.
fn json_string<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let marker = format!(r#""{name}":""#);
    let start = text.find(&marker)? + marker.len();
    let end = text[start..].find('"')? + start;
    Some(&text[start..end])
}

/// The answer with the target version written back as `to`.
fn written_back(live: &str, to: &str) -> String {
    live.replace(
        &format!(r#""version":"{TARGET}""#),
        &format!(r#""version":"{to}""#),
    )
}

/// Requires `live` (the answer at the target version, with the target written back as `to`) to be the
/// recorded answer.
fn assert_is_record(line: &Line, live: &str, to: &str) {
    let back = written_back(live, to);
    if line.kind == "error" {
        assert_eq!(
            Some(&back),
            line.text.as_ref(),
            "{}: the {TARGET} error differs from the record",
            line.label
        );
    } else {
        assert_eq!(back.len(), line.length, "{}", line.label);
        assert_eq!(sha256_hex(back.as_bytes()), line.digest, "{}", line.label);
    }
}

// ---- the requests of every recorded label ------------------------------------------------------

/// The bytes of a label of the 0.1 to 0.4 records: a committed operation example, a raw case or a generated
/// request of the 0.4 record (`generated`).
fn input_of_old(label: &str, generated: &[String]) -> Vec<u8> {
    let name = label
        .strip_prefix("0-2/")
        .or_else(|| label.strip_prefix("0-3/"))
        .unwrap_or(label);
    let parts: Vec<&str> = name.split('/').collect();
    match parts.as_slice() {
        ["op", folder, name] => {
            let text = read(&format!("fixtures/{folder}/{name}.json"));
            parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .request
                .into_bytes()
        }
        ["raw", name] => {
            let text = read(&format!("fixtures/raw/{name}.json"));
            parse_raw_input_case(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .input
                .to_bytes()
        }
        ["gen", operation, number] => {
            let index = OPERATIONS_0_4
                .iter()
                .position(|name| name == operation)
                .unwrap_or_else(|| panic!("{label}: an operation of the 0.4 record"));
            let number: usize = number.parse().expect("a number");
            generated[index * GENERATED_PER_OPERATION_0_4 + number - 1]
                .as_bytes()
                .to_vec()
        }
        _ => panic!("a label of the record: {label}"),
    }
}

/// The raw case of a label of the 0.1 to 0.3 records, if it is one.
fn raw_input_of_early(label: &str) -> Option<Vec<u8>> {
    let name = label
        .strip_prefix("0-2/")
        .or_else(|| label.strip_prefix("0-3/"))
        .unwrap_or(label);
    name.starts_with("raw/").then(|| input_of_old(label, &[]))
}

/// The request of a line of the 0.1 to 0.3 records that the rewrite covers: a generated request (the `n`th of
/// its operation in the record's jsonl file), an operation example or a grid fixture.
fn input_of_early(label: &str, generated: &[String]) -> Option<Vec<u8>> {
    let parts: Vec<&str> = label.split('/').collect();
    match parts.as_slice() {
        ["gen", operation, number] => {
            let number: usize = number.parse().expect("a number");
            let marker = format!(r#""operation":"{operation}""#);
            generated
                .iter()
                .filter(|line| line.contains(&marker))
                .nth(number - 1)
                .map(|line| line.as_bytes().to_vec())
        }
        ["op", folder, name] => {
            let text = read(&format!("fixtures/{folder}/{name}.json"));
            Some(
                parse_operation_example(&text)
                    .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                    .request
                    .into_bytes(),
            )
        }
        ["grid", name] => {
            let text = read(&format!("fixtures/grid/{name}.json"));
            Some(
                parse_grid_fixture(&text)
                    .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                    .request
                    .into_bytes(),
            )
        }
        _ => None,
    }
}

/// The index of the first generated line (`gen/`) of a record, where its jsonl file starts.
fn first_generated(lines: &[Line]) -> usize {
    lines
        .iter()
        .position(|line| line.label.starts_with("gen/"))
        .expect("a generated line")
}

/// The bytes of a label of the 0.5 baseline: a live fixture of contract 0.5, a generated request or a probe.
fn input_of_0_5(label: &str, lines: &[Line], generated: &[String]) -> Vec<u8> {
    let parts: Vec<&str> = label.split('/').collect();
    match parts.as_slice() {
        ["c05", "grid", name] => {
            let text = read(&format!("fixtures/contract-0.5/grid/{name}.json"));
            parse_grid_fixture(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .request
                .into_bytes()
        }
        ["c05", "ops", name] => {
            let text = read(&format!("fixtures/contract-0.5/ops/{name}.json"));
            parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .request
                .into_bytes()
        }
        ["c05", "raw", name] => {
            let text = read(&format!("fixtures/contract-0.5/raw/{name}.json"));
            parse_raw_input_case(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .input
                .to_bytes()
        }
        ["gen", ..] | ["probe", ..] => {
            let index = lines
                .iter()
                .position(|line| line.label == label)
                .unwrap_or_else(|| panic!("{label} is in the record"));
            generated[index - first_generated(lines)]
                .as_bytes()
                .to_vec()
        }
        _ => panic!("a label of the 0.5 baseline: {label}"),
    }
}

/// The bytes of a label of the 0.6 baseline: a live fixture of contract 0.6, a live fixture elsewhere, a
/// generated request or a `changes` probe.
fn input_of_0_6(label: &str, lines: &[Line], generated: &[String]) -> Vec<u8> {
    let parts: Vec<&str> = label.split('/').collect();
    match parts.as_slice() {
        ["c06", "grid", name] => {
            let text = read(&format!("fixtures/contract-0.6/grid/{name}.json"));
            parse_grid_fixture(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .request
                .into_bytes()
        }
        ["c06", "ops", name] => {
            let text = read(&format!("fixtures/contract-0.6/ops/{name}.json"));
            parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .request
                .into_bytes()
        }
        ["c06", "raw", name] => {
            let text = read(&format!("fixtures/contract-0.6/raw/{name}.json"));
            parse_raw_input_case(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .input
                .to_bytes()
        }
        ["live", path @ ..] => {
            let text = read(&format!("fixtures/{}.json", path.join("/")));
            parse_raw_input_case(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .input
                .to_bytes()
        }
        ["gen", ..] | ["c06", "changes", _] => {
            let index = lines
                .iter()
                .position(|line| line.label == label)
                .unwrap_or_else(|| panic!("{label} is in the record"));
            generated[index - first_generated(lines)]
                .as_bytes()
                .to_vec()
        }
        _ => panic!("a label of the 0.6 baseline: {label}"),
    }
}

/// The bytes of a label of the frozen 0.7 baseline: its requests are the lines of `generated-0-7.jsonl`, in
/// the order of the labels (the first ten operations five each, then the corner cases).
fn input_of_0_7(label: &str, lines: &[Line], generated: &[String]) -> Vec<u8> {
    let index = lines
        .iter()
        .position(|line| line.label == label)
        .unwrap_or_else(|| panic!("{label} is in the record"));
    assert!(
        label.starts_with("gen/") || label.starts_with("corner/"),
        "a label of the 0.7 baseline: {label}"
    );
    generated[index].as_bytes().to_vec()
}

// ---- the classes of one record ---------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    /// Sent again naming 0.8 and equal to its record.
    Rewrite,
    L,
    A,
    G,
    P,
    C,
    /// A request that names `pulses` or `pulse-count` (none is recorded).
    N,
    /// An operation-set refusal: its message names the version's own operation set.
    O,
    /// A line of the 0.1 to 0.3 records that is not a generated request, an example or a grid fixture: raw
    /// gating cases, inverse pairs, matrix and viewer lines, replayed as written by the compat tests and
    /// the matrix.
    NotRewritten,
}

struct Scan {
    name: &'static str,
    /// The version the record's requests name.
    version: &'static str,
    lines: Vec<Line>,
    inputs: Vec<Option<String>>,
    classes: Vec<Class>,
}

impl Scan {
    fn of(&self, class: Class) -> Vec<(&Line, &str)> {
        self.lines
            .iter()
            .zip(&self.inputs)
            .zip(&self.classes)
            .filter(|(_, c)| **c == class)
            .map(|((line, input), _)| (line, input.as_deref().unwrap_or("")))
            .collect()
    }

    fn count(&self, class: Class) -> usize {
        self.classes.iter().filter(|c| **c == class).count()
    }
}

fn own_version(name: &str) -> &'static str {
    match name {
        "0-1" => "0.1",
        "0-2" => "0.2",
        "0-3" => "0.3",
        "0-4" => "0.4",
        "0-5" => "0.5",
        "0-6" => "0.6",
        "0-7" => "0.7",
        other => panic!("a record: {other}"),
    }
}

/// `record:label` of every recorded refusal of the position domain (class P), in record order: the lines the
/// 0.6 build answered with another result or refusal, found in the recorded answers of 0.1 to 0.5.
fn e3_keys() -> Vec<String> {
    let mut keys = Vec::new();
    for name in &RECORDS[..5] {
        for line in record(name) {
            if line.text.as_deref().is_some_and(is_position_domain_refusal) {
                keys.push(format!("{name}:{}", line.label));
            }
        }
    }
    keys
}

/// Whether a recorded error answer refuses the position domain: `before-origin`, a bar or a start bar below
/// 1, or a frame, an amount of seconds or a window bound that is not unsigned text.
fn is_position_domain_refusal(text: &str) -> bool {
    let rule = json_string(text, "rule");
    let field = json_string(text, "field").unwrap_or_default();
    match rule {
        Some("before-origin") => true,
        Some("positive-whole-number") => field == "startBar" || field.ends_with(".bar"),
        Some("decimal-text") => {
            field.ends_with(".frame")
                || field.ends_with(".seconds.numerator")
                || field == "window.firstFrame"
                || field == "window.endFrameExclusive"
        }
        _ => false,
    }
}

/// Whether a recorded answer is the unsupported-version refusal of a version this build still does not
/// support (class L); the requested version tells it from the lines that name a supported one.
fn is_class_l(line: &Line) -> bool {
    line.text.as_deref().is_some_and(|text| {
        text.contains(r#""code":"unsupported-version""#)
            && json_string(text, "requestedVersion").is_some_and(|v| !SUPPORTED.contains(&v))
    })
}

/// Whether a recorded answer refuses an operation name for the request's own version.
fn is_operation_set_refusal(line: &Line) -> bool {
    line.text
        .as_deref()
        .is_some_and(|text| text.contains(r#""field":"operation","rule":"allowed-value""#))
}

/// Whether a request names `pulses` or `pulse-count`.
fn names_a_pulse_operation(input: &str) -> bool {
    input.contains(r#""operation":"pulses""#) || input.contains(r#""operation":"pulse-count""#)
}

fn scan(name: &'static str) -> Scan {
    let version = own_version(name);
    let lines = record(name);
    let generated = generated_of(name);
    let early = matches!(name, "0-1" | "0-2" | "0-3");
    let p_keys: BTreeSet<String> = e3_keys().into_iter().collect();

    let inputs: Vec<Option<String>> = lines
        .iter()
        .map(|line| {
            let bytes = match name {
                "0-4" => Some(input_of_old(&line.label, &generated)),
                "0-5" => Some(input_of_0_5(&line.label, &lines, &generated)),
                "0-6" => Some(input_of_0_6(&line.label, &lines, &generated)),
                "0-7" => Some(input_of_0_7(&line.label, &lines, &generated)),
                _ => (!line.label.starts_with("0-2/"))
                    .then(|| input_of_early(&line.label, &generated))
                    .flatten()
                    .or_else(|| raw_input_of_early(&line.label)),
            };
            // A raw case of the early records may be bytes that are not text (a gating case, never rewritten).
            bytes.and_then(|bytes| {
                let text = String::from_utf8(bytes).ok();
                assert!(early || text.is_some(), "{}: a UTF-8 request", line.label);
                text
            })
        })
        .collect();

    let named_once = |input: &str| input.matches(&format!(r#""version":"{version}""#)).count() == 1;
    if !early {
        // The scan of G: the lines that do not name their own version exactly once.
        let found: Vec<&str> = lines
            .iter()
            .zip(&inputs)
            .filter(|(_, input)| !named_once(input.as_deref().expect("a request")))
            .map(|(line, _)| line.label.as_str())
            .collect();
        let constant: &[&str] = match name {
            "0-4" => &G_0_4,
            "0-5" => &G_0_5,
            "0-6" => &G_0_6,
            _ => &[],
        };
        assert_eq!(
            found, constant,
            "{name}: the lines that do not name {version} exactly once"
        );
    }

    let classes = lines
        .iter()
        .zip(&inputs)
        .map(|(line, input)| {
            let covered = !early
                || (!line.label.starts_with("0-2/")
                    && input_of_early(&line.label, &generated).is_some());
            if line.label.starts_with("c06/changes/") {
                Class::C
            } else if is_class_l(line) {
                Class::L
            } else if CLASS_A_LABELS.contains(&line.label.as_str()) {
                Class::A
            } else if p_keys.contains(&format!("{name}:{}", line.label)) {
                Class::P
            } else if !early && !named_once(input.as_deref().expect("a request")) {
                Class::G
            } else if input.as_deref().is_some_and(names_a_pulse_operation) {
                Class::N
            } else if covered && is_operation_set_refusal(line) {
                Class::O
            } else if covered {
                Class::Rewrite
            } else {
                Class::NotRewritten
            }
        })
        .collect();
    Scan {
        name,
        version,
        lines,
        inputs,
        classes,
    }
}

fn scans() -> Vec<Scan> {
    RECORDS.into_iter().map(scan).collect()
}

fn rewrite_version(request: &str, from: &str, to: &str) -> String {
    let old = format!(r#""version":"{from}""#);
    assert_eq!(
        request.matches(&old).count(),
        1,
        "the request names {from} once"
    );
    request.replacen(&old, &format!(r#""version":"{to}""#), 1)
}

/// Whether an answer is the result of one of the two new operations.
fn is_pulse_answer(answer: &str) -> bool {
    answer.starts_with(r#"{"kind":"pulses-result""#)
        || answer.starts_with(r#"{"kind":"pulse-count-result""#)
}

/// The rewritten-version check of every line of class `Rewrite` of a record; returns how many were replayed.
fn replay_rewritten(scan: &Scan) -> usize {
    let mut replayed = 0;
    for ((line, input), class) in scan.lines.iter().zip(&scan.inputs).zip(&scan.classes) {
        if *class != Class::Rewrite {
            continue;
        }
        let input = input.as_deref().expect("a covered line has a request");
        let live = answer_text(&rewrite_version(input, scan.version, TARGET));
        assert!(
            !is_pulse_answer(&live),
            "{}: a rewritten request must never answer with a pulses result",
            line.label
        );
        assert_is_record(line, &live, scan.version);
        replayed += 1;
    }
    replayed
}

fn report(scan: &Scan) {
    println!(
        "replay 0.8, record {}: {} lines: {} rewritten, L {}, A {}, G {}, P {}, C {}, N {}, O {}, not rewritten {}",
        scan.name,
        scan.lines.len(),
        scan.count(Class::Rewrite),
        scan.count(Class::L),
        scan.count(Class::A),
        scan.count(Class::G),
        scan.count(Class::P),
        scan.count(Class::C),
        scan.count(Class::N),
        scan.count(Class::O),
        scan.count(Class::NotRewritten),
    );
}

fn index_of(name: &str) -> usize {
    RECORDS
        .iter()
        .position(|record| *record == name)
        .expect("a record")
}

fn rewritten_record(name: &'static str) {
    let scan = scan(name);
    report(&scan);
    let replayed = replay_rewritten(&scan);
    assert_eq!(replayed, REWRITTEN_PER_RECORD[index_of(name)], "{name}");
    assert_eq!(replayed, scan.count(Class::Rewrite));
}

// ---- the rewritten-version check, record by record ------------------------------------------------

#[test]
fn the_0_1_grid_fixtures_replay_at_0_8_with_only_the_version_changed() {
    rewritten_record("0-1");
}

#[test]
fn the_0_2_generated_requests_and_examples_replay_at_0_8_with_only_the_version_changed() {
    // 400 generated requests and 14 operation examples.
    rewritten_record("0-2");
}

#[test]
fn the_0_3_generated_requests_and_examples_replay_at_0_8_with_only_the_version_changed() {
    // 400 generated requests and 21 operation examples.
    rewritten_record("0-3");
}

#[test]
fn the_0_4_record_replays_at_0_8_with_only_the_version_changed() {
    rewritten_record("0-4");
}

#[test]
fn the_0_5_baseline_replays_at_0_8_with_only_the_version_changed() {
    rewritten_record("0-5");
}

#[test]
fn the_0_6_baseline_replays_at_0_8_with_only_the_version_changed() {
    rewritten_record("0-6");
}

#[test]
fn the_0_7_baseline_replays_at_0_8_with_only_the_version_changed() {
    // 70 requests: five of each of the ten operations (ratio and decimal tempos, bars before bar 1, `changes`
    // in about half of them) and twenty arithmetic corner cases, every one naming 0.7 exactly once.
    rewritten_record("0-7");
}

// ---- the groups, counted apart ---------------------------------------------------------------------

#[test]
fn every_group_is_counted_apart_and_the_groups_add_up_to_the_records() {
    let scans = scans();
    let mut totals: BTreeMap<Class, usize> = BTreeMap::new();
    for scan in &scans {
        report(scan);
        let index = index_of(scan.name);
        assert_eq!(scan.lines.len(), LINES_PER_RECORD[index], "{}", scan.name);
        assert_eq!(
            scan.count(Class::Rewrite),
            REWRITTEN_PER_RECORD[index],
            "{}: rewritten",
            scan.name
        );
        assert_eq!(
            scan.count(Class::L),
            L_PER_RECORD[index],
            "{}: L",
            scan.name
        );
        assert_eq!(
            scan.count(Class::A),
            A_PER_RECORD[index],
            "{}: A",
            scan.name
        );
        assert_eq!(
            scan.count(Class::G),
            G_ONLY_PER_RECORD[index],
            "{}: G apart from L and A",
            scan.name
        );
        assert_eq!(
            scan.count(Class::O),
            O_PER_RECORD[index],
            "{}: O",
            scan.name
        );
        assert_eq!(scan.count(Class::N), 0, "{}: N", scan.name);
        let sum: usize = [
            Class::Rewrite,
            Class::L,
            Class::A,
            Class::G,
            Class::P,
            Class::C,
            Class::N,
            Class::O,
            Class::NotRewritten,
        ]
        .iter()
        .map(|class| scan.count(*class))
        .sum();
        assert_eq!(
            sum,
            scan.lines.len(),
            "{}: every line is in one group",
            scan.name
        );
        for class in &scan.classes {
            *totals.entry(*class).or_default() += 1;
        }
    }
    let total = |class: Class| totals.get(&class).copied().unwrap_or(0);
    let early: usize = REWRITTEN_PER_RECORD[..3].iter().sum();
    let rewritten = total(Class::Rewrite);
    println!(
        "replay 0.8 groups: rewritten {rewritten} (0.1 to 0.3 records {early}, 0.4 record {}, 0.5 baseline {}, \
         0.6 baseline {}, 0.7 baseline {}), L {}, A {}, G {}, P {}, C {}, N {}, O {}, not rewritten {}, lines {}",
        REWRITTEN_PER_RECORD[3],
        REWRITTEN_PER_RECORD[4],
        REWRITTEN_PER_RECORD[5],
        REWRITTEN_PER_RECORD[6],
        total(Class::L),
        total(Class::A),
        total(Class::G),
        total(Class::P),
        total(Class::C),
        total(Class::N),
        total(Class::O),
        total(Class::NotRewritten),
        LINES_PER_RECORD.iter().sum::<usize>(),
    );
    assert_eq!(rewritten, REWRITTEN_PER_RECORD.iter().sum::<usize>());
    assert_eq!(total(Class::L), L_PER_RECORD.iter().sum::<usize>());
    assert_eq!(total(Class::L), 8);
    assert_eq!(total(Class::A), A_TOTAL);
    assert_eq!(total(Class::G), G_ONLY_PER_RECORD.iter().sum::<usize>());
    assert_eq!(total(Class::G), 8);
    assert_eq!(
        G_0_4.len() + G_0_5.len() + G_0_6.len(),
        14,
        "the count of G before the overlaps with L and A are taken out"
    );
    assert_eq!(total(Class::P), P_TOTAL);
    assert_eq!(total(Class::C), C_TOTAL);
    assert_eq!(total(Class::N), N_TOTAL);
    assert_eq!(total(Class::O), 1);
    assert_eq!(
        rewritten
            + total(Class::L)
            + total(Class::A)
            + total(Class::G)
            + total(Class::P)
            + total(Class::C)
            + total(Class::N)
            + total(Class::O)
            + total(Class::NotRewritten),
        LINES_PER_RECORD.iter().sum::<usize>()
    );
}

// ---- class L: the supported-list changes -----------------------------------------------------------

/// What this build answers to a request that names the unsupported version `requested`.
fn unsupported_now(requested: &str) -> String {
    format!(
        concat!(
            r#"{{"kind":"error","version":"0.1","requestedVersion":"{requested}","code":"unsupported-version","#,
            r#""message":"Contract version {requested} is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","#,
            r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}}"#
        ),
        requested = requested
    )
}

#[test]
fn class_l_every_recorded_list_of_supported_versions_becomes_the_eight_version_answer_as_written() {
    let mut count = 0;
    for scan in scans() {
        for (line, input) in scan.of(Class::L) {
            let old = line.text.clone().expect("an error line holds its text");
            let requested = json_string(&old, "requestedVersion").expect("a requested version");
            // The recorded list: the versions between the brackets of `supportedVersions`.
            let marker = r#""supportedVersions":["#;
            let from = old.find(marker).expect("a list") + marker.len();
            let to = old[from..].find(']').expect("a closed list") + from;
            let versions: Vec<&str> = old[from..to]
                .split(',')
                .map(|version| version.trim_matches('"'))
                .collect();
            assert!(
                versions.len() < SUPPORTED.len() && SUPPORTED.starts_with(&versions),
                "{}:{}: the recorded list is a prefix of the supported ones: {versions:?}",
                scan.name,
                line.label
            );
            let message_old = format!("Supported versions: {}.", versions.join(", "));
            let list_old = format!(
                r#""supportedVersions":[{}]"#,
                versions
                    .iter()
                    .map(|version| format!("\"{version}\""))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            assert_eq!(old.matches(&message_old).count(), 1, "{}", line.label);
            assert_eq!(old.matches(&list_old).count(), 1, "{}", line.label);
            let edited = old
                .replace(
                    &message_old,
                    "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
                )
                .replace(
                    &list_old,
                    r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
                );
            assert_ne!(edited, old, "{}", line.label);
            let literal = unsupported_now(requested);
            assert_eq!(
                edited, literal,
                "{}:{}: the record with only the two edits",
                scan.name, line.label
            );
            assert_eq!(
                answer_text(input),
                literal,
                "{}:{}: the live answer as written",
                scan.name,
                line.label
            );
            if let Some(digest) = &line.request_digest {
                assert_eq!(&sha256_hex(input.as_bytes()), digest, "{}", line.label);
            }
            assert!(
                !input.contains(&format!(r#""version":"{TARGET}""#)),
                "{}: an L request names no supported version the rewrite could replace",
                line.label
            );
            count += 1;
        }
    }
    println!(
        "replay 0.8 class L: {count} lines, each answered as written with the eight-version list"
    );
    assert_eq!(count, 8);
}

// ---- class A: the version-activation probes ----------------------------------------------------------

/// The requests of the committed fixtures `fixtures/contract-0.8/grid/*.json` (the version probe, which
/// names 0.8), each with its expected grid result. Fails with a clear message while the directory does not
/// exist (the fixtures are committed with the implementation).
fn committed_0_8_grid_fixtures() -> Vec<(String, Outcome)> {
    let directory = root().join("fixtures/contract-0.8/grid");
    let entries = fs::read_dir(&directory).unwrap_or_else(|error| {
        panic!(
            "fixtures/contract-0.8/grid does not exist yet ({error}): the committed model-derived 0.8 result of the version probe is written at the fixtures step"
        )
    });
    let mut paths: Vec<PathBuf> = entries
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let text = fs::read_to_string(path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let fixture = parse_grid_fixture(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            (fixture.request, fixture.expected)
        })
        .collect()
}

/// The committed 0.7 fixture of the 400/3 probe with the version 0.7 replaced by 0.8, in the request and in
/// the expected result (the design: an existing operation at 0.8 is its 0.7 answer with the version written back).
fn committed_0_7_tempo_ratio_probe_as_0_8() -> (String, Outcome) {
    let path = root().join("fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let fixture =
        parse_grid_fixture(&text).unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
    let Outcome::GridResult(mut expected) = fixture.expected else {
        panic!("the committed 0.7 answer of the 400/3 probe is a grid result");
    };
    assert_eq!(expected.version, "0.7");
    expected.version = TARGET.to_owned();
    (
        rewrite_version(&fixture.request, "0.7", TARGET),
        Outcome::GridResult(expected),
    )
}

#[test]
fn class_a_the_requests_that_name_0_8_are_answered_and_the_committed_fixtures_give_their_results() {
    let scans = scans();
    let found: Vec<&str> = scans
        .iter()
        .flat_map(|scan| scan.of(Class::A))
        .map(|(line, _)| line.label.as_str())
        .collect();
    assert_eq!(found, CLASS_A_LABELS);

    let mut originals = BTreeSet::new();
    for scan in &scans {
        for (line, live) in scan.of(Class::A) {
            let label = &line.label;
            assert_eq!(line.kind, "error", "{label}: an older build refused it");
            // The request that names 0.8: the live file today, or the file retargeted to 0.9 rewritten back.
            let names = json_string(live, "version").expect("the request names a version");
            let at_0_8 = match names {
                "0.8" => live.to_owned(),
                "0.9" => {
                    assert_eq!(
                        answer_text(live),
                        unsupported_now("0.9"),
                        "{label}: the retargeted live probe is the eight-version refusal"
                    );
                    rewrite_version(live, "0.9", "0.8")
                }
                other => panic!("{label}: the live request names {other}"),
            };
            let at_0_7 = answer_text(&rewrite_version(&at_0_8, "0.8", "0.7"));
            assert!(
                at_0_7.starts_with(r#"{"kind":"grid-result","version":"0.7""#),
                "{label}: the probe is a valid grid request at 0.7: {at_0_7}"
            );
            // The design: the same request answered at 0.8 is the 0.7 answer with the version 0.8.
            assert_eq!(
                answer_text(&at_0_8),
                at_0_7.replace(r#""version":"0.7""#, r#""version":"0.8""#),
                "{label}: the request that names 0.8 is answered at 0.8 as at 0.7"
            );
            originals.insert(at_0_8);
        }
    }
    assert_eq!(
        originals.len(),
        2,
        "two distinct requests: E2 and the version probe"
    );

    let mut fixtures = committed_0_8_grid_fixtures();
    assert_eq!(
        fixtures.len(),
        1,
        "fixtures/contract-0.8/grid holds the version probe"
    );
    // Test-data budget: the committed 0.8 result of the 400/3 probe would repeat the 17 KB model-derived
    // 0.7 fixture byte for byte except for the version, so the 0.7 fixture is its committed result.
    fixtures.push(committed_0_7_tempo_ratio_probe_as_0_8());
    for original in &originals {
        let (_, expected) = fixtures
            .iter()
            .find(|(request, _)| request == original)
            .unwrap_or_else(|| panic!("no committed fixture holds {original}"));
        let Outcome::GridResult(expected) = expected else {
            panic!("the committed 0.8 answer of {original} is a grid result");
        };
        assert_eq!(
            answer_encoded(original.as_bytes()).as_ref(),
            Ok(expected),
            "the original bytes give the committed 0.8 result"
        );
    }
    println!(
        "replay 0.8 class A: {} lines, {} distinct requests",
        found.len(),
        originals.len()
    );
}

// ---- class G: the inherited gating lines ----------------------------------------------------------------

#[test]
fn class_g_the_gating_lines_are_the_scanned_constants_and_each_answers_as_written() {
    let mut count = 0;
    for scan in scans() {
        for (line, input) in scan.of(Class::G) {
            // As written: the record's own answer (they name an older version, an unknown one or a malformed one).
            assert_is_record(line, &answer_text(input), "0.8");
            if let Some(digest) = &line.request_digest {
                assert_eq!(&sha256_hex(input.as_bytes()), digest, "{}", line.label);
            }
            count += 1;
        }
    }
    println!("replay 0.8 class G: {count} lines, each answered as written");
    assert_eq!(count, 8);
}

#[test]
fn class_g_each_gating_line_rewritten_to_0_8_gives_its_explicit_response() {
    let mut checked = 0;
    let mut mismatches = Vec::new();
    for scan in scans() {
        for (line, input) in scan.of(Class::G) {
            let name = line.label.as_str();
            let version = json_string(input, "version").expect("the request names a version");
            let rewritten = rewrite_version(input, version, TARGET);
            let live = answer_text(&rewritten);
            assert!(!is_pulse_answer(&live), "{name}");
            let (_, expected) = G_REWRITTEN_EXPECTATIONS
                .iter()
                .find(|(label, _)| *label == name)
                .unwrap_or_else(|| panic!("{name}: no explicit expectation"));
            println!(
                "replay 0.8 class G: {}:{name} rewritten gives {}",
                scan.name,
                summary(&live)
            );
            if summary(&live) != *expected {
                mismatches.push(format!(
                    "{}:{name}: expected {expected}, got {}",
                    scan.name,
                    summary(&live)
                ));
            }
            // The design: 0.8 inherits every 0.7 capability, so the line answers as the same request naming
            // 0.7 does, with the version written forward.
            let at_0_7 = answer_text(&rewrite_version(input, version, "0.7"));
            if live != at_0_7.replace(r#""version":"0.7""#, r#""version":"0.8""#) {
                mismatches.push(format!(
                    "{}:{name}: not the 0.7 answer with the version written forward",
                    scan.name
                ));
            }
            checked += 1;
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert_eq!(checked, 8);
}

/// A result kind, or `error` with the code, the rule or limit name and the field of a refusal.
fn summary(answer: &str) -> String {
    let kind = json_string(answer, "kind").unwrap_or("?");
    if kind != "error" {
        return kind.to_owned();
    }
    format!(
        "error {} {} {}",
        json_string(answer, "code").unwrap_or("-"),
        json_string(answer, "rule").unwrap_or("-"),
        json_string(answer, "field").unwrap_or("-"),
    )
}

// ---- class O: the operation-set refusal -------------------------------------------------------------------

#[test]
fn class_o_the_operation_set_refusal_names_the_twelve_operations_at_0_8() {
    let mut found = Vec::new();
    for scan in scans() {
        for (line, input) in scan.of(Class::O) {
            found.push(format!("{}:{}", scan.name, line.label));
            let recorded = line.text.as_deref().expect("a refusal");
            assert_eq!(
                line.label, OPERATION_SET_LABEL,
                "the only recorded operation-set refusal"
            );
            // The record with only its message and its version changed is the literal.
            let edited = recorded
                .replacen(OPERATION_SET_RECORDED, OPERATION_SET_0_8_MESSAGE, 1)
                .replacen(r#""version":"0.4""#, r#""version":"0.8""#, 1);
            assert_ne!(edited, recorded);
            assert_eq!(edited, OPERATION_SET_0_8);
            assert_eq!(
                answer_text(&rewrite_version(input, scan.version, TARGET)),
                OPERATION_SET_0_8,
                "{}: rewritten to 0.8",
                line.label
            );
            // As written (naming 0.4) the record holds.
            assert_eq!(answer_text(input), recorded, "{}: as written", line.label);
        }
    }
    assert_eq!(found, [format!("0-4:{OPERATION_SET_LABEL}")]);
}

/// The message of [`OPERATION_SET_0_8`].
const OPERATION_SET_0_8_MESSAGE: &str = "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window, count, pulses or pulse-count.";

// ---- class N: no recorded request names a pulse operation ---------------------------------------------------

#[test]
fn class_n_no_recorded_request_names_pulses_or_pulse_count() {
    let mut named = 0;
    for scan in scans() {
        for (line, input) in scan.lines.iter().zip(&scan.inputs) {
            if input.as_deref().is_some_and(names_a_pulse_operation) {
                println!("replay 0.8 class N: {}:{}", scan.name, line.label);
                named += 1;
            }
        }
        assert_eq!(scan.count(Class::N), 0, "{}", scan.name);
    }
    println!("replay 0.8 class N: {named} recorded requests name a pulse operation");
    assert_eq!(named, N_TOTAL);
    // The request files outside the scans hold none either.
    for file in [
        "fixtures/matrix/requests.jsonl",
        "fixtures/compat/groups.json",
        "fixtures/compat/variants.json",
    ] {
        assert!(
            !read(file).contains(r#""operation":"pulse"#),
            "{file} names a pulse operation"
        );
    }
}

// ---- class P: the position-domain lines ----------------------------------------------------------------

#[test]
fn class_p_every_position_domain_line_equals_its_0_6_expected_outcome_when_rewritten_to_0_8() {
    let expected = parse_lines(&read("fixtures/contract-0.6/e3-expected.tsv"), false);
    let found: Vec<String> = scans()
        .iter()
        .flat_map(|scan| {
            scan.of(Class::P)
                .into_iter()
                .map(|(line, _)| format!("{}:{}", scan.name, line.label))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(
        found.len(),
        P_TOTAL,
        "9 in the frozen records and 45 in the baseline"
    );
    assert_eq!(
        found,
        expected
            .iter()
            .map(|line| line.label.clone())
            .collect::<Vec<_>>(),
        "the lines found in the recorded answers are the lines of e3-expected.tsv"
    );
    assert_eq!(found, e3_keys());
    let scans = scans();
    for line in &expected {
        let (record_name, label) = line.label.split_once(':').expect("a record:label key");
        let scan = scans
            .iter()
            .find(|scan| scan.name == record_name)
            .expect("a record");
        let input = scan
            .lines
            .iter()
            .zip(&scan.inputs)
            .find(|(recorded, _)| recorded.label == label)
            .and_then(|(_, input)| input.as_deref())
            .unwrap_or_else(|| panic!("{}: a request", line.label));
        let version = json_string(input, "version").expect("the request names a version");
        let live = answer_text(&rewrite_version(input, version, TARGET));
        assert!(!is_pulse_answer(&live), "{}", line.label);
        assert_is_record(line, &live, "0.6");
        if line.kind != "error" {
            assert!(
                live.contains(&format!(r#""version":"{TARGET}""#)),
                "{}",
                line.label
            );
        }
    }
}

// ---- class C: the requests that carry `changes` -----------------------------------------------------------

#[test]
fn class_c_every_changes_probe_is_the_0_6_refusal_as_written_and_its_explicit_response_at_0_8() {
    let scan = scan("0-6");
    let expected = parse_lines(
        &read("fixtures/contract-0.7/changes-probes-expected.tsv"),
        false,
    );
    let probes = scan.of(Class::C);
    assert_eq!(probes.len(), C_TOTAL);
    assert_eq!(
        probes
            .iter()
            .map(|(line, _)| line.label.as_str())
            .collect::<Vec<_>>(),
        expected
            .iter()
            .map(|line| line.label.as_str())
            .collect::<Vec<_>>(),
        "the recorded requests that carry changes are exactly the labels of changes-probes-expected.tsv"
    );
    let mut results = 0;
    let mut refusals = 0;
    for ((line, input), want) in probes.into_iter().zip(&expected) {
        // As written (naming 0.6): the recorded unknown-field refusal at `changes`.
        let text = line.text.as_deref().expect("a probe is a refusal");
        assert!(
            text.contains(r#""rule":"unknown-field""#) && text.contains(r#""field":"changes""#),
            "{}: the recorded refusal",
            line.label
        );
        assert_eq!(answer_text(input), text, "{}: as written", line.label);

        // Rewritten to 0.8: the explicit response of the 0.7 expectations, with the version written forward.
        let rewritten = rewrite_version(input, "0.6", TARGET);
        let live = answer_text(&rewritten);
        assert!(!is_pulse_answer(&live), "{}", line.label);
        let back = written_back(&live, "0.7");
        if want.kind == "error" {
            assert_eq!(Some(&back), want.text.as_ref(), "{}", line.label);
            assert!(
                live.contains(&format!(r#""version":"{TARGET}""#)),
                "{}",
                line.label
            );
            refusals += 1;
        } else {
            assert_eq!(back.len(), want.length, "{}", line.label);
            assert_eq!(sha256_hex(back.as_bytes()), want.digest, "{}", line.label);
            results += 1;
        }
        if line.label.ends_with("-empty") {
            let without = rewritten.replace(r#","changes":[]"#, "");
            assert_ne!(without, rewritten, "{}", line.label);
            assert_eq!(
                live,
                answer_text(&without),
                "{}: an empty list is no list",
                line.label
            );
        }
    }
    println!("replay 0.8 class C: {results} results and {refusals} refusals at 0.8");
    assert_eq!(results + refusals, C_TOTAL);
}

#[test]
fn class_c_no_other_recorded_request_of_0_1_to_0_6_carries_changes() {
    for scan in scans().iter().filter(|scan| scan.name != "0-7") {
        for (line, input) in scan.lines.iter().zip(&scan.inputs) {
            let carries = input
                .as_deref()
                .is_some_and(|input| input.contains(r#""changes""#));
            assert_eq!(
                carries,
                line.label.starts_with("c06/changes/"),
                "{}:{}",
                scan.name,
                line.label
            );
        }
    }
    // The recorded answers mention `changes` only in the probes' refusals (the 0.7 baseline is a record of
    // 0.7 requests and carries `changes` by design).
    for name in &RECORDS[..6] {
        let mentions = record(name)
            .iter()
            .filter(|line| {
                line.text
                    .as_deref()
                    .is_some_and(|text| text.contains(r#""changes""#))
            })
            .count();
        assert_eq!(mentions, if *name == "0-6" { C_TOTAL } else { 0 }, "{name}");
    }
    // The request files outside the 0.6 baseline's own: none has the member.
    for file in ["0-2", "0-3", "0-4", "0-5"] {
        let carries = generated_of(file)
            .iter()
            .any(|line| line.contains(r#""changes""#));
        assert!(!carries, "generated-{file}.jsonl");
    }
    let generated = generated_of("0-6");
    assert_eq!(generated.len(), 230);
    for (index, line) in generated.iter().enumerate() {
        assert_eq!(
            line.contains(r#""changes""#),
            index >= 200,
            "generated-0-6.jsonl line {}",
            index + 1
        );
    }
    for file in [
        "fixtures/matrix/requests.jsonl",
        "fixtures/compat/groups.json",
        "fixtures/compat/variants.json",
    ] {
        assert!(!read(file).contains(r#""changes""#), "{file}");
    }
}
