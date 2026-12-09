//! Contract 0.6 replays the frozen records with the version rewritten, and states every exception.
//!
//! * The generated requests and the committed examples of the 0.1, 0.2 and 0.3 records (the 16 grid fixtures
//!   of 0.1; the 400 generated `resolve` and `reexpress` requests and the 14 operation examples of 0.2; the
//!   400 generated `locate` and `offset` requests and the 21 operation examples of 0.3): the same rewrite. The
//!   other lines of those records are raw cases about their own version's gating, replayed as written by the
//!   compat tests, and the 821 matrix requests of the 0.1 record are replayed at 0.6 by the cross-surface
//!   matrix (`crates/timetravel-cli/tests/matrix.rs`).
//! * The 0.4 record (`fixtures/compat/outcomes-0-4.tsv`): every request that names `"0.4"` is sent again
//!   naming `"0.6"`; the 0.6 answer, with `"version":"0.6"` written back as `"0.4"`, must equal the record
//!   (an error by exact text, a result by byte length and SHA-256).
//! * The 0.5 baseline (`fixtures/compat/outcomes-0-5.tsv`): the same with `"0.5"`.
//!
//! The lines outside these replays, and why:
//!
//! * the four lines of the 0.4 record that name an operation their own version did not know, or an
//!   unsupported version (there is no 0.4 to rewrite);
//! * the lines that do not name 0.5 exactly once in the 0.5 baseline (the ratio-tempo probes at 0.1 to 0.4, and
//!   E2);
//! * **E2**, the probe that named 0.6 and is a valid request now (checked in `compat_0_6.rs`);
//! * **E3**, the recorded refusals of the position domain (a bar or start bar below 1, a signed frame or amount
//!   of seconds, a target before bar 1 reached from nonnegative inputs). At 0.6 they are results or other
//!   refusals; each has the answer the independent model derived, in `fixtures/contract-0.6/e3-expected.tsv`.
//!   The set is found here from the recorded answers and must equal that file's keys. Each is also replayed as
//!   written at its own version by the compat tests (the same refusal).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::encode_answer_outcome;
use timetravel_contract::fixtures::{parse_operation_example, parse_raw_input_case};
use timetravel_engine::api::answer_any_encoded;

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;
use compat_sha256::sha256_hex;

const OPERATIONS_0_4: [&str; 5] = ["window", "count", "phase", "unphase", "coincidence"];
const GENERATED_PER_OPERATION_0_4: usize = 80;
const RECORDS: [&str; 5] = ["0-1", "0-2", "0-3", "0-4", "0-5"];

/// The lines of the 0.4 record the rewrite leaves out for a reason other than E3: the three that name an
/// operation their own version did not recognise and the one with an unsupported version.
const NOT_REPLAYED_0_4: [&str; 4] = [
    "raw/operation-count-in-0-1-request",
    "raw/operation-phase-in-0-2-request",
    "raw/operation-window-in-0-3-request",
    "raw/version-99-0",
];

/// The lines of the 0.5 baseline that do not name 0.5 exactly once: the ratio tempo at 0.1 to 0.4 and the probe
/// that names 0.6 (E2).
const NOT_REPLAYED_0_5: [&str; 5] = [
    "c05/raw/tempo-ratio-at-0-1",
    "c05/raw/tempo-ratio-at-0-2",
    "c05/raw/tempo-ratio-at-0-3",
    "c05/raw/tempo-ratio-at-0-4",
    "c05/raw/tempo-ratio-at-0-6",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    let path = root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

struct Line {
    label: String,
    kind: String,
    length: usize,
    digest: String,
    /// The full text of an error (the last column).
    text: Option<String>,
}

fn parse_lines(content: &str) -> Vec<Line> {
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
                text: (kind == "error")
                    .then(|| (*columns.last().expect("a last column")).to_owned()),
                kind,
            }
        })
        .collect()
}

fn record(name: &str) -> Vec<Line> {
    parse_lines(&read(&format!("fixtures/compat/outcomes-{name}.tsv")))
}

fn lines_of(relative: &str) -> Vec<String> {
    read(relative).lines().map(str::to_owned).collect()
}

/// The bytes of a recorded label of the 0.1 to 0.4 records: a committed operation example, a raw case or a
/// generated request of the 0.4 record (`generated`).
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

