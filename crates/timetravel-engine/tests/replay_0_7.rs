//! Contract 0.7: the rewritten-version check of the compatibility replay, with the five exception classes
//! counted and checked apart.
//!
//! **Two checks, never one.** The *as-written* check sends every recorded request unchanged to this build and
//! requires the recorded answer; it already runs in `compat_0_2.rs` to `compat_0_7.rs` (every record of the
//! 0.1 to 0.6 versions and the 0.6 baseline), and its only differences are classes L and A below. This file is
//! the *rewritten-version* check: every request that names its own version exactly once is sent again naming
//! `"0.7"`; the 0.7 answer, with `"version":"0.7"` written back to the original version, must equal the record
//! (an error by exact text, a result by byte length and SHA-256). The records are the generated requests and
//! examples of 0.1 to 0.3 (16, 414 and 421 requests), the 0.4 record, the 0.5 baseline and the 0.6 baseline
//! (`outcomes-0-6.tsv` with `generated-0-6.jsonl`); the 821 matrix requests of the 0.1 record are replayed at 0.7
//! by the cross-surface matrix (`crates/timetravel-cli/tests/matrix.rs`).
//!
//! **The five exception classes.** A line outside the rewrite is never skipped: each class has its own explicit
//! expected response, is counted apart and is printed apart (`--nocapture`). A line is in one class only
//! (priority C, L, A, P, G), so a line in two is counted once by the class that decides its response.
//!
//! * **L**, supported-list changes: a recorded answer that lists the supported versions for a request that names
//!   a still unsupported version. From 0.8 it lists eight. As written only (the request names no version the
//!   rewrite can replace): two substring replacements, each once, equal a literal and the live answer.
//! * **A**, version-activation probes: a recorded request that names 0.7 (a refusal at 0.6, a valid request at
//!   0.7). The live fixture is retargeted to 0.9; the original bytes now give the committed model-derived result.
//! * **G**, inherited gating lines: lines that do not name their own version exactly once (the four of the 0.4
//!   record, the five of the 0.5 baseline and the five of the 0.6 baseline). They are constants by label,
//!   asserted equal to the scan, and each is also checked as written here against its explicit expectation.
//! * **P**, the 54 position-domain lines of 0.6 (the keys of `fixtures/contract-0.6/e3-expected.tsv`): rewritten
//!   to 0.7 each equals its 0.6 expected outcome with the version written back.
//! * **C**, the 30 `c06/changes/*` probes, the only recorded requests that carry `changes`: as written (naming
//!   0.6) the exact recorded `unknown-field` error at `changes`; rewritten to 0.7 each equals its explicit
//!   response in `fixtures/contract-0.7/changes-probes-expected.tsv`.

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

const OPERATIONS_0_4: [&str; 5] = ["window", "count", "phase", "unphase", "coincidence"];
const GENERATED_PER_OPERATION_0_4: usize = 80;
const RECORDS: [&str; 6] = ["0-1", "0-2", "0-3", "0-4", "0-5", "0-6"];
const SUPPORTED: [&str; 8] = ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"];

/// The lines of the 0.4 record that do not name 0.4 exactly once: the three that name an operation their own
/// version did not recognise and the one with an unsupported version (also class L).
const G_0_4: [&str; 4] = [
    "raw/operation-count-in-0-1-request",
    "raw/operation-phase-in-0-2-request",
    "raw/operation-window-in-0-3-request",
    "raw/version-99-0",
];

/// The lines of the 0.5 baseline that do not name 0.5 exactly once: the ratio tempo at 0.1 to 0.4 and the probe
/// that names 0.6 (E2).
const G_0_5: [&str; 5] = [
    "c05/raw/tempo-ratio-at-0-1",
    "c05/raw/tempo-ratio-at-0-2",
    "c05/raw/tempo-ratio-at-0-3",
    "c05/raw/tempo-ratio-at-0-4",
    "c05/raw/tempo-ratio-at-0-6",
];

/// The lines of the 0.6 baseline that do not name 0.6 exactly once: the two class A probes (they name 0.7),
/// the two class L lines (an unsupported version) and the malformed version `"99"`.
const G_0_6: [&str; 5] = [
    "c06/raw/version-0-7-is-unsupported",
    "live/contract-0.5/raw/tempo-ratio-at-0-6",
    "live/raw/unsupported-version-0-9",
    "live/raw/version-99",
    "live/raw/version-99-0",
];