/// The bytes of a label of the 0.5 baseline: a live fixture of contract 0.5, a generated request or a probe.
fn input_of_0_5(label: &str, lines: &[Line], generated: &[String]) -> Vec<u8> {
    let parts: Vec<&str> = label.split('/').collect();
    match parts.as_slice() {
        ["c05", "grid", name] => {
            let text = read(&format!("fixtures/contract-0.5/grid/{name}.json"));
            timetravel_contract::fixtures::parse_grid_fixture(&text)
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
            // The generated and probe requests follow the 93 fixtures, in the record's order.
            let first = lines
                .iter()
                .position(|line| line.label.starts_with("gen/"))
                .expect("a generated line");
            let index = lines
                .iter()
                .position(|line| line.label == label)
                .unwrap_or_else(|| panic!("{label} is in the record"));
            generated[index - first].as_bytes().to_vec()
        }
        _ => panic!("a label of the 0.5 baseline: {label}"),
    }
}

/// Requires `live` (the 0.6 answer with `from` written back as `to`) to be the recorded answer.
fn assert_is_record(line: &Line, live: &str, from: &str, to: &str) {
    let back = live.replace(from, to);
    if line.kind == "error" {
        assert_eq!(
            Some(&back),
            line.text.as_ref(),
            "{}: the 0.6 error differs from the record",
            line.label
        );
    } else {
        assert_eq!(back.len(), line.length, "{}", line.label);
        assert_eq!(sha256_hex(back.as_bytes()), line.digest, "{}", line.label);
    }
}

fn answer_text(input: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(input.as_bytes()))
}

// ---- E3: the recorded refusals of the position domain, found in the recorded answers ----------