/// The probe of the 0.5 baseline that names 0.6 (E2): valid at 0.6 and at 0.7, answered by a committed fixture.
const E2_LABEL: &str = "c05/raw/tempo-ratio-at-0-6";
const E2_ANSWER_FIXTURE: &str = "fixtures/contract-0.6/grid/tempo-ratio-original-probe-at-0-6.json";

/// The class A labels (the 0.6 baseline's requests that name 0.7) and their original requests.
const CLASS_A_LABELS: [&str; 2] = [
    "c06/raw/version-0-7-is-unsupported",
    "live/contract-0.5/raw/tempo-ratio-at-0-6",
];
const CLASS_A_ORIGINALS: [&str; 2] = [
    r#"{"version":"0.7","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[]}"#,
    r#"{"version":"0.7","tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[7]}"#,
];
const CLASS_A_RESULT_FIXTURES: [&str; 2] = [
    "fixtures/contract-0.7/grid/version-0-7-original-probe-at-0-7.json",
    "fixtures/contract-0.7/grid/tempo-ratio-original-probe-at-0-7.json",
];

/// What this build answers to a request that names 0.9, written out in full.
const UNSUPPORTED_0_9: &str = concat!(
    r#"{"kind":"error","version":"0.1","requestedVersion":"0.9","code":"unsupported-version","#,
    r#""message":"Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","#,
    r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
);

/// The counts of the Step 2 inventory (`step2-inventory.md`): lines of class L in each record, class A, and
/// the lines of the 0.1 to 0.3 records the rewrite covers.
const L_PER_RECORD: [usize; 6] = [1, 1, 3, 1, 0, 2];
const A_TOTAL: usize = 2;
const P_TOTAL: usize = 54;
const C_TOTAL: usize = 30;
const G_ONLY_PER_RECORD: [usize; 6] = [0, 0, 0, 3, 5, 1];
const REWRITTEN_PER_RECORD: [usize; 6] = [16, 414, 421, 505, 289, 294];
const LINES_PER_RECORD: [usize; 6] = [869, 457, 945, 512, 339, 329];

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