/// The value of `"name":"..."` in an error text.
fn json_string<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let marker = format!(r#""{name}":""#);
    let start = text.find(&marker)? + marker.len();
    let end = text[start..].find('"')? + start;
    Some(&text[start..end])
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

/// `record:label` of every recorded refusal of the position domain, in record order.
fn e3_keys() -> Vec<String> {
    let mut keys = Vec::new();
    for name in RECORDS {
        for line in record(name) {
            if line.text.as_deref().is_some_and(is_position_domain_refusal) {
                keys.push(format!("{name}:{}", line.label));
            }
        }
    }
    keys
}

fn rewrite_version(request: &str, from: &str) -> String {
    let old = format!(r#""version":"{from}""#);
    assert_eq!(
        request.matches(&old).count(),
        1,
        "the request names {from} once"
    );
    request.replacen(&old, r#""version":"0.6""#, 1)
}

#[test]
fn the_frozen_0_4_record_replays_at_0_6_with_only_the_version_changed() {
    let generated = lines_of("fixtures/compat/generated-0-4.jsonl");
    assert_eq!(
        generated.len(),
        OPERATIONS_0_4.len() * GENERATED_PER_OPERATION_0_4
    );
    let lines = record("0-4");
    assert_eq!(lines.len(), 73 + 39 + generated.len());
    let e3: Vec<String> = e3_keys()
        .into_iter()
        .filter_map(|key| key.strip_prefix("0-4:").map(str::to_owned))
        .collect();
    assert_eq!(
        e3,
        [
            "raw/grid-0-4-error-carries-0-4",
            "raw/unphase-before-origin",
            "raw/window-first-frame-sign"
        ]
    );
    let mut replayed = 0;
    for line in &lines {
        if NOT_REPLAYED_0_4.contains(&line.label.as_str()) || e3.contains(&line.label) {
            continue;
        }
        let input = String::from_utf8(input_of_old(&line.label, &generated))
            .unwrap_or_else(|_| panic!("{}: a UTF-8 request", line.label));
        let live = answer_text(&rewrite_version(&input, "0.4"));
        assert_is_record(line, &live, r#""version":"0.6""#, r#""version":"0.4""#);
        replayed += 1;
    }
    assert_eq!(replayed, lines.len() - NOT_REPLAYED_0_4.len() - e3.len());
}

#[test]
fn the_frozen_0_5_baseline_replays_at_0_6_with_only_the_version_changed() {
    let generated = lines_of("fixtures/compat/generated-0-5.jsonl");
    let lines = record("0-5");
    let e3: BTreeSet<String> = e3_keys()
        .into_iter()
        .filter_map(|key| key.strip_prefix("0-5:").map(str::to_owned))
        .collect();
    assert_eq!(e3.len(), 45, "the baseline's own position-domain refusals");
    let mut replayed = 0;
    let mut skipped = Vec::new();
    for line in &lines {
        if e3.contains(&line.label) {
            continue;
        }
        let input = String::from_utf8(input_of_0_5(&line.label, &lines, &generated))
            .unwrap_or_else(|_| panic!("{}: a UTF-8 request", line.label));
        if input.matches(r#""version":"0.5""#).count() != 1 {
            skipped.push(line.label.as_str());
            continue;
        }
        let live = answer_text(&rewrite_version(&input, "0.5"));
        assert_is_record(line, &live, r#""version":"0.6""#, r#""version":"0.5""#);
        replayed += 1;
    }
    assert_eq!(
        skipped, NOT_REPLAYED_0_5,
        "the lines that do not name 0.5 once"
    );
    assert_eq!(replayed, lines.len() - e3.len() - NOT_REPLAYED_0_5.len());
}

#[test]
fn e3_every_recorded_refusal_of_the_position_domain_has_the_model_answer_at_0_6() {
    let expected = read("fixtures/contract-0.6/e3-expected.tsv");
    let expected = parse_lines(&expected);
    let found = e3_keys();
    assert_eq!(
        found.len(),
        54,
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
    let generated_0_5 = lines_of("fixtures/compat/generated-0-5.jsonl");
    let lines_0_5 = record("0-5");
    for line in &expected {
        let (record_name, label) = line.label.split_once(':').expect("a record:label key");
        let input = if record_name == "0-5" {
            input_of_0_5(label, &lines_0_5, &generated_0_5)
        } else {
            input_of_old(label, &[])
        };
        let input = String::from_utf8(input).expect("UTF-8");
        let version = json_string(&input, "version").expect("the request names a version");
        let live = answer_text(&rewrite_version(&input, version));
        if line.kind == "error" {
            assert_eq!(Some(&live), line.text.as_ref(), "{}", line.label);
        } else {
            assert_eq!(live.len(), line.length, "{}", line.label);
            assert_eq!(sha256_hex(live.as_bytes()), line.digest, "{}", line.label);
            assert!(live.contains(r#""version":"0.6""#), "{}", line.label);
        }
    }
}

#[test]
fn e3_the_two_nonnegative_before_origin_lines_are_results_at_0_6() {
    // `raw/offset-before-origin` and `raw/unphase-before-origin` give a target before bar 1 from nonnegative
    // inputs: before-origin at 0.3 and 0.4, a result at 0.6.
    let expected = parse_lines(&read("fixtures/contract-0.6/e3-expected.tsv"));
    for key in [
        "0-3:raw/offset-before-origin",
        "0-4:raw/unphase-before-origin",
    ] {
        let line = expected
            .iter()
            .find(|line| line.label == key)
            .unwrap_or_else(|| panic!("{key} is in e3-expected.tsv"));
        assert_ne!(line.kind, "error", "{key}");
    }
}

// ---- the 0.1, 0.2 and 0.3 records: their generated requests and committed examples ----------------

/// The request of a line of the 0.1 to 0.3 records that this replay covers: a generated request (the
/// `n`th of its operation in the record's jsonl file), an operation example or a grid fixture.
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
                timetravel_contract::fixtures::parse_grid_fixture(&text)
                    .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                    .request
                    .into_bytes(),
            )
        }
        _ => None,
    }
}

/// Replays the covered lines of an early record at 0.6 and returns how many were replayed.
fn replay_early(name: &str, version: &str, generated_file: Option<&str>) -> usize {
    let generated = generated_file.map_or_else(Vec::new, lines_of);
    let mut replayed = 0;
    for line in record(name) {
        // The 0.3 record repeats the 0.2 record's lines under `0-2/`: the 0.2 replay covers them.
        let Some(bytes) = (!line.label.starts_with("0-2/"))
            .then(|| input_of_early(&line.label, &generated))
            .flatten()
        else {
            continue;
        };
        let input =
            String::from_utf8(bytes).unwrap_or_else(|_| panic!("{}: a UTF-8 request", line.label));
        let live = answer_text(&rewrite_version(&input, version));
        assert_is_record(
            &line,
            &live,
            r#""version":"0.6""#,
            &format!(r#""version":"{version}""#),
        );
        replayed += 1;
    }
    replayed
}

#[test]
fn the_frozen_0_1_grid_fixtures_replay_at_0_6_with_only_the_version_changed() {
    assert_eq!(replay_early("0-1", "0.1", None), 16);
}

#[test]
fn the_frozen_0_2_generated_requests_and_examples_replay_at_0_6_with_only_the_version_changed() {
    // 400 generated requests and 14 operation examples (the record's other lines are raw cases, the
    // inverse requests and the 0.1 record's matrix, covered elsewhere).
    assert_eq!(
        replay_early("0-2", "0.2", Some("fixtures/compat/generated-0-2.jsonl")),
        400 + 14
    );
}

#[test]
fn the_frozen_0_3_generated_requests_and_examples_replay_at_0_6_with_only_the_version_changed() {
    assert_eq!(
        replay_early("0-3", "0.3", Some("fixtures/compat/generated-0-3.jsonl")),
        400 + 21
    );
}