/// Requires `live` (the 0.7 answer with `from` written back as `to`) to be the recorded answer.
fn assert_is_record(line: &Line, live: &str, from: &str, to: &str) {
    let back = live.replace(from, to);
    if line.kind == "error" {
        assert_eq!(
            Some(&back),
            line.text.as_ref(),
            "{}: the 0.7 error differs from the record",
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

// ---- the five classes of one record --------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    /// Sent again naming 0.7 and equal to its record.
    Rewrite,
    L,
    A,
    G,
    P,
    C,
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
        other => panic!("a record: {other}"),
    }
}

/// `record:label` of every recorded refusal of the position domain (class P), in record order: the lines the
/// 0.6 build answered with another result or refusal, found in the recorded answers.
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
/// support (class L); the requested version tells it from E2 and class A, which name a supported one.
fn is_class_l(line: &Line) -> bool {
    line.text.as_deref().is_some_and(|text| {
        text.contains(r#""code":"unsupported-version""#)
            && json_string(text, "requestedVersion").is_some_and(|v| !SUPPORTED.contains(&v))
    })
}

/// Whether a recorded answer is the unsupported-version refusal of 0.7 (class A).
fn is_class_a(line: &Line) -> bool {
    line.text.as_deref().is_some_and(|text| {
        text.contains(r#""code":"unsupported-version""#)
            && json_string(text, "requestedVersion") == Some("0.7")
    })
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
            _ => &G_0_6,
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
            } else if is_class_a(line) {
                Class::A
            } else if p_keys.contains(&format!("{name}:{}", line.label)) {
                Class::P
            } else if !early && !named_once(input.as_deref().expect("a request")) {
                Class::G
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
    ["0-1", "0-2", "0-3", "0-4", "0-5", "0-6"]
        .into_iter()
        .map(scan)
        .collect()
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

/// The rewritten-version check of every line of class `Rewrite` of a record; returns how many were replayed.
fn replay_rewritten(scan: &Scan) -> usize {
    let mut replayed = 0;
    for ((line, input), class) in scan.lines.iter().zip(&scan.inputs).zip(&scan.classes) {
        if *class != Class::Rewrite {
            continue;
        }
        let input = input.as_deref().expect("a covered line has a request");
        let live = answer_text(&rewrite_version(input, scan.version, "0.7"));
        assert_is_record(
            line,
            &live,
            r#""version":"0.7""#,
            &format!(r#""version":"{}""#, scan.version),
        );
        replayed += 1;
    }
    replayed
}

fn report(scan: &Scan) {
    println!(
        "replay 0.7, record {}: {} lines: {} rewritten, L {}, A {}, G {}, P {}, C {}, not rewritten {}",
        scan.name,
        scan.lines.len(),
        scan.count(Class::Rewrite),
        scan.count(Class::L),
        scan.count(Class::A),
        scan.count(Class::G),
        scan.count(Class::P),
        scan.count(Class::C),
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
fn the_0_1_grid_fixtures_replay_at_0_7_with_only_the_version_changed() {
    rewritten_record("0-1");
}

#[test]
fn the_0_2_generated_requests_and_examples_replay_at_0_7_with_only_the_version_changed() {
    // 400 generated requests and 14 operation examples.
    rewritten_record("0-2");
}

#[test]
fn the_0_3_generated_requests_and_examples_replay_at_0_7_with_only_the_version_changed() {
    // 400 generated requests and 21 operation examples.
    rewritten_record("0-3");
}

#[test]
fn the_0_4_record_replays_at_0_7_with_only_the_version_changed() {
    rewritten_record("0-4");
}

#[test]
fn the_0_5_baseline_replays_at_0_7_with_only_the_version_changed() {
    rewritten_record("0-5");
}

#[test]
fn the_0_6_baseline_replays_at_0_7_with_only_the_version_changed() {
    rewritten_record("0-6");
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
            scan.count(Class::G),
            G_ONLY_PER_RECORD[index],
            "{}: G apart from L and A",
            scan.name
        );
        let sum: usize = [
            Class::Rewrite,
            Class::L,
            Class::A,
            Class::G,
            Class::P,
            Class::C,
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
    // The early records' rewritten lines are the additional cases of 0.1 to 0.3.
    let early: usize = REWRITTEN_PER_RECORD[..3].iter().sum();
    let rewritten = total(Class::Rewrite);
    println!(
        "replay 0.7 groups: rewritten {rewritten} (0.1 to 0.3 records {early}, 0.4 record {}, 0.5 baseline {}, 0.6 baseline {}), \
         L {}, A {}, G {} (as the plan words it, 14, five of them also counted under L or A), P {}, C {}, \
         total of the groups {}, not rewritten {}, lines {}",
        REWRITTEN_PER_RECORD[3],
        REWRITTEN_PER_RECORD[4],
        REWRITTEN_PER_RECORD[5],
        total(Class::L),
        total(Class::A),
        total(Class::G),
        total(Class::P),
        total(Class::C),
        rewritten
            + total(Class::L)
            + total(Class::A)
            + total(Class::G)
            + total(Class::P)
            + total(Class::C),
        total(Class::NotRewritten),
        LINES_PER_RECORD.iter().sum::<usize>(),
    );
    assert_eq!(rewritten, REWRITTEN_PER_RECORD.iter().sum::<usize>());
    assert_eq!(total(Class::L), L_PER_RECORD.iter().sum::<usize>());
    assert_eq!(total(Class::L), 8);
    assert_eq!(total(Class::A), A_TOTAL);
    assert_eq!(total(Class::G), G_ONLY_PER_RECORD.iter().sum::<usize>());
    assert_eq!(total(Class::G), 9);
    assert_eq!(
        G_0_4.len() + G_0_5.len() + G_0_6.len(),
        14,
        "the plan's count of G, before the overlaps with L and A are taken out"
    );
    assert_eq!(total(Class::P), P_TOTAL);
    assert_eq!(total(Class::C), C_TOTAL);
    assert_eq!(
        rewritten
            + total(Class::L)
            + total(Class::A)
            + total(Class::G)
            + total(Class::P)
            + total(Class::C)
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
                !input.contains(r#""version":"0.7""#),
                "{}: an L request names no supported version the rewrite could replace",
                line.label
            );
            count += 1;
        }
    }
    assert_eq!(count, 8);
}

// ---- class A: the version-activation probes ----------------------------------------------------------

#[test]
fn class_a_the_requests_that_named_0_7_are_retargeted_and_their_original_bytes_give_the_committed_result()
 {
    let scan = scan("0-6");
    let found: Vec<&str> = scan
        .of(Class::A)
        .into_iter()
        .map(|(line, _)| line.label.as_str())
        .collect();
    assert_eq!(found, CLASS_A_LABELS);
    // No other record has a refusal of 0.7.
    for other in scans().iter().filter(|other| other.name != "0-6") {
        assert_eq!(other.count(Class::A), 0, "{}", other.name);
    }
    for (((line, live), original), result_fixture) in scan
        .of(Class::A)
        .into_iter()
        .zip(CLASS_A_ORIGINALS)
        .zip(CLASS_A_RESULT_FIXTURES)
    {
        let label = &line.label;
        assert_eq!(
            Some(sha256_hex(original.as_bytes())),
            line.request_digest,
            "{label}: the literal is the recorded request"
        );
        assert_eq!(line.kind, "error", "{label}: the 0.6 build refused it");
        let retargeted = original.replacen(r#""version":"0.7""#, r#""version":"0.9""#, 1);
        assert_ne!(retargeted, original, "{label}");
        assert_eq!(
            live, retargeted,
            "{label}: the live request is the 0.9 retarget"
        );
        assert_eq!(answer_text(live), UNSUPPORTED_0_9, "{label}: the retarget");
        let fixture = parse_grid_fixture(&read(result_fixture))
            .unwrap_or_else(|error| panic!("{result_fixture}: {error:?}"));
        assert_eq!(fixture.request, original, "{label}");
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{label}: the committed 0.7 answer is a grid result");
        };
        assert_eq!(
            answer_encoded(original.as_bytes()).as_ref(),
            Ok(expected),
            "{label}: the original bytes give the committed 0.7 result"
        );
    }
}

// ---- class G: the inherited gating lines ----------------------------------------------------------------

#[test]
fn class_g_the_gating_lines_are_the_scanned_constants_and_each_answers_as_written() {
    let mut count = 0;
    for scan in scans() {
        for (line, input) in scan.of(Class::G) {
            if line.label == E2_LABEL {
                // Valid at 0.6 and at 0.7: the committed fixture is the explicit expectation. Its request
                // is the original (naming 0.6); the live file is that request retargeted to 0.9.
                let fixture = parse_grid_fixture(&read(E2_ANSWER_FIXTURE))
                    .unwrap_or_else(|error| panic!("{E2_ANSWER_FIXTURE}: {error:?}"));
                assert_eq!(
                    fixture
                        .request
                        .replacen(r#""version":"0.6""#, r#""version":"0.9""#, 1),
                    input,
                    "{}",
                    line.label
                );
                let Outcome::GridResult(expected) = &fixture.expected else {
                    panic!("E2 expects a grid result");
                };
                assert_eq!(
                    answer_encoded(fixture.request.as_bytes()).as_ref(),
                    Ok(expected),
                    "{}",
                    line.label
                );
            } else {
                assert_is_record(line, &answer_text(input), "0.7", "0.7");
            }
            if let Some(digest) = &line.request_digest {
                assert_eq!(&sha256_hex(input.as_bytes()), digest, "{}", line.label);
            }
            count += 1;
        }
    }
    assert_eq!(count, 9);
}

// ---- class P: the position-domain lines ----------------------------------------------------------------

#[test]
fn class_p_every_position_domain_line_equals_its_0_6_expected_outcome_when_rewritten_to_0_7() {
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
        let live = answer_text(&rewrite_version(input, version, "0.7"));
        assert_is_record(line, &live, r#""version":"0.7""#, r#""version":"0.6""#);
        if line.kind != "error" {
            assert!(live.contains(r#""version":"0.7""#), "{}", line.label);
        }
    }
}

// ---- class C: the requests that carry `changes` -----------------------------------------------------------

#[test]
fn class_c_every_changes_probe_is_the_0_6_refusal_as_written_and_its_explicit_response_at_0_7() {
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

        // Rewritten to 0.7: the explicit response.
        let rewritten = rewrite_version(input, "0.6", "0.7");
        let live = answer_text(&rewritten);
        if want.kind == "error" {
            assert_eq!(Some(&live), want.text.as_ref(), "{}", line.label);
            assert!(live.contains(r#""version":"0.7""#), "{}", line.label);
            refusals += 1;
        } else {
            assert_eq!(live.len(), want.length, "{}", line.label);
            assert_eq!(sha256_hex(live.as_bytes()), want.digest, "{}", line.label);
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
    println!("replay 0.7 class C: {results} results and {refusals} refusals at 0.7");
    assert_eq!(results + refusals, C_TOTAL);
}

#[test]
fn class_c_no_other_recorded_request_carries_changes() {
    for scan in scans() {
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
    // The recorded answers mention `changes` only in the probes' refusals.
    for name in RECORDS {
        let mentions = record(name)
            .iter()
            .filter(|line| {
                line.text
                    .as_deref()
                    .is_some_and(|text| text.contains(r#""changes""#))
            })
            .count();
        assert_eq!(mentions, if name == "0-6" { C_TOTAL } else { 0 }, "{name}");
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
