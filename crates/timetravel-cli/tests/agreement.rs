//! Cross-surface agreement (BR5.4, NFR2.1, NFR10.1; contract 0.2).
//!
//! The same input goes to every surface that can take it and the output text is
//! compared byte for byte:
//!
//! 1. the library (the dispatcher, `answer_any_encoded`, then the shared
//!    encoder);
//! 2. the real `timetravel` program, run as a subprocess (a result arrives on
//!    standard output, an error on standard error; only that stream choice is
//!    normalised away, then the one line is compared);
//! 3. the bridge's plain text entry; and
//! 4. the **compiled** WebAssembly bridge, built for Node with `wasm-bindgen`
//!    and run by `scripts/wasm-agreement.mjs`.
//!
//! The library's text is also anchored to the recorded fixtures, so every
//! surface agreeing with the library is agreeing with the contract and not with
//! a shared mistake. The bridge takes text only (BR5.3), so the one bytes case
//! (invalid UTF-8) runs through the library and the command line tool. The
//! Wasm text interface cannot receive those raw bytes, and the Rust and command
//! line byte paths keep covering them.
//!
//! Contract 0.2 adds, on all four surfaces: every operation example
//! (`fixtures/envelope`, `resolve`, `reexpress`), the 19 raw cases it added,
//! the generated 10,001-point request, the legacy requests against the frozen
//! 0.1 baseline `fixtures/compat/outcomes-0-1.tsv` (the exact text of an error,
//! the length and SHA-256 of a result), the one baseline line that changes on
//! purpose (`version-99-0`), the resolve side of the shared inverse fixtures,
//! the 0.2 replay of the light set and a 0.1 request that names an operation.
//! Every Node case goes in the one batch.
//!
//! Contract 0.3 adds, on all four surfaces: the 21 `locate` and `offset`
//! examples (`fixtures/locate`, `fixtures/offset`; the 20 raw cases 0.3 added
//! run in the raw-input test), the legacy requests against both frozen
//! baselines (`outcomes-0-1.tsv` and `outcomes-0-2.tsv`; `version-99-0` is the
//! one line of each that changes, checked apart), every other unsupported
//! version, the 0.3 replays (the light set, and the 0.2 record with the
//! requests that name `locate` or `offset` excluded and pinned), the version
//! gating of the two new operations, and the 20 shared inverse pairs in the
//! locate direction. Every Node case goes in the one batch.
//!
//! Contract 0.4 adds, on all four surfaces: the 73 `window`, `count`, `phase`,
//! `unphase` and `coincidence` examples (`fixtures/window`, `count`, `phase`,
//! `unphase`, `coincidence`), each equal to its committed `expected` member
//! byte for byte (the file's layout removed) and also answered by the typed
//! entry of its operation, the 38 raw cases 0.4 adds (each equal to its
//! committed error; where the request decodes, the typed entry gives the same
//! error), the two raw cases whose answer changed (`version-99-0` and
//! `unsupported-version-0-9`, which now list four supported versions), and the
//! version gating of the new operation names. The 0.4 expectations were derived
//! by the independent Python model under `fixtures/derivation/`; the frozen-record
//! and replay checks of 0.4 are `compat_0_4.rs` and the version-list checks that
//! follow the 0.1, 0.2 and 0.3 records (plan Step 9). Every Node case goes in the
//! one batch.
//!
//! Plan Step 9 adds, on all four surfaces, the 0.4 compatibility checks: the
//! 0.3 record (`outcomes-0-3.tsv` with `generated-0-3.jsonl`, read here and never
//! written) next to the 0.1 and 0.2 records; the unsupported-version lines, the
//! only ones whose answer changes, checked apart (`version-99-0` in all three
//! records, `unsupported-version-0-9` in the 0.3 record), each equal to its committed
//! answer, which lists four versions, and every other unsupported version listing
//! the same four; the replays under 0.4 (the light set with `operation` omitted and
//! `grid`, the 0.2 record and the 0.3 record's own cases by the operation each
//! names), giving the record's answer with only the version changed; the requests
//! that name an operation 0.4 newly recognizes, excluded and pinned exactly; and the
//! gating of the five new operation names by 0.1, 0.2, 0.3 and 0.4.
//!
//! Node and the WebAssembly toolchain are required test runners: if one is
//! missing the Node step FAILS with the fix named. It is never skipped.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use timetravel_bridge::handle_request;
use timetravel_contract::fixtures::{
    InverseCase, parse_grid_fixture, parse_inverse_case, parse_operation_example,
    parse_raw_input_case,
};
use timetravel_contract::{
    Answer, AnswerOutcome, ContractError, ErrorCode, GridResult, Outcome, decode_answer,
    decode_outcome, encode_answer, encode_error, encode_outcome, encode_result, limits,
};
use timetravel_engine::api::{answer_any_encoded, answer_encoded};

// The process runner with its bounded wait, the Node runner and the difference
// reporter are shared with `process.rs` and `matrix.rs`.
mod support;
use support::{sha256_hex, workspace_root};

// The typed entries of the five 0.4 operations, built from the decoded request.
#[path = "support/typed_0_4.rs"]
mod typed_0_4;

// ---- the cases ------------------------------------------------------------

/// One input and the outcome text the contract expects for it.
#[derive(Clone)]
struct Case {
    name: String,
    bytes: Vec<u8>,
    expected: String,
}

/// The 20 raw cases that contract 0.3 adds to `fixtures/raw/`: not part of the
/// frozen baselines (the 0.1 record holds the 29 raw inputs of 0.1, and the
/// cases 0.2 added are not in it either). Their cross-surface agreement with
/// their recorded errors belongs to the new-fixture checks of 0.3.
const RAW_ADDED_FOR_0_3: [&str; 20] = [
    "grid-0-3-error-carries-0-3",
    "locate-bar-beyond-the-limit",
    "locate-field-from-resolve",
    "locate-item-form",
    "locate-negative-frame",
    "locate-output-beyond-bound",
    "locate-remainder-not-below-one",
    "locate-seconds-denominator-zero",
    "offset-amount-negative-zero",
    "offset-amount-plus-sign",
    "offset-bar-beyond-the-limit",
    "offset-before-origin",
    "offset-missing-by",
    "offset-target-beyond-bound",
    "offset-unit-not-allowed",
    "operation-locate-in-0-1-request",
    "operation-not-in-0-3",
    "operation-offset-in-0-2-request",
    "quantize-tick-beyond-the-bar-limit",
    "unsupported-version-0-9",
];

/// The 38 raw cases that contract 0.4 adds to `fixtures/raw/` (contract section
/// 6.4). The two cases whose answer 0.4 changed, `version-99-0` and
/// `unsupported-version-0-9`, are not among them: they are older files with a new
/// expected error, checked apart. Not part of the frozen baselines.
const RAW_ADDED_FOR_0_4: [&str; 38] = [
    "coincidence-count-negative",
    "coincidence-count-over-limit",
    "coincidence-no-cycles",
    "coincidence-period-beyond-bound",
    "coincidence-point-beyond-the-last-bar",
    "coincidence-too-many-cycles",
    "coincidence-unit-mix",
    "coincidence-zero-cycle",
    "count-beyond-the-endpoint-nearest-frame",
    "count-beyond-the-endpoint-time",
    "count-with-frame-rounding",
    "grid-0-4-error-carries-0-4",
    "operation-count-in-0-1-request",
    "operation-not-in-0-4",
    "operation-phase-in-0-2-request",
    "operation-window-in-0-3-request",
    "phase-cycle-index-beyond-bound",
    "phase-instant-beyond-the-last-bar",
    "phase-instant-item-form",
    "phase-negative-cycle",
    "phase-unit-not-allowed",
    "phase-zero-cycle",
    "unphase-bar-beyond-the-limit",
    "unphase-before-origin",
    "unphase-cycle-plus-sign",
    "unphase-missing-phase",
    "unphase-phase-negative",
    "unphase-phase-one",
    "window-5001-bars-over-the-cap",
    "window-assign-not-allowed",
    "window-beyond-the-endpoint-fractional-end",
    "window-beyond-the-endpoint-nearest-frame",
    "window-beyond-the-endpoint-time",
    "window-control-grid-for-the-bar-is-refused",
    "window-end-before-first",
    "window-first-frame-sign",
    "window-one-beyond-the-positions-limit",
    "window-with-grid-field",
];

impl Case {
    /// The input as text, when it is valid UTF-8 (the bridge takes text only).
    fn text(&self) -> Option<&str> {
        std::str::from_utf8(&self.bytes).ok()
    }
}

fn json_files(folder: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(workspace_root().join("fixtures").join(folder))
        .expect("the fixture folder exists")
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    paths
}

/// The cases of one folder of grid-shaped fixtures (`fixtures/grid`,
/// `fixtures/viewer`), named `<prefix>/<fixture name>`.
fn grid_shaped_cases(folder: &str, prefix: &str) -> Vec<Case> {
    json_files(folder)
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable fixture");
            let fixture = parse_grid_fixture(&text).expect("a grid fixture");
            let Outcome::GridResult(result) = &fixture.expected else {
                panic!("{}: a grid fixture expects a result", fixture.name);
            };
            Case {
                name: format!("{prefix}/{}", fixture.name),
                bytes: fixture.request.clone().into_bytes(),
                expected: encode_result(result),
            }
        })
        .collect()
}

fn grid_cases() -> Vec<Case> {
    grid_shaped_cases("grid", "grid")
}

/// The two pinned-tile requests the viewer asks for (`fixtures/viewer`).
fn viewer_cases() -> Vec<Case> {
    grid_shaped_cases("viewer", "viewer")
}

/// The text of an outcome of any operation: the answer, or the error.
fn outcome_text(outcome: &AnswerOutcome) -> String {
    match outcome {
        AnswerOutcome::Answer(answer) => encode_answer(answer),
        AnswerOutcome::Error(error) => encode_error(error),
    }
}

/// The operation examples of contract 0.2 (`fixtures/envelope`, `resolve`,
/// `reexpress`), named `<folder>/<example name>`. Each expects the text of its
/// recorded result or error.
fn operation_cases(folder: &str) -> Vec<Case> {
    json_files(folder)
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable example");
            let example = parse_operation_example(&text).expect("an operation example");
            assert_eq!(
                path.file_stem().and_then(|stem| stem.to_str()),
                Some(example.name.as_str()),
                "the file is named after its example"
            );
            Case {
                name: format!("{folder}/{}", example.name),
                bytes: example.request.clone().into_bytes(),
                expected: outcome_text(&example.expected),
            }
        })
        .collect()
}

/// The three operation folders, in order.
const OPERATION_FOLDERS: [&str; 3] = ["envelope", "resolve", "reexpress"];

fn all_operation_cases() -> Vec<Case> {
    OPERATION_FOLDERS
        .into_iter()
        .flat_map(operation_cases)
        .collect()
}

/// The two folders of contract 0.3 examples, in order, with the number of
/// examples each holds and the `kind` of its results.
const TIMING_FOLDERS: [(&str, usize, &str); 2] = [
    ("locate", 12, "locate-result"),
    ("offset", 9, "offset-result"),
];

/// The 12 `locate` and 9 `offset` examples (`fixtures/locate`, `fixtures/offset`),
/// named `<folder>/<example name>`.
fn timing_cases() -> Vec<Case> {
    TIMING_FOLDERS
        .into_iter()
        .flat_map(|(folder, _, _)| operation_cases(folder))
        .collect()
}

/// The five folders of contract 0.4 examples, in order, with the number of
/// examples each holds and the `kind` of its results.
const WINDOW_FOLDERS: [(&str, usize, &str); 5] = [
    ("window", 31, "window-result"),
    ("count", 13, "count-result"),
    ("phase", 12, "phase-result"),
    ("unphase", 6, "unphase-result"),
    ("coincidence", 11, "coincidence-result"),
];

/// The 73 examples of `fixtures/window`, `count`, `phase`, `unphase` and
/// `coincidence`, named `<folder>/<example name>`.
fn window_cases() -> Vec<Case> {
    WINDOW_FOLDERS
        .into_iter()
        .flat_map(|(folder, _, _)| operation_cases(folder))
        .collect()
}

/// The `expected` member of an example file as it is committed, with the layout
/// (the whitespace outside the strings; these results have no whitespace inside
/// a string) removed: the compact document the library must write, byte for
/// byte. Unlike `Case::expected`, it never passes through the contract's parser
/// and encoder, so it also pins the key order of the file.
fn committed_expected_text(folder: &str, name: &str) -> String {
    let path = workspace_root()
        .join("fixtures")
        .join(folder)
        .join(format!("{name}.json"));
    let text = fs::read_to_string(&path).expect("a readable example");
    let start = text.find("\"expected\":").expect("an expected member") + "\"expected\":".len();
    let body = text[start..]
        .trim_end()
        .strip_suffix('}')
        .expect("the example object closes after its expected member");
    body.chars().filter(|c| !c.is_whitespace()).collect()
}

/// A valid 0.2 `resolve` request with 10,001 identical minimal coordinates, one
/// past the limit of 10,000 points: generated here and never stored (it is
/// about 660 KB, over the 60,000-byte limit for stored files, and under the
/// request cap). The timeline is the one of the acceptance case: 120
/// quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz. The expected text is written
/// out here, not taken from the library.
fn too_many_points_case() -> Case {
    let point = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#;
    let points = vec![point; 10_001].join(",");
    let text = format!(
        concat!(
            r#"{{"version":"0.2","operation":"resolve","#,
            r#""tempo":{{"value":"120","note":"quarter"}},"#,
            r#""meter":{{"numerator":4,"denominator":4}},"#,
            r#""beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{points}]}}"#
        ),
        points = points
    );
    assert!(
        text.len() > 600_000 && text.len() < limits::REQUEST_BYTES,
        "the request is {} bytes",
        text.len()
    );
    Case {
        name: "generated/resolve-10001-points".to_owned(),
        bytes: text.into_bytes(),
        expected: concat!(
            r#"{"kind":"error","version":"0.2","code":"limit-exceeded","field":"points","#,
            r#""limit":{"name":"points-per-request","value":"10000"},"#,
            r#""message":"The request lists more than 10000 points."}"#
        )
        .to_owned(),
    }
}

fn raw_cases() -> Vec<Case> {
    json_files("raw")
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable case");
            let case = parse_raw_input_case(&text).expect("a raw-input case");
            let bytes = case.input.to_bytes();
            Case {
                name: format!("raw/{}", case.name),
                bytes,
                expected: encode_error(&case.expected),
            }
        })
        .collect()
}

/// The 13 grid fixtures, 41 operation examples and 39 raw cases of contract 0.5
/// (`fixtures/contract-0.5/`), named `contract-0.5/<folder>/<name>`.
fn contract_0_5_cases() -> Vec<Case> {
    let mut cases = grid_shaped_cases("contract-0.5/grid", "contract-0.5/grid");
    cases.extend(operation_cases("contract-0.5/ops"));
    cases.extend(json_files("contract-0.5/raw").into_iter().map(|path| {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text).expect("a raw-input case");
        Case {
            name: format!("contract-0.5/raw/{}", case.name),
            bytes: case.input.to_bytes(),
            expected: encode_error(&case.expected),
        }
    }));
    cases
}

/// The 7 grid fixtures, 56 operation examples and 32 raw cases of contract 0.6
/// (`fixtures/contract-0.6/`, pre-roll and signed positions), named
/// `contract-0.6/<folder>/<name>`.
fn contract_0_6_cases() -> Vec<Case> {
    let mut cases = grid_shaped_cases("contract-0.6/grid", "contract-0.6/grid");
    cases.extend(operation_cases("contract-0.6/ops"));
    cases.extend(json_files("contract-0.6/raw").into_iter().map(|path| {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text).expect("a raw-input case");
        Case {
            name: format!("contract-0.6/raw/{}", case.name),
            bytes: case.input.to_bytes(),
            expected: encode_error(&case.expected),
        }
    }));
    cases
}

/// The 8 grid fixtures, 59 operation examples and 41 raw cases of contract 0.7
/// (`fixtures/contract-0.7/`, tempo and meter maps), named
/// `contract-0.7/<folder>/<name>`.
fn contract_0_7_cases() -> Vec<Case> {
    let mut cases = grid_shaped_cases("contract-0.7/grid", "contract-0.7/grid");
    cases.extend(operation_cases("contract-0.7/ops"));
    cases.extend(json_files("contract-0.7/raw").into_iter().map(|path| {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text).expect("a raw-input case");
        Case {
            name: format!("contract-0.7/raw/{}", case.name),
            bytes: case.input.to_bytes(),
            expected: encode_error(&case.expected),
        }
    }));
    cases
}

/// The 1 grid fixture, 5 operation examples and 6 raw cases of contract 0.8 (`fixtures/contract-0.8/`,
/// pulse trains and the original version probe), named `contract-0.8/<folder>/<name>`.
fn contract_0_8_cases() -> Vec<Case> {
    let mut cases = grid_shaped_cases("contract-0.8/grid", "contract-0.8/grid");
    cases.extend(operation_cases("contract-0.8/ops"));
    cases.extend(json_files("contract-0.8/raw").into_iter().map(|path| {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text).expect("a raw-input case");
        Case {
            name: format!("contract-0.8/raw/{}", case.name),
            bytes: case.input.to_bytes(),
            expected: encode_error(&case.expected),
        }
    }));
    cases
}

/// One byte over the cap, generated and never stored (NFR10.7).
fn oversized_case() -> Case {
    let mut bytes = br#"{"version":"0.1"}"#.to_vec();
    bytes.resize(limits::REQUEST_BYTES + 1, b' ');
    Case {
        name: "generated/oversized-request".to_owned(),
        bytes,
        expected: encode_error(&ContractError::request_bytes()),
    }
}

const ONE_BAR: &str = "grid/one-bar-divisions-5-6";

/// The one-bar request with its tempo changed to 121 (S10). U1 refused it as
/// `not-yet-supported`; it is a result now. There is no committed fixture, so
/// the expected text is the library's (the comparison point, BR4.1), and
/// `agreement_tempo_121_...` anchors it to an independently worked value.
fn tempo_121_case() -> Case {
    let one_bar = String::from_utf8(find(&grid_cases(), ONE_BAR).bytes).expect("text");
    let request = one_bar.replacen(r#""value":"120""#, r#""value":"121""#, 1);
    assert_ne!(request, one_bar, "the tempo was not changed");
    let bytes = request.into_bytes();
    let expected = encode_outcome(&answer_encoded(&bytes));
    Case {
        name: "generated/tempo-121".to_owned(),
        bytes,
        expected,
    }
}

/// A valid request padded with spaces to exactly the cap (S7): it is decoded
/// like any other, so its result is the one-bar fixture's.
fn exact_cap_case() -> Case {
    let one_bar = find(&grid_cases(), ONE_BAR);
    let mut bytes = one_bar.bytes;
    bytes.resize(limits::REQUEST_BYTES, b' ');
    Case {
        name: "generated/request-of-exactly-the-cap".to_owned(),
        bytes,
        expected: one_bar.expected,
    }
}

/// A request one byte over the cap by UTF-8 length whose character count is far
/// under it (S9): a four-byte character is one character and four bytes, so the
/// cap counts bytes, not characters. Valid UTF-8 text, so the bridge takes it.
fn multibyte_over_cap_case() -> Case {
    let (prefix, suffix, wide) = (r#"{"version":"0.1","note":""#, r#""}"#, '\u{1F600}');
    assert_eq!(wide.len_utf8(), 4);
    let room = limits::REQUEST_BYTES + 1 - prefix.len() - suffix.len();
    let text = format!(
        "{prefix}{}{}{suffix}",
        wide.to_string().repeat(room / 4),
        " ".repeat(room % 4)
    );
    assert_eq!(text.len(), limits::REQUEST_BYTES + 1);
    assert!(text.chars().count() < limits::REQUEST_BYTES);
    Case {
        name: "generated/multibyte-request-over-the-cap".to_owned(),
        bytes: text.into_bytes(),
        expected: encode_error(&ContractError::request_bytes()),
    }
}

fn all_cases() -> Vec<Case> {
    let mut cases = grid_cases();
    cases.extend(viewer_cases());
    cases.extend(all_operation_cases());
    cases.extend(timing_cases());
    cases.extend(window_cases());
    cases.extend(raw_cases());
    cases.extend(contract_0_5_cases());
    cases.extend(contract_0_6_cases());
    cases.extend(contract_0_7_cases());
    cases.extend(contract_0_8_cases());
    cases.push(oversized_case());
    cases.push(tempo_121_case());
    cases.push(exact_cap_case());
    cases.push(multibyte_over_cap_case());
    cases.push(too_many_points_case());
    cases
}

fn find(cases: &[Case], name: &str) -> Case {
    cases
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no case named {name}"))
        .clone()
}

// ---- the probes -----------------------------------------------------------------

/// An input with no recorded text of its own: what the surfaces answer is
/// checked by the test that uses it (against the frozen baseline, or against the
/// inverse fixture's pair). Its answer comes from the same four surfaces, and it
/// goes in the same Node batch as the cases.
struct Probe {
    name: String,
    bytes: Vec<u8>,
}

/// The 16 grid and 2 viewer requests, by label (the baseline's label for them).
fn light_set() -> Vec<(String, String)> {
    let mut light: Vec<(String, String)> = grid_cases()
        .into_iter()
        .chain(viewer_cases())
        .map(|case| (case.name, String::from_utf8(case.bytes).expect("text")))
        .collect();
    light.sort();
    assert_eq!(light.len(), 18, "the 16 grid and 2 viewer requests");
    assert_eq!(
        light
            .iter()
            .filter(|(label, _)| label.starts_with("viewer/"))
            .count(),
        2
    );
    light
}

/// The start of every light-set request: the version, then the timeline.
const HEAD_0_1: &str = r#"{"version":"0.1","#;

/// The request with its leading version rewritten to 0.2 and, if asked, the
/// member `"operation":"grid"` inserted right after it (the replay rule).
fn replay_text(request: &str, with_operation: bool) -> String {
    replay_text_at(request, "0.2", with_operation)
}

/// The request with its leading version rewritten to `version` and, if asked,
/// the member `"operation":"grid"` inserted right after it.
fn replay_text_at(request: &str, version: &str, with_operation: bool) -> String {
    let tail = request
        .strip_prefix(HEAD_0_1)
        .unwrap_or_else(|| panic!("a request that does not start with {HEAD_0_1}"));
    if with_operation {
        format!(r#"{{"version":"{version}","operation":"grid",{tail}"#)
    } else {
        format!(r#"{{"version":"{version}",{tail}"#)
    }
}

/// The 0.1 request with `"operation":"grid"` inserted right after its version.
fn operation_in_0_1_text(request: &str) -> String {
    let tail = request
        .strip_prefix(HEAD_0_1)
        .unwrap_or_else(|| panic!("a request that does not start with {HEAD_0_1}"));
    format!(r#"{{"version":"0.1","operation":"grid",{tail}"#)
}

fn replay_name(variant: &str, label: &str) -> String {
    format!("replay-0-2/{variant}/{label}")
}

fn operation_in_0_1_name(label: &str) -> String {
    format!("operation-in-0-1/{label}")
}

/// The shared inverse fixtures (`fixtures/inverse`), by file name.
fn inverse_cases() -> Vec<InverseCase> {
    let cases: Vec<InverseCase> = json_files("inverse")
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable inverse case");
            let case = parse_inverse_case(&text).expect("an inverse case");
            assert_eq!(
                path.file_stem().and_then(|stem| stem.to_str()),
                Some(case.name.as_str()),
                "the file is named after its case"
            );
            case
        })
        .collect();
    assert_eq!(cases.len(), 3, "the three inverse files");
    cases
}

fn inverse_pair_name(case: &InverseCase, index: usize) -> String {
    format!("inverse/{}/pair-{index}", case.name)
}

fn inverse_batch_name(case: &InverseCase) -> String {
    format!("inverse/{}/batch", case.name)
}

/// Every input of the new checks that has no recorded text.
fn probes() -> Vec<Probe> {
    let mut probes = Vec::new();
    for (label, request) in light_set() {
        for (variant, with_operation) in [("omitted", false), ("grid", true)] {
            probes.push(Probe {
                name: replay_name(variant, &label),
                bytes: replay_text(&request, with_operation).into_bytes(),
            });
        }
        probes.push(Probe {
            name: operation_in_0_1_name(&label),
            bytes: operation_in_0_1_text(&request).into_bytes(),
        });
    }
    for case in inverse_cases() {
        for index in 0..case.pairs.len() {
            probes.push(Probe {
                name: inverse_pair_name(&case, index),
                bytes: case.resolve_request_text(&[index]).into_bytes(),
            });
        }
        let all: Vec<usize> = (0..case.pairs.len()).collect();
        probes.push(Probe {
            name: inverse_batch_name(&case),
            bytes: case.resolve_request_text(&all).into_bytes(),
        });
    }
    probes.extend(contract_0_3_probes());
    probes.extend(contract_0_4_probes());
    probes.extend(pulse_probes());
    probes.extend(change_train_probes());
    probes
}

fn probe_map() -> HashMap<String, Probe> {
    probes()
        .into_iter()
        .map(|probe| (probe.name.clone(), probe))
        .collect()
}

// ---- contract 0.3: the inputs of the new checks ----------------------------------

/// The start of a 0.2 request: the version first.
const HEAD_0_2: &str = r#"{"version":"0.2","#;

fn baseline_0_2_probe_name(label: &str) -> String {
    format!("baseline-0-2/{label}")
}

fn replay_0_3_light_name(variant: &str, label: &str) -> String {
    format!("replay-0-3/{variant}/{label}")
}

fn replay_0_3_record_name(label: &str) -> String {
    format!("replay-0-3-record/{label}")
}

fn unsupported_name(version: &str) -> String {
    format!("unsupported/{version}")
}

fn source_name(from_seconds: bool) -> &'static str {
    if from_seconds { "seconds" } else { "time" }
}

fn inverse_locate_pair_name(case: &InverseCase, index: usize, from_seconds: bool) -> String {
    format!(
        "inverse-locate/{}/pair-{index}/{}",
        case.name,
        source_name(from_seconds)
    )
}

fn inverse_locate_batch_name(case: &InverseCase, from_seconds: bool) -> String {
    format!(
        "inverse-locate/{}/batch/{}",
        case.name,
        source_name(from_seconds)
    )
}

fn inverse_resolve_0_3_pair_name(case: &InverseCase, index: usize) -> String {
    format!("inverse-resolve-0-3/{}/pair-{index}", case.name)
}

fn inverse_resolve_0_3_batch_name(case: &InverseCase) -> String {
    format!("inverse-resolve-0-3/{}/batch", case.name)
}

/// The 0.2 `resolve` request text of an inverse case with its version written as 0.3.
fn resolve_request_0_3(case: &InverseCase, pair_indexes: &[usize]) -> String {
    let text = case.resolve_request_text(pair_indexes);
    let rewritten = text.replacen(r#""version":"0.2""#, r#""version":"0.3""#, 1);
    assert_ne!(rewritten, text, "the version was not rewritten");
    rewritten
}

/// The 400 generated requests the 0.2 record holds (`generated-0-2.jsonl`):
/// 200 `resolve`, then 200 `reexpress`.
fn generated_0_2_requests() -> Vec<String> {
    let path = workspace_root().join("fixtures/compat/generated-0-2.jsonl");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    assert_eq!(lines.len(), 400, "the generated requests of the 0.2 record");
    lines
}

/// The request behind every label of the 0.2 record, 457 in all: the 14
/// operation fixtures, the 19 raw cases 0.2 added and `version-99-0`, the 20
/// inverse pairs and 3 batches as `resolve`, and the 400 generated requests.
fn baseline_0_2_inputs() -> Vec<(String, Vec<u8>)> {
    let generated = generated_0_2_requests();
    let cases = all_cases();
    let inverse = inverse_cases();
    let mut inputs = Vec::new();
    for label in baseline_0_2().keys() {
        let bytes = if let Some(name) = label.strip_prefix("op/") {
            find(&cases, name).bytes
        } else if label.starts_with("raw/") {
            find(&cases, label).bytes
        } else if let Some(rest) = label.strip_prefix("inverse/") {
            let (name, tail) = rest
                .rsplit_once('/')
                .unwrap_or_else(|| panic!("{label}: inverse/<case>/<pair-n or batch>"));
            let case = inverse
                .iter()
                .find(|case| case.name == name)
                .unwrap_or_else(|| panic!("{label}: no inverse case {name}"));
            let indexes: Vec<usize> = if tail == "batch" {
                (0..case.pairs.len()).collect()
            } else {
                let index = tail
                    .strip_prefix("pair-")
                    .and_then(|number| number.parse().ok())
                    .unwrap_or_else(|| panic!("{label}: pair-<n>"));
                vec![index]
            };
            case.resolve_request_text(&indexes).into_bytes()
        } else if let Some(number) = label.strip_prefix("gen/resolve/") {
            let number: usize = number.parse().expect("a number");
            generated[number - 1].clone().into_bytes()
        } else if let Some(number) = label.strip_prefix("gen/reexpress/") {
            let number: usize = number.parse().expect("a number");
            generated[200 + number - 1].clone().into_bytes()
        } else {
            panic!("{label}: a label of no known kind");
        };
        inputs.push((label.clone(), bytes));
    }
    assert_eq!(inputs.len(), 457, "the 0.2 record's inputs");
    inputs
}

/// The operation a request document names, found as its first `"operation":"x"`.
fn operation_named(text: &str) -> Option<&str> {
    let marker = r#""operation":""#;
    let start = text.find(marker)? + marker.len();
    let end = start + text[start..].find('"')?;
    Some(&text[start..end])
}

/// The 0.2 record's requests, split by what the 0.3 replay does with each: the
/// label and the request with its leading version rewritten to 0.3.
struct RecordSplit {
    /// Starts with the 0.2 version and names no operation 0.3 added: rewritten.
    replayed: Vec<(String, String)>,
    /// Starts with the 0.2 version and names `locate` or `offset`: excluded from
    /// the rewrite (0.3 recognizes those operations); the label and the request
    /// as written, at 0.2, and rewritten to 0.3.
    excluded: Vec<(String, String, String)>,
    /// Does not start with the 0.2 version: never rewritten.
    left_alone: Vec<String>,
}

fn split_0_2_record() -> RecordSplit {
    let mut split = RecordSplit {
        replayed: Vec::new(),
        excluded: Vec::new(),
        left_alone: Vec::new(),
    };
    for (label, bytes) in baseline_0_2_inputs() {
        let Some(text) = std::str::from_utf8(&bytes)
            .ok()
            .filter(|text| text.starts_with(HEAD_0_2))
        else {
            split.left_alone.push(label);
            continue;
        };
        let rewritten = format!(
            r#"{{"version":"0.3",{}"#,
            text.strip_prefix(HEAD_0_2).expect("the 0.2 head")
        );
        match operation_named(text) {
            Some("locate" | "offset") => {
                split.excluded.push((label, text.to_owned(), rewritten));
            }
            _ => split.replayed.push((label, rewritten)),
        }
    }
    split
}

/// The requests of the 0.2 record that are never rewritten: not 0.2 requests.
const LEFT_ALONE: [&str; 2] = ["raw/operation-in-0-1-request", "raw/version-99-0"];

/// The requests of the 0.2 record that name `locate` or `offset`, and the 0.3
/// answer each is given once its version is rewritten. 0.3 recognizes the
/// operation, and the request, which carries grid fields, is refused at its first
/// field the operation does not define. The difference in 0.3 is that the
/// operation is recognized, not that such a request succeeds.
const EXCLUDED: [(&str, &str); 1] = [(
    "raw/operation-not-in-0-2",
    r#"{"kind":"error","version":"0.3","code":"invalid-field","field":"startBar","rule":"unknown-field","message":"The request has a field the locate operation does not define: startBar."}"#,
)];

/// The replayed requests whose 0.2 error was found before a version was identified.
const BEFORE_IDENTIFICATION: [&str; 1] = ["raw/duplicate-key-before-version"];

/// The version an answer carries and the byte offset of its three characters:
/// the first `"version":"` of an answer is the envelope's.
fn answer_version(text: &str) -> (usize, &str) {
    let marker = r#""version":""#;
    let at = text
        .find(marker)
        .unwrap_or_else(|| panic!("an answer with no version: {text:.80}"))
        + marker.len();
    let end = at + text[at..].find('"').expect("a closing quote");
    (at, &text[at..end])
}

/// The answer to a request rewritten to 0.3, with its version written back to
/// the one the baseline's answer carries (the same length, in place). An answer
/// to an identified 0.3 request carries 0.3; an error found before a version
/// was identified carries 0.1 and is returned as it is.
fn written_back(text: &str, identified: bool, baseline_version: &str, name: &str) -> String {
    written_back_from(text, "0.3", identified, baseline_version, name)
}

/// The same for a request rewritten to `replayed` (0.3 or 0.4): an answer to an
/// identified request carries `replayed`.
fn written_back_from(
    text: &str,
    replayed: &str,
    identified: bool,
    baseline_version: &str,
    name: &str,
) -> String {
    let (at, carried) = answer_version(text);
    if identified {
        assert_eq!(
            carried, replayed,
            "{name}: an answer to an identified {replayed} request carries {replayed}"
        );
        assert_eq!(baseline_version.len(), 3, "{name}");
        format!("{}{baseline_version}{}", &text[..at], &text[at + 3..])
    } else {
        assert_eq!(carried, "0.1", "{name}: found before identification");
        assert_eq!(carried, baseline_version, "{name}");
        text.to_owned()
    }
}

/// The timeline of the gating requests: 120 quarter-note BPM, 4/4, 48 kHz.
const GATING_TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

const GATING_GRID_FIELDS: &str = r#""startBar":1,"barCount":1,"divisions":[5,6]"#;
const GATING_LOCATE_FIELDS: &str = r#""times":[{"frame":"0"}]"#;
const GATING_OFFSET_FIELDS: &str = r#""items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"by":{"amount":{"numerator":"1","denominator":"1"},"unit":"frames"}}]"#;

/// The exact 0.2 error for an operation 0.2 does not define.
const NOT_IN_0_2: &str = r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}"#;
/// The exact 0.3 error for an operation 0.3 does not define.
const NOT_IN_0_3: &str = r#"{"kind":"error","version":"0.3","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate or offset."}"#;

/// One gating request and the exact text every surface must answer.
struct GatingCase {
    probe: Probe,
    expected: String,
}

/// A 0.1 request naming `locate` or `offset`, a 0.2 request naming either, and a
/// 0.3 request naming `phase`: each with that operation's own fields (where it
/// has them), with the grid fields a request without them carries, and with no
/// field; with `operation` right after the version and as the last member.
fn gating_cases() -> Vec<GatingCase> {
    let mut cases = Vec::new();
    let mut add = |version: &str, operation: &str, own: Option<(&str, &str)>| {
        let field_sets: Vec<(&str, &str, Option<&str>)> = vec![
            (
                "own fields",
                own.map_or(GATING_GRID_FIELDS, |(_, text)| text),
                own.map(|(name, _)| name),
            ),
            ("grid fields", GATING_GRID_FIELDS, None),
            ("no fields", "", None),
        ];
        for (fields_label, fields, own_name) in field_sets {
            for last in [false, true] {
                let operation_member = format!(r#""operation":"{operation}""#);
                let mut members = vec![format!(r#""version":"{version}""#)];
                if !last {
                    members.push(operation_member.clone());
                }
                members.push(GATING_TIMELINE.to_owned());
                if !fields.is_empty() {
                    members.push(fields.to_owned());
                }
                if last {
                    members.push(operation_member);
                }
                let request = format!("{{{}}}", members.join(","));
                let expected = match version {
                    "0.1" => {
                        // The first member 0.1 does not define, in document order:
                        // the operation's own field when it comes before `operation`.
                        let field = match (last, own_name) {
                            (true, Some(name)) => name,
                            _ => "operation",
                        };
                        format!(
                            r#"{{"kind":"error","version":"0.1","code":"invalid-field","field":"{field}","rule":"unknown-field","message":"The request has a field this version does not define: {field}."}}"#
                        )
                    }
                    "0.2" => NOT_IN_0_2.to_owned(),
                    _ => NOT_IN_0_3.to_owned(),
                };
                cases.push(GatingCase {
                    probe: Probe {
                        name: format!(
                            "gating/{version}/{operation}/{fields_label}/{}",
                            if last { "last" } else { "first" }
                        ),
                        bytes: request.into_bytes(),
                    },
                    expected,
                });
            }
        }
    };
    for version in ["0.1", "0.2"] {
        add(version, "locate", Some(("times", GATING_LOCATE_FIELDS)));
        add(version, "offset", Some(("items", GATING_OFFSET_FIELDS)));
    }
    add("0.3", "phase", None);
    assert_eq!(cases.len(), 3 * 2 * 2 + 3 * 2 * 2 + 3 * 2, "gating cases");
    cases
}

/// The grid request of `version-99-0` with another version, and the exact error
/// every surface must give: the 0.1 envelope, the version as named, the eight
/// supported versions.
fn unsupported_cases() -> Vec<GatingCase> {
    let committed = parse_raw_input_case(
        &fs::read_to_string(workspace_root().join("fixtures/raw/version-99-0.json"))
            .expect("the fixture"),
    )
    .expect("a raw-input case");
    let base = String::from_utf8(committed.input.to_bytes()).expect("a text request");
    ["99.0", "0.10", "0.9", "1.0", "0.0"]
        .into_iter()
        .map(|version| {
            let request = base.replacen(r#""version":"99.0""#, &format!(r#""version":"{version}""#), 1);
            let expected = format!(
                concat!(
                    r#"{{"kind":"error","version":"0.1","requestedVersion":"{version}","#,
                    r#""code":"unsupported-version","message":"Contract version {version} is not supported. "#,
                    r#"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}}"#
                ),
                version = version
            );
            GatingCase {
                probe: Probe {
                    name: unsupported_name(version),
                    bytes: request.into_bytes(),
                },
                expected,
            }
        })
        .collect()
}

/// Every input of the 0.3 checks that has no recorded text of its own.
fn contract_0_3_probes() -> Vec<Probe> {
    let mut probes = Vec::new();

    // The 0.2 record, each case as the 0.2 build was asked it.
    for (label, bytes) in baseline_0_2_inputs() {
        probes.push(Probe {
            name: baseline_0_2_probe_name(&label),
            bytes,
        });
    }

    // The light set under 0.3, `operation` omitted and `grid`.
    for (label, request) in light_set() {
        for (variant, with_operation) in [("omitted", false), ("grid", true)] {
            probes.push(Probe {
                name: replay_0_3_light_name(variant, &label),
                bytes: replay_text_at(&request, "0.3", with_operation).into_bytes(),
            });
        }
    }

    // The 0.2 record under 0.3, and the excluded requests as rewritten.
    let split = split_0_2_record();
    for (label, rewritten) in &split.replayed {
        probes.push(Probe {
            name: replay_0_3_record_name(label),
            bytes: rewritten.clone().into_bytes(),
        });
    }
    for (label, _, rewritten) in &split.excluded {
        probes.push(Probe {
            name: replay_0_3_record_name(label),
            bytes: rewritten.clone().into_bytes(),
        });
    }

    // Unsupported versions and the gating of the new operations.
    probes.extend(unsupported_cases().into_iter().map(|case| case.probe));
    probes.extend(gating_cases().into_iter().map(|case| case.probe));

    // The inverse pairs in the locate direction (from each `time` and each
    // `elapsedSeconds`, single and as a batch), and the located coordinates
    // resolved back under 0.3.
    for case in inverse_cases() {
        let all: Vec<usize> = (0..case.pairs.len()).collect();
        for from_seconds in [false, true] {
            for index in 0..case.pairs.len() {
                probes.push(Probe {
                    name: inverse_locate_pair_name(&case, index, from_seconds),
                    bytes: case
                        .locate_request_text(&[index], from_seconds)
                        .into_bytes(),
                });
            }
            probes.push(Probe {
                name: inverse_locate_batch_name(&case, from_seconds),
                bytes: case.locate_request_text(&all, from_seconds).into_bytes(),
            });
        }
        for index in 0..case.pairs.len() {
            probes.push(Probe {
                name: inverse_resolve_0_3_pair_name(&case, index),
                bytes: resolve_request_0_3(&case, &[index]).into_bytes(),
            });
        }
        probes.push(Probe {
            name: inverse_resolve_0_3_batch_name(&case),
            bytes: resolve_request_0_3(&case, &all).into_bytes(),
        });
    }
    probes
}

// ---- the frozen 0.1 baseline ----------------------------------------------------

/// One line of `fixtures/compat/outcomes-0-1.tsv`: what the unchanged 0.1 build
/// (commit 1e5d6a6) answered. Captured once by the engine's `compat_0_2.rs`
/// and never rewritten; this test only reads it.
struct BaselineLine {
    /// `grid-result` or `error`.
    kind: String,
    /// The byte length of the exact response text.
    length: usize,
    /// The SHA-256 of the exact response text, in lowercase hexadecimal.
    digest: String,
    /// The full text of an error (a result is kept as its digest only).
    text: Option<String>,
}

static BASELINE: OnceLock<BTreeMap<String, BaselineLine>> = OnceLock::new();
static BASELINE_0_2: OnceLock<BTreeMap<String, BaselineLine>> = OnceLock::new();

/// Reads a frozen record (`fixtures/compat/outcomes-*.tsv`) by label, requiring
/// exactly `cases` lines, each an error (five columns) or a result of one of
/// the `result_kinds` (four columns). Header lines start with `#`.
fn parse_baseline_file(
    relative: &str,
    cases: usize,
    result_kinds: &[&str],
) -> BTreeMap<String, BaselineLine> {
    let path = workspace_root().join(relative);
    let content =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut lines = BTreeMap::new();
    for line in content.lines().filter(|line| !line.starts_with('#')) {
        let columns: Vec<&str> = line.split('\t').collect();
        let label = columns[0].to_owned();
        let kind = columns.get(1).copied().unwrap_or_default();
        let well_formed = (kind == "error" && columns.len() == 5)
            || (result_kinds.contains(&kind) && columns.len() == 4);
        assert!(well_formed, "{label}: a baseline line of kind {kind:?}");
        let parsed = BaselineLine {
            kind: kind.to_owned(),
            length: columns[2]
                .parse()
                .unwrap_or_else(|_| panic!("{label}: length {}", columns[2])),
            digest: columns[3].to_owned(),
            text: columns.get(4).map(|text| (*text).to_owned()),
        };
        assert!(
            lines.insert(label.clone(), parsed).is_none(),
            "{label}: twice in the baseline"
        );
    }
    assert_eq!(lines.len(), cases, "the baseline's cases");
    lines
}

/// The 0.1 baseline by label: `matrix/<n>`, `raw/<name>`, `grid/<name>`,
/// `viewer/<name>` and `generated/oversized-request`, 869 lines.
fn baseline() -> &'static BTreeMap<String, BaselineLine> {
    BASELINE.get_or_init(|| {
        parse_baseline_file("fixtures/compat/outcomes-0-1.tsv", 869, &["grid-result"])
    })
}

/// The 0.2 baseline by label (`fixtures/compat/outcomes-0-2.tsv`, captured once
/// from the unchanged 0.2 build at 048b583): `op/<folder>/<name>`,
/// `raw/<name>`, `inverse/<case>/pair-<n>` and `/batch`, and
/// `gen/resolve/<n>` and `gen/reexpress/<n>`, 457 lines.
fn baseline_0_2() -> &'static BTreeMap<String, BaselineLine> {
    BASELINE_0_2.get_or_init(|| {
        parse_baseline_file(
            "fixtures/compat/outcomes-0-2.tsv",
            457,
            &["grid-result", "resolve-result", "reexpress-result"],
        )
    })
}

/// Requires `text` to be the baseline line's answer: the exact text for an
/// error, the byte length and the SHA-256 for a result. A mismatch names the
/// label and the surface.
fn assert_matches_line(line: &BaselineLine, label: &str, text: &str, surface: &str) {
    match line.kind.as_str() {
        "error" => {
            let expected = line.text.as_deref().expect("an error line holds its text");
            if let Some(message) = support::describe_difference(label, surface, expected, text) {
                panic!("the baseline error differs: {message}");
            }
            assert_eq!(text.len(), line.length, "{label}: {surface}: length");
        }
        _ => {
            assert_eq!(
                text.len(),
                line.length,
                "{label}: {surface}: byte length of the result differs from the baseline"
            );
            assert_eq!(
                sha256_hex(text.as_bytes()),
                line.digest,
                "{label}: {surface}: SHA-256 of the result differs from the baseline"
            );
        }
    }
}

/// Requires `text` to be the 0.1 baseline's answer for `label`.
fn assert_matches_baseline_line(label: &str, text: &str, surface: &str) {
    let line = baseline()
        .get(label)
        .unwrap_or_else(|| panic!("the baseline has no line {label}"));
    assert_matches_line(line, label, text, surface);
}

/// Requires `text` to be the 0.2 baseline's answer for `label`.
fn assert_matches_baseline_0_2_line(label: &str, text: &str, surface: &str) {
    let line = baseline_0_2()
        .get(label)
        .unwrap_or_else(|| panic!("the 0.2 baseline has no line {label}"));
    assert_matches_line(line, label, text, surface);
}

// ---- the surfaces ---------------------------------------------------------

fn library(case: &Case) -> String {
    support::library_text(&case.bytes)
}

/// The real `timetravel` program, a fresh process within the shared bound.
/// Returns the one outcome line with its stream choice and exit code checked
/// (a result is exit 0 on standard output; every error here is a request
/// failure, exit 2, on standard error; BR5.2) and then normalised away.
fn command_line_of(name: &str, bytes: &[u8]) -> String {
    support::run_program(bytes)
        .and_then(|run| run.outcome_line())
        .unwrap_or_else(|message| panic!("{name}: {message}"))
        .text
}

fn command_line(case: &Case) -> String {
    command_line_of(&case.name, &case.bytes)
}

fn bridge_text_entry(case: &Case) -> Option<String> {
    case.text().map(handle_request)
}

// ---- the compiled bridge in Node --------------------------------------------

/// What the Node step reported.
struct NodeRun {
    /// The output text for each case and probe, by name.
    outputs: HashMap<String, String>,
    /// The size of the compiled module Node loaded.
    wasm_bytes: usize,
    /// How many inputs Node answered.
    answered: usize,
}

static NODE_RUN: OnceLock<Result<NodeRun, String>> = OnceLock::new();

/// Every input that can be text, by name: the cases and the probes.
fn text_inputs() -> Vec<(String, Vec<u8>)> {
    all_cases()
        .into_iter()
        .map(|case| (case.name, case.bytes))
        .chain(probes().into_iter().map(|probe| (probe.name, probe.bytes)))
        .filter(|(_, bytes)| std::str::from_utf8(bytes).is_ok())
        .collect()
}

/// Runs every text case and probe through the compiled bridge in one Node batch
/// (the shared runner builds the bridge once and bounds the run).
fn node_run() -> Result<NodeRun, String> {
    let named = text_inputs();
    let inputs: Vec<Vec<u8>> = named.iter().map(|(_, bytes)| bytes.clone()).collect();
    let batch = support::run_node("node-cases", &inputs, false)?;

    let mut outputs = HashMap::new();
    for (index, (name, _)) in named.iter().enumerate() {
        if outputs.insert(name.clone(), batch.answer(index)?).is_some() {
            return Err(format!("two inputs are named {name}"));
        }
    }
    Ok(NodeRun {
        answered: outputs.len(),
        outputs,
        wasm_bytes: batch.wasm_bytes,
    })
}

fn node() -> &'static NodeRun {
    match NODE_RUN.get_or_init(node_run) {
        Ok(run) => run,
        Err(message) => panic!("the compiled-bridge step could not run: {message}"),
    }
}

/// The text of a named input on each surface that can take it, with the
/// surface's name: the library, the real program, and for text the bridge's text
/// entry and the compiled bridge in Node.
fn surfaces_of(name: &str, bytes: &[u8]) -> Vec<(&'static str, String)> {
    let mut texts = vec![
        ("library", support::library_text(bytes)),
        ("timetravel program", command_line_of(name, bytes)),
    ];
    if let Ok(text) = std::str::from_utf8(bytes) {
        texts.push(("bridge text entry", handle_request(text)));
        let compiled = node()
            .outputs
            .get(name)
            .unwrap_or_else(|| panic!("{name}: Node was not given this input"));
        texts.push(("compiled bridge in Node", compiled.clone()));
    }
    texts
}

/// The one text every surface gave a probe: the four surfaces must be identical,
/// byte for byte, and a difference is reported with the shared difference
/// reporter.
fn agreed_text(probe: &Probe) -> String {
    let texts = surfaces_of(&probe.name, &probe.bytes);
    assert_eq!(texts.len(), 4, "{}: the four surfaces", probe.name);
    let (_, first) = &texts[0];
    for (surface, text) in &texts[1..] {
        if let Some(message) = support::describe_difference(&probe.name, surface, first, text) {
            panic!("{message}");
        }
    }
    first.clone()
}

// ---- the checks -------------------------------------------------------------

/// Every surface that can take the case gives exactly the expected text.
fn assert_agreement(case: &Case) {
    let name = &case.name;
    assert_eq!(library(case), case.expected, "{name}: library");
    assert_eq!(
        command_line(case),
        case.expected,
        "{name}: timetravel program"
    );
    if let Some(text) = bridge_text_entry(case) {
        assert_eq!(text, case.expected, "{name}: bridge text entry");
        assert_eq!(
            node().outputs.get(name),
            Some(&case.expected),
            "{name}: compiled bridge in Node"
        );
    }
}

#[test]
fn agreement_one_bar_request_is_identical_on_every_surface() {
    let case = find(&all_cases(), "grid/one-bar-divisions-5-6");
    assert_agreement(&case);
    // And the text really is the acceptance result: frame 0 start, 96,000 frames.
    let Ok(Outcome::GridResult(result)) = decode_outcome(&library(&case)) else {
        panic!("a result");
    };
    assert_eq!(result.range.frame_count, "96000");
    // Sending it again changes nothing (NFR10.1).
    assert_eq!(library(&case), library(&case));
    assert_eq!(command_line(&case), command_line(&case));
}

/// The four examples U1 recorded, by case name. They stay pinned by name here
/// and by digest in the engine's `compat.rs`.
const U1_GRID_CASES: [&str; 4] = [
    "grid/one-bar-divisions-5-6",
    "grid/one-bar-divisions-5-6-nearest",
    "grid/two-bar-divisions-2-6",
    "grid/two-bar-divisions-2-6-nearest",
];

/// The twelve recorded examples U4 adds beside them (BR1.2), by case name.
const RECORDED_GRID_CASES: [&str; 12] = [
    "grid/adjacent-128-bpm-bar-1",
    "grid/adjacent-128-bpm-bar-1-nearest",
    "grid/adjacent-128-bpm-bar-2",
    "grid/adjacent-128-bpm-bar-2-nearest",
    "grid/bar-5-alone",
    "grid/bars-5-to-8",
    "grid/fractional-tempo-133-3",
    "grid/meter-3-4-divisions-2-3",
    "grid/meter-7-8-2-2-3-divisions-2-3",
    "grid/one-bar-no-divisions",
    "grid/one-seventh-of-a-beat-and-nearest",
    "grid/six-eight-3-3-dotted-quarter",
];

#[test]
fn agreement_two_bar_and_nearest_fixtures_are_identical_on_every_surface() {
    // The four U1 files, by name; the recorded set has its own test below.
    let cases = grid_cases();
    for name in U1_GRID_CASES {
        assert_agreement(&find(&cases, name));
    }
}

#[test]
fn agreement_every_recorded_example_is_identical_on_every_surface_and_equals_its_record() {
    let others: Vec<Case> = grid_cases()
        .into_iter()
        .filter(|case| !U1_GRID_CASES.contains(&case.name.as_str()))
        .collect();
    let mut names: Vec<&str> = others.iter().map(|case| case.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names, RECORDED_GRID_CASES,
        "fixtures/grid/ beside the four U1 files"
    );
    // `assert_agreement` requires the library's answer to equal the record's
    // `expected` (a grid case's expected text is the record's), and the real
    // program, the bridge's text entry and the compiled bridge to equal it too.
    for case in &others {
        assert_agreement(case);
    }
}

/// The two-step proof of one raw-input case (rule BR4.2). Step one: the
/// library's answer to the input is exactly the case's committed `expected`
/// error, as a value and as text, so a case cannot drift into another error
/// unnoticed. The library is the dispatcher the program and the bridge run
/// (`answer_any_encoded`); for a raw input of 0.1 (one the frozen baseline
/// holds) the grid-only entry `answer_encoded` must give that error too. Step
/// two: every other surface that can take the input gives that same text: the
/// real program (a request failure is exit 2 with the one line on standard
/// error and nothing on standard output) and, for text, the bridge's text entry
/// and the compiled bridge in Node.
fn prove_raw_case(case: &Case, committed: &ContractError) {
    let name = &case.name;
    let committed_text = encode_error(committed);
    assert_eq!(case.expected, committed_text, "{name}: the case's text");

    // Step one.
    let answer = answer_any_encoded(&case.bytes);
    match &answer {
        Err(error) => assert_eq!(
            error, committed,
            "{name}: the library's error is not the committed expected error"
        ),
        Ok(_) => panic!("{name}: the library answered a result; the case expects an error"),
    }
    assert_eq!(
        timetravel_contract::encode_answer_outcome(&answer),
        committed_text,
        "{name}: the library's text is not the committed expected error"
    );
    if baseline().contains_key(name.as_str()) {
        let grid_only = answer_encoded(&case.bytes);
        assert_eq!(
            grid_only.as_ref().err(),
            Some(committed),
            "{name}: the grid-only entry's error is not the committed expected error"
        );
        assert_eq!(
            encode_outcome(&grid_only),
            committed_text,
            "{name}: the grid-only entry's text"
        );
    }

    // Step two: the real program.
    let run =
        support::run_program(&case.bytes).unwrap_or_else(|message| panic!("{name}: {message}"));
    assert_eq!(run.code, Some(2), "{name}: exit code ({})", run.describe());
    assert!(
        run.stdout.is_empty(),
        "{name}: standard output must be empty ({})",
        run.describe()
    );
    let outcome = run
        .outcome_line()
        .unwrap_or_else(|message| panic!("{name}: {message}"));
    assert!(
        !outcome.on_stdout,
        "{name}: an error goes to standard error"
    );
    assert_eq!(outcome.text, committed_text, "{name}: timetravel program");

    // Step two: the bridge, which takes text only.
    if let Some(text) = bridge_text_entry(case) {
        assert_eq!(text, committed_text, "{name}: bridge text entry");
        assert_eq!(
            node().outputs.get(name),
            Some(&committed_text),
            "{name}: compiled bridge in Node"
        );
    }
}

#[test]
fn agreement_every_raw_input_case_is_identical_on_every_surface_that_takes_it() {
    let paths = json_files("raw");
    // The 29 raw inputs of 0.1 (the frozen baseline holds exactly these), the
    // 19 cases contract 0.2 adds, the 20 that 0.3 adds and the 38 that 0.4 adds;
    // the baseline is read below.
    let baseline_raw = baseline()
        .keys()
        .filter(|label| label.starts_with("raw/"))
        .count();
    assert_eq!(baseline_raw, 29, "the raw inputs of 0.1");
    assert_eq!(
        paths.len(),
        baseline_raw + 19 + RAW_ADDED_FOR_0_3.len() + RAW_ADDED_FOR_0_4.len(),
        "{} raw cases",
        paths.len()
    );
    let mut bytes_only = 0;
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable case");
        let raw = parse_raw_input_case(&text).expect("a raw-input case");
        let case = Case {
            name: format!("raw/{}", raw.name),
            bytes: raw.input.to_bytes(),
            expected: encode_error(&raw.expected),
        };
        assert_eq!(
            path.file_stem().and_then(|stem| stem.to_str()),
            Some(raw.name.as_str()),
            "the file is named after its case"
        );
        if case.text().is_none() {
            bytes_only += 1;
        }
        prove_raw_case(&case, &raw.expected);
    }
    // Exactly one case (invalid UTF-8) cannot reach the text-only bridge.
    assert_eq!(bytes_only, 1);
}

#[test]
fn agreement_the_generated_oversized_input_is_refused_identically() {
    let case = oversized_case();
    assert_eq!(case.bytes.len(), limits::REQUEST_BYTES + 1);
    assert_agreement(&case);
}

/// The grid result inside an outcome text, or a failure naming the surface.
fn result_of(text: &str, surface: &str) -> GridResult {
    match decode_outcome(text) {
        Ok(Outcome::GridResult(result)) => result,
        other => panic!("{surface}: expected a result, got {other:?}"),
    }
}

/// The error inside an outcome text, or a failure naming the surface.
fn error_of(text: &str, surface: &str) -> ContractError {
    match decode_outcome(text) {
        Ok(Outcome::Error(error)) => error,
        other => panic!("{surface}: expected an error, got {other:?}"),
    }
}

/// The text of the case on each surface that can take it, with its name.
fn surface_texts(case: &Case) -> Vec<(&'static str, String)> {
    surfaces_of(&case.name, &case.bytes)
}

#[test]
fn agreement_tempo_121_is_a_result_on_every_surface() {
    let case = tempo_121_case();
    assert_agreement(&case);

    // A result on all four surfaces, not merely the same text everywhere.
    let texts = surface_texts(&case);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        let result = result_of(text, surface);
        // One bar is 4 beats of 60/121 s at 48 kHz: 11,520,000 / 121 =
        // 95,206 + 74/121 frames, worked by hand and independent of the engine.
        let bar = &result.bars[0];
        assert_eq!(bar.end.frame, "95206", "{surface}");
        assert_eq!(bar.end.remainder.numerator, "74", "{surface}");
        assert_eq!(bar.end.remainder.denominator, "121", "{surface}");
        assert_eq!(result.range.end_frame_exclusive, "95207", "{surface}");
        assert_eq!(result.range.frame_count, "95207", "{surface}");
    }
}

#[test]
fn agreement_a_request_of_exactly_the_cap_is_decoded_on_every_surface() {
    let case = exact_cap_case();
    assert_eq!(case.bytes.len(), limits::REQUEST_BYTES);
    assert_agreement(&case);

    // Decoded normally: the one-bar result, on all four surfaces.
    let texts = surface_texts(&case);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        assert_eq!(
            result_of(text, surface).range.frame_count,
            "96000",
            "{surface}"
        );
    }
}

#[test]
fn agreement_the_cap_counts_bytes_not_characters_on_every_surface() {
    let case = multibyte_over_cap_case();
    let text = case.text().expect("valid UTF-8 text");
    assert_eq!(text.len(), limits::REQUEST_BYTES + 1);
    assert!(text.chars().count() < limits::REQUEST_BYTES);
    assert_agreement(&case);

    let texts = surface_texts(&case);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        let error = error_of(text, surface);
        assert_eq!(error.code, ErrorCode::LimitExceeded, "{surface}");
        let limit = error.limit.as_ref().expect("a named limit");
        assert_eq!(limit.name, "request-bytes", "{surface}");
        assert_eq!(limit.value, limits::REQUEST_BYTES.to_string(), "{surface}");
    }
}

#[test]
fn agreement_the_only_cases_the_bridge_cannot_take_are_those_that_are_not_text() {
    let cases = all_cases();
    let inapplicable: Vec<&Case> = cases.iter().filter(|case| case.text().is_none()).collect();
    let names: Vec<&str> = inapplicable.iter().map(|case| case.name.as_str()).collect();

    // Named: the invalid UTF-8 case (BR3.1: a text string cannot hold it).
    assert_eq!(names, ["raw/invalid-utf-8"]);
    for case in inapplicable {
        assert!(bridge_text_entry(case).is_none(), "{}", case.name);
        assert!(!node().outputs.contains_key(&case.name), "{}", case.name);
        // It is still verified, through the library's byte decoder and the real
        // tool, and it is the contract's `not-utf-8` refusal.
        assert_agreement(case);
        let error = error_of(&command_line(case), &case.name);
        assert_eq!(error.code, ErrorCode::MalformedRequest, "{}", case.name);
        assert_eq!(error.rule.as_deref(), Some("not-utf-8"), "{}", case.name);
    }

    // Every other case reached the bridge, in Rust and compiled, and nothing
    // else was skipped.
    for case in cases.iter().filter(|case| case.text().is_some()) {
        assert!(bridge_text_entry(case).is_some(), "{}", case.name);
        assert!(node().outputs.contains_key(&case.name), "{}", case.name);
    }
}

#[test]
fn agreement_limit_regressions_floor_and_tempo_text_give_the_same_codes_everywhere() {
    let cases = all_cases();
    for (name, code) in [
        (
            "raw/limit-regression-tempo-0000000120",
            ErrorCode::LimitExceeded,
        ),
        (
            "raw/limit-regression-65-divisions",
            ErrorCode::LimitExceeded,
        ),
        ("raw/frame-rounding-floor", ErrorCode::InvalidField),
        ("raw/invalid-tempo-text-abc", ErrorCode::InvalidField),
        ("raw/large-integer-sample-rate", ErrorCode::LimitExceeded),
    ] {
        let case = find(&cases, name);
        assert_agreement(&case);
        let Ok(Outcome::Error(error)) = decode_outcome(&command_line(&case)) else {
            panic!("{name}: an error");
        };
        assert_eq!(error.code, code, "{name}");
    }
}

#[test]
fn agreement_the_compiled_bridge_really_ran_in_node() {
    let run = node();
    // Node answered every text case and every probe, from a real WebAssembly
    // module.
    assert_eq!(run.answered, text_inputs().len());
    // The generated cases added in U3 and the 10,001-point request of 0.2 are
    // among them, and so is every probe.
    for case in [
        tempo_121_case(),
        exact_cap_case(),
        multibyte_over_cap_case(),
        too_many_points_case(),
    ] {
        assert!(run.outputs.contains_key(&case.name), "{}", case.name);
    }
    for probe in probes() {
        assert!(run.outputs.contains_key(&probe.name), "{}", probe.name);
    }
    assert!(
        run.wasm_bytes > 10_000,
        "the module is {} bytes",
        run.wasm_bytes
    );
    let module = workspace_root().join("target/agreement/node-package/timetravel_bridge_bg.wasm");
    let bytes = fs::read(&module).expect("the compiled module");
    assert_eq!(&bytes[..4], b"\0asm", "a WebAssembly binary");
    assert_eq!(bytes.len(), run.wasm_bytes, "Node loaded this module");
}

// ---- contract 0.2: the answers of every operation -----------------------------

/// The answer inside an outcome text of any operation, or a failure naming the
/// surface.
fn answer_of(text: &str, surface: &str) -> Answer {
    match decode_answer(text) {
        Ok(AnswerOutcome::Answer(answer)) => answer,
        other => panic!("{surface}: expected a result, got {other:?}"),
    }
}

/// The error inside an outcome text of any operation, or a failure naming the
/// surface.
fn answer_error_of(text: &str, surface: &str) -> ContractError {
    match decode_answer(text) {
        Ok(AnswerOutcome::Error(error)) => error,
        other => panic!("{surface}: expected an error, got {other:?}"),
    }
}

#[test]
fn agreement_every_operation_example_is_identical_on_every_surface_and_equals_its_record() {
    // The 14 operation examples: the two grid examples of the envelope, the
    // eight `resolve` and the four `reexpress` examples. Each is a result whose
    // `kind` names its operation and whose version is 0.2, and each surface
    // gives exactly the recorded text.
    let mut compared = 0;
    for (folder, count, kind) in [
        ("envelope", 2, "grid-result"),
        ("resolve", 8, "resolve-result"),
        ("reexpress", 4, "reexpress-result"),
    ] {
        let cases = operation_cases(folder);
        assert_eq!(cases.len(), count, "fixtures/{folder}/");
        let prefix = format!(r#"{{"kind":"{kind}","version":"0.2""#);
        for case in &cases {
            let texts = surface_texts(case);
            assert_eq!(texts.len(), 4, "{}: the four surfaces", case.name);
            for (surface, text) in &texts {
                assert_eq!(
                    text, &case.expected,
                    "{}: {surface} differs from the recorded result",
                    case.name
                );
                assert!(text.starts_with(&prefix), "{}: {surface}", case.name);
                match (kind, answer_of(text, surface)) {
                    ("grid-result", Answer::Grid(_))
                    | ("resolve-result", Answer::Resolve(_))
                    | ("reexpress-result", Answer::Reexpress(_)) => {}
                    (_, other) => panic!("{}: {surface}: {other:?}", case.name),
                }
            }
            compared += 1;
        }
    }
    assert_eq!(compared, 14);
}

#[test]
fn agreement_the_nineteen_raw_cases_added_by_0_2_are_identical_and_equal_their_committed_errors() {
    let cases = all_cases();
    let added: Vec<&Case> = cases
        .iter()
        .filter(|case| {
            case.name.starts_with("raw/")
                && !baseline().contains_key(&case.name)
                && !RAW_ADDED_FOR_0_3
                    .iter()
                    .any(|added| case.name == format!("raw/{added}"))
                && !RAW_ADDED_FOR_0_4
                    .iter()
                    .any(|added| case.name == format!("raw/{added}"))
        })
        .collect();
    assert_eq!(added.len(), 19, "the raw cases the baseline does not hold");
    for case in &added {
        assert_agreement(case);
        let error = error_of(&command_line(case), &case.name);
        // The error's version (D2): 0.2 once a 0.2 request was identified, 0.1
        // before that, and for a 0.1 request.
        let expected_version = match case.name.as_str() {
            "raw/duplicate-key-before-version" | "raw/operation-in-0-1-request" => "0.1",
            _ => "0.2",
        };
        assert_eq!(error.version, expected_version, "{}", case.name);
    }
}

#[test]
fn agreement_the_generated_10001_point_request_is_refused_identically() {
    let case = too_many_points_case();
    assert_agreement(&case);
    let texts = surface_texts(&case);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        let error = answer_error_of(text, surface);
        assert_eq!(error.code, ErrorCode::LimitExceeded, "{surface}");
        assert_eq!(error.version, "0.2", "{surface}");
        assert_eq!(error.field.as_deref(), Some("points"), "{surface}");
        let limit = error.limit.as_ref().expect("a named limit");
        assert_eq!(limit.name, "points-per-request", "{surface}");
        assert_eq!(limit.value, "10000", "{surface}");
        assert_eq!(
            error.message, "The request lists more than 10000 points.",
            "{surface}"
        );
    }
}

// ---- contract 0.2: the legacy requests against the frozen baseline ---------------

#[test]
fn agreement_legacy_requests_through_the_dispatcher_equal_the_frozen_baseline_on_every_surface() {
    // The 29 raw inputs, the 16 grid and 2 viewer requests and the oversized
    // request: each surface's text is the baseline line (the exact text of an
    // error; the byte length and SHA-256 of a result). `raw/version-99-0` is
    // the one line that changes on purpose and is checked apart, below.
    let cases = all_cases();
    let mut compared = 0;
    for label in baseline()
        .keys()
        .filter(|label| !label.starts_with("matrix/"))
    {
        if label == "raw/version-99-0" {
            continue;
        }
        let case = find(&cases, label);
        let texts = surface_texts(&case);
        // Invalid UTF-8 cannot be written as text, so the bridge and the
        // compiled bridge (text only) never receive it: the Rust byte entry and
        // the command line tool still do.
        let surfaces = if case.text().is_some() { 4 } else { 2 };
        assert_eq!(texts.len(), surfaces, "{label}: the surfaces that take it");
        for (surface, text) in &texts {
            assert_matches_baseline_line(label, text, surface);
        }
        compared += 1;
    }
    assert_eq!(compared, 28 + 16 + 2 + 1, "baseline lines compared");
}

#[test]
fn agreement_the_exact_cap_and_the_multibyte_over_cap_requests_equal_their_baseline_lines() {
    // The exact-cap request is the one-bar request padded with spaces: its
    // result is the baseline's `grid/one-bar-divisions-5-6` line.
    let exact = exact_cap_case();
    assert_eq!(exact.bytes.len(), limits::REQUEST_BYTES);
    let texts = surface_texts(&exact);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        assert_matches_baseline_line("grid/one-bar-divisions-5-6", text, surface);
    }
    // The multibyte request is over the cap by bytes: the baseline's
    // `generated/oversized-request` error text.
    let multibyte = multibyte_over_cap_case();
    let texts = surface_texts(&multibyte);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        assert_matches_baseline_line("generated/oversized-request", text, surface);
    }
}

#[test]
fn agreement_version_99_0_is_the_one_baseline_line_that_changes_on_every_surface() {
    // Exactly one baseline line is an `unsupported-version` error.
    let unsupported: Vec<&str> = baseline()
        .iter()
        .filter(|(_, line)| {
            line.kind == "error"
                && line
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains(r#""code":"unsupported-version""#))
        })
        .map(|(label, _)| label.as_str())
        .collect();
    assert_eq!(unsupported, ["raw/version-99-0"]);

    // The new answer is the baseline error with only the two edits the new
    // supported list makes.
    let old = baseline()["raw/version-99-0"]
        .text
        .clone()
        .expect("an error line holds its text");
    let (message_old, message_new) = (
        "Supported versions: 0.1.",
        "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
    );
    let (list_old, list_new) = (
        r#""supportedVersions":["0.1"]"#,
        r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
    );
    assert_eq!(old.matches(message_old).count(), 1);
    assert_eq!(old.matches(list_old).count(), 1);
    let edited = old
        .replace(message_old, message_new)
        .replace(list_old, list_new);
    assert_ne!(edited, old);

    // It is the committed expected error of the fixture, on every surface.
    let path = workspace_root().join("fixtures/raw/version-99-0.json");
    let committed = parse_raw_input_case(&fs::read_to_string(&path).expect("the fixture"))
        .expect("a raw-input case");
    let committed_text = encode_error(&committed.expected);
    assert_eq!(
        edited, committed_text,
        "the baseline with only the two edits"
    );

    let case = find(&all_cases(), "raw/version-99-0");
    let texts = surface_texts(&case);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        assert_eq!(text, &committed_text, "{surface}");
        let error = error_of(text, surface);
        assert_eq!(error.code, ErrorCode::UnsupportedVersion, "{surface}");
        // An unsupported version is found before a version is identified: 0.1.
        assert_eq!(error.version, "0.1", "{surface}");
        assert_eq!(
            error.supported_versions.as_deref(),
            Some(&EIGHT_VERSIONS.map(str::to_owned)[..]),
            "{surface}"
        );
    }
}

/// The versions this build supports, as `supportedVersions` lists them.
const EIGHT_VERSIONS: [&str; 8] = ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"];

// ---- contract 0.2: the resolve side of the shared inverse fixtures --------------

#[test]
fn agreement_inverse_pairs_resolve_exactly_on_every_surface() {
    // Each of the 20 pairs is its own single-point `resolve` request, and each
    // of the 3 files is one batch of all its points. On the library, the
    // program, the bridge's text entry and the compiled bridge, the result's
    // `time` and `elapsedSeconds` are the pair's, and the four outputs are
    // identical.
    let probes = probe_map();
    let mut distinct = BTreeSet::new();
    let mut singles = 0;
    let mut batched = 0;
    for case in inverse_cases() {
        for (index, pair) in case.pairs.iter().enumerate() {
            let name = inverse_pair_name(&case, index);
            let text = agreed_text(&probes[&name]);
            let Answer::Resolve(result) = answer_of(&text, &name) else {
                panic!("{name}: a resolve result");
            };
            assert_eq!(result.version, "0.2", "{name}");
            assert_eq!(result.points.len(), 1, "{name}");
            assert!(result.unavailable_spans.is_empty(), "{name}");
            let point = &result.points[0];
            assert_eq!(point.coordinate, pair.coordinate, "{name}: coordinate");
            assert_eq!(point.time, pair.time, "{name}: time");
            assert_eq!(
                point.elapsed_seconds, pair.elapsed_seconds,
                "{name}: elapsedSeconds"
            );
            distinct.insert(format!("{}|{:?}", case.name, pair.coordinate));
            singles += 1;
        }

        let name = inverse_batch_name(&case);
        let text = agreed_text(&probes[&name]);
        let Answer::Resolve(result) = answer_of(&text, &name) else {
            panic!("{name}: a resolve result");
        };
        assert_eq!(result.points.len(), case.pairs.len(), "{name}");
        for (index, (point, pair)) in result.points.iter().zip(&case.pairs).enumerate() {
            assert_eq!(point.coordinate, pair.coordinate, "{name}[{index}]");
            assert_eq!(point.time, pair.time, "{name}[{index}]: time");
            assert_eq!(
                point.elapsed_seconds, pair.elapsed_seconds,
                "{name}[{index}]: elapsedSeconds"
            );
            batched += 1;
        }
    }
    assert_eq!(singles, 20, "pairs sent one by one");
    assert_eq!(batched, 20, "pairs sent in the three batches");
    assert_eq!(distinct.len(), 20, "distinct pairs");
}

// ---- contract 0.2: the replay of the light set ---------------------------------------

#[test]
fn agreement_the_light_set_replayed_under_0_2_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // The 16 grid and 2 viewer requests with the leading version rewritten to
    // 0.2, once with `operation` omitted and once with `"operation":"grid"`
    // inserted right after the version. Each is a result, so each carries 0.2;
    // with that leading version rewritten back to 0.1 it is the baseline line
    // (byte length and SHA-256), and the four surfaces are identical.
    let probes = probe_map();
    let result_head = r#"{"kind":"grid-result","version":"0.2","#;
    let mut checked = 0;
    for (label, _) in light_set() {
        for variant in ["omitted", "grid"] {
            let name = replay_name(variant, &label);
            let text = agreed_text(&probes[&name]);
            let rest = text.strip_prefix(result_head).unwrap_or_else(|| {
                let start: String = text.chars().take(80).collect();
                panic!("{name}: not a 0.2 grid result: {start}")
            });
            let restored = format!(r#"{{"kind":"grid-result","version":"0.1",{rest}"#);
            assert_matches_baseline_line(&label, &restored, &name);
            checked += 1;
        }
    }
    assert_eq!(checked, 36, "18 requests, replayed twice");
}

// ---- contract 0.2: `operation` in a 0.1 request ---------------------------------------

#[test]
fn agreement_a_0_1_request_naming_an_operation_is_an_unknown_field_on_every_surface() {
    // The raw case, and each of the 16 grid and 2 viewer requests with
    // `"operation":"grid"` inserted after the version: `unknown-field` on the
    // field `operation`, in the 0.1 error envelope (D1, D2).
    let committed = find(&all_cases(), "raw/operation-in-0-1-request");
    for (surface, text) in surface_texts(&committed) {
        assert_eq!(text, committed.expected, "raw case: {surface}");
    }

    let probes = probe_map();
    for (label, _) in light_set() {
        let name = operation_in_0_1_name(&label);
        let text = agreed_text(&probes[&name]);
        // The same one error for every request: the field name is all it names.
        assert_eq!(text, committed.expected, "{name}");
        let error = error_of(&text, &name);
        assert_eq!(error.code, ErrorCode::InvalidField, "{name}");
        assert_eq!(error.field.as_deref(), Some("operation"), "{name}");
        assert_eq!(error.rule.as_deref(), Some("unknown-field"), "{name}");
        assert_eq!(error.version, "0.1", "{name}");
    }
}

// ---- contract 0.2: the program and the compiled bridge run the dispatcher ------------

#[test]
fn agreement_the_program_and_the_compiled_bridge_run_the_dispatcher_not_the_grid_only_entry() {
    // A `resolve` request is refused by the grid-only entry (`answer_encoded`:
    // `allowed-value` on `operation`). The real program, in its own process, and
    // the compiled module, both answer it with a `resolve-result`: so both run
    // the dispatcher (`answer_any_encoded`), not the old entry.
    let case = find(&all_cases(), "resolve/resolve-unavailable-division");
    let refusal = answer_encoded(&case.bytes).expect_err("the grid-only entry refuses resolve");
    assert_eq!(refusal.field.as_deref(), Some("operation"));
    assert_eq!(refusal.rule.as_deref(), Some("allowed-value"));

    let program = command_line(&case);
    let compiled = node().outputs[&case.name].clone();
    for (surface, text) in [
        ("timetravel program", &program),
        ("compiled bridge in Node", &compiled),
    ] {
        assert!(
            text.starts_with(r#"{"kind":"resolve-result","version":"0.2""#),
            "{surface}: {}",
            &text[..text.len().min(80)]
        );
        assert_eq!(text, &case.expected, "{surface}");
    }
}

// ---- contract 0.3: the locate and offset examples --------------------------------------

#[test]
fn agreement_every_locate_and_offset_example_is_identical_on_every_surface_and_equals_its_record() {
    // The 12 `locate` and 9 `offset` examples. Each is a result whose `kind` names
    // its operation and whose version is 0.3, and each surface gives exactly the
    // recorded text.
    let mut compared = 0;
    for (folder, count, kind) in TIMING_FOLDERS {
        let cases = operation_cases(folder);
        assert_eq!(cases.len(), count, "fixtures/{folder}/");
        let prefix = format!(r#"{{"kind":"{kind}","version":"0.3""#);
        for case in &cases {
            let texts = surface_texts(case);
            assert_eq!(texts.len(), 4, "{}: the four surfaces", case.name);
            for (surface, text) in &texts {
                assert_eq!(
                    text, &case.expected,
                    "{}: {surface} differs from the recorded result",
                    case.name
                );
                assert!(text.starts_with(&prefix), "{}: {surface}", case.name);
                match (kind, answer_of(text, surface)) {
                    ("locate-result", Answer::Locate(_)) | ("offset-result", Answer::Offset(_)) => {
                    }
                    (_, other) => panic!("{}: {surface}: {other:?}", case.name),
                }
            }
            compared += 1;
        }
    }
    assert_eq!(compared, 21);
}

#[test]
fn agreement_the_twenty_raw_cases_added_by_0_3_are_identical_and_equal_their_committed_errors() {
    // The raw-input test above runs every raw file on every surface; this one
    // names the 20 cases of 0.3 and the version each error carries: 0.3 once a 0.3
    // request was identified, 0.1 before that (an unsupported version, a 0.1
    // request), 0.2 for a 0.2 request.
    let cases = all_cases();
    let mut compared = 0;
    for added in RAW_ADDED_FOR_0_3 {
        let case = find(&cases, &format!("raw/{added}"));
        assert_agreement(&case);
        let error = error_of(&command_line(&case), &case.name);
        let expected_version = match added {
            "operation-locate-in-0-1-request" | "unsupported-version-0-9" => "0.1",
            "operation-offset-in-0-2-request" => "0.2",
            _ => "0.3",
        };
        assert_eq!(error.version, expected_version, "{added}");
        compared += 1;
    }
    assert_eq!(compared, 20);
}

#[test]
fn agreement_the_bound_and_origin_cases_refuse_at_their_items_on_every_surface() {
    // The recorded refusals, by their error: a located time and an offset target
    // whose reduced output does not fit, and an offset before the origin. The
    // source-beyond-bound example succeeds (its own test).
    for (name, code, field, rule) in [
        (
            "locate-output-beyond-bound",
            ErrorCode::UnrepresentableValue,
            "times[0]",
            "exact-value-bound",
        ),
        (
            "offset-target-beyond-bound",
            ErrorCode::UnrepresentableValue,
            "items[0]",
            "exact-value-bound",
        ),
        (
            "offset-before-origin",
            ErrorCode::InvalidField,
            "items[0].by",
            "before-origin",
        ),
    ] {
        let case = find(&all_cases(), &format!("raw/{name}"));
        let texts = surface_texts(&case);
        assert_eq!(texts.len(), 4, "{name}");
        for (surface, text) in &texts {
            assert_eq!(text, &case.expected, "{name}: {surface}");
            let error = answer_error_of(text, surface);
            assert_eq!(error.code, code, "{name}: {surface}");
            assert_eq!(error.version, "0.3", "{name}: {surface}");
            assert_eq!(error.field.as_deref(), Some(field), "{name}: {surface}");
            assert_eq!(error.rule.as_deref(), Some(rule), "{name}: {surface}");
        }
    }
}

#[test]
fn agreement_both_wide_intermediate_offset_items_reach_the_same_target_on_every_surface() {
    // Two items from the same source, one in spans and one in frames (the two
    // amounts are the same distance): the same target, bar 1,000,000, span 1,
    // fraction 0/1, at frame 239,999,760,000,000,000,000.
    let case = find(
        &all_cases(),
        "offset/offset-source-beyond-bound-target-fits",
    );
    let request = case.text().expect("a text request");
    assert!(request.contains(r#""unit":"spans""#) && request.contains(r#""unit":"frames""#));
    let texts = surface_texts(&case);
    assert_eq!(texts.len(), 4);
    for (surface, text) in &texts {
        assert_eq!(text, &case.expected, "{surface}");
        let Answer::Offset(result) = answer_of(text, surface) else {
            panic!("{surface}: an offset result");
        };
        assert_eq!(result.points.len(), 2, "{surface}");
        assert_eq!(
            result.points[0], result.points[1],
            "{surface}: the two items reach the same target"
        );
        let target = &result.points[0];
        assert_eq!(target.coordinate.bar, 1_000_000, "{surface}");
        assert_eq!(target.coordinate.span, 1, "{surface}");
        assert_eq!(target.coordinate.fraction.numerator, "0", "{surface}");
        assert_eq!(target.coordinate.fraction.denominator, "1", "{surface}");
        assert_eq!(target.time.frame, "239999760000000000000", "{surface}");
        assert_eq!(target.time.remainder.numerator, "0", "{surface}");
    }
}

#[test]
fn agreement_the_program_and_the_compiled_bridge_run_the_0_3_dispatcher() {
    // A 0.3 `locate` and a 0.3 `offset` request are refused by the grid-only entry
    // (`answer_encoded`: `allowed-value` on `operation`). The real program, a fresh
    // process of the same binary every time, and the one compiled module, which
    // also answers the 0.1 grid and the 0.2 `resolve` examples in the same Node
    // batch, answer them with their result kinds: both run the 0.3 dispatcher.
    let cases = all_cases();
    for (name, kind) in [
        ("locate/quantize-5-6-ties-and-residuals", "locate-result"),
        ("offset/offset-dotted-eighth-over-a-beat", "offset-result"),
    ] {
        let case = find(&cases, name);
        let refusal = answer_encoded(&case.bytes).expect_err("the grid-only entry refuses it");
        assert_eq!(refusal.field.as_deref(), Some("operation"), "{name}");
        assert_eq!(refusal.rule.as_deref(), Some("allowed-value"), "{name}");

        let program = command_line(&case);
        let compiled = node().outputs[&case.name].clone();
        for (surface, text) in [
            ("timetravel program", &program),
            ("compiled bridge in Node", &compiled),
        ] {
            assert!(
                text.starts_with(&format!(r#"{{"kind":"{kind}","version":"0.3""#)),
                "{name}: {surface}: {}",
                &text[..text.len().min(80)]
            );
            assert_eq!(text, &case.expected, "{name}: {surface}");
        }
    }
    // The same compiled module answered the older operations in the same run.
    for old in [
        "grid/one-bar-divisions-5-6",
        "resolve/resolve-unavailable-division",
    ] {
        assert!(node().outputs.contains_key(old), "{old}");
    }
}

// ---- contract 0.3: the legacy requests against both frozen baselines ---------------------

#[test]
fn agreement_the_0_2_record_through_the_dispatcher_equals_the_frozen_baseline_on_every_surface() {
    // The 14 operation fixtures, the 19 raw cases 0.2 added, the 20 inverse pairs
    // and 3 batches as `resolve`, and the 400 generated requests: each surface's
    // text is the baseline line (the exact text of an error; the byte length and
    // SHA-256 of a result), and the four surfaces are identical.
    // `raw/version-99-0` is the one line that changes on purpose, checked apart.
    let probes = probe_map();
    let inputs = baseline_0_2_inputs();
    let count = |prefix: &str| {
        inputs
            .iter()
            .filter(|(label, _)| label.starts_with(prefix))
            .count()
    };
    assert_eq!(count("op/"), 14);
    assert_eq!(
        count("raw/"),
        20,
        "the 19 raw cases of 0.2 and version-99-0"
    );
    assert_eq!(count("inverse/"), 23, "20 pairs and 3 batches");
    assert_eq!(count("gen/"), 400);

    let mut compared = 0;
    for (label, _) in &inputs {
        if label == "raw/version-99-0" {
            continue;
        }
        let name = baseline_0_2_probe_name(label);
        let text = agreed_text(&probes[&name]);
        assert_matches_baseline_0_2_line(label, &text, "the four surfaces");
        compared += 1;
    }
    assert_eq!(compared, 456, "baseline lines compared");
}

/// The labels of the `unsupported-version` errors of a record.
fn unsupported_baseline_labels(lines: &BTreeMap<String, BaselineLine>) -> Vec<&str> {
    lines
        .iter()
        .filter(|(_, line)| {
            line.kind == "error"
                && line
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains(r#""code":"unsupported-version""#))
        })
        .map(|(label, _)| label.as_str())
        .collect()
}

#[test]
fn agreement_version_99_0_is_the_one_0_2_baseline_line_that_changes_on_every_surface() {
    // Exactly one line of each record is an `unsupported-version` error.
    assert_eq!(
        unsupported_baseline_labels(baseline()),
        ["raw/version-99-0"]
    );
    assert_eq!(
        unsupported_baseline_labels(baseline_0_2()),
        ["raw/version-99-0"]
    );

    // The 0.2 record's error with only the supported list and the message's
    // sentence changed is the committed new answer.
    let old = baseline_0_2()["raw/version-99-0"]
        .text
        .clone()
        .expect("an error line holds its text");
    let (message_old, list_old) = (
        "Supported versions: 0.1, 0.2.",
        r#""supportedVersions":["0.1","0.2"]"#,
    );
    assert_eq!(old.matches(message_old).count(), 1);
    assert_eq!(old.matches(list_old).count(), 1);
    let edited = old
        .replace(
            message_old,
            "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
        )
        .replace(
            list_old,
            r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
        );
    assert_ne!(edited, old);
    let path = workspace_root().join("fixtures/raw/version-99-0.json");
    let committed = parse_raw_input_case(&fs::read_to_string(&path).expect("the fixture"))
        .expect("a raw-input case");
    let committed_text = encode_error(&committed.expected);
    assert_eq!(
        edited, committed_text,
        "the 0.2 baseline with only the two edits"
    );

    // And it is what every surface answers to that request, as the 0.2 record's
    // own input.
    let probes = probe_map();
    let text = agreed_text(&probes[&baseline_0_2_probe_name("raw/version-99-0")]);
    assert_eq!(text, committed_text);
    let error = error_of(&text, "the four surfaces");
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert_eq!(error.version, "0.1", "found before a version is identified");
}

#[test]
fn agreement_every_other_unsupported_version_lists_the_eight_supported_ones_on_every_surface() {
    // `"99.0"`, `"0.10"`, `"0.9"`, `"1.0"` and `"0.0"`: well formed, not supported;
    // the 0.1 envelope, the version as named, the eight supported versions.
    let probes = probe_map();
    let cases = unsupported_cases();
    assert_eq!(cases.len(), 5);
    for case in &cases {
        let text = agreed_text(&probes[&case.probe.name]);
        assert_eq!(text, case.expected, "{}", case.probe.name);
        let error = error_of(&text, &case.probe.name);
        assert_eq!(error.code, ErrorCode::UnsupportedVersion);
        assert_eq!(error.version, "0.1", "{}", case.probe.name);
        assert_eq!(
            error.supported_versions.as_deref(),
            Some(&EIGHT_VERSIONS.map(str::to_owned)[..]),
            "{}",
            case.probe.name
        );
    }
}

// ---- contract 0.3: the replays -----------------------------------------------------------------

#[test]
fn agreement_the_light_set_replayed_under_0_3_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // The 16 grid and 2 viewer requests with the leading version rewritten to 0.3,
    // once with `operation` omitted and once with `"operation":"grid"` inserted
    // right after the version. Each is a result, so each carries 0.3; with that
    // version written back to 0.1 it is the 0.1 baseline line (byte length and
    // SHA-256), and the four surfaces are identical.
    let probes = probe_map();
    let result_head = r#"{"kind":"grid-result","version":"0.3","#;
    let mut checked = 0;
    for (label, _) in light_set() {
        for variant in ["omitted", "grid"] {
            let name = replay_0_3_light_name(variant, &label);
            let text = agreed_text(&probes[&name]);
            assert!(
                text.starts_with(result_head),
                "{name}: not a 0.3 grid result: {}",
                &text[..text.len().min(80)]
            );
            let restored = written_back(&text, true, "0.1", &name);
            assert_eq!(restored.len(), text.len(), "{name}");
            assert_matches_baseline_line(&label, &restored, &name);
            checked += 1;
        }
    }
    assert_eq!(checked, 36, "18 requests, replayed twice");
}

#[test]
fn agreement_the_0_2_record_replayed_under_0_3_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // Every request of the 0.2 record that starts with the 0.2 version and names no
    // operation 0.3 added, rewritten to 0.3: the 0.2 answer with only the version
    // changed (0.3 where the version was identified, 0.1 for an error found before),
    // identical on the four surfaces.
    let probes = probe_map();
    let split = split_0_2_record();
    assert_eq!(
        split.replayed.len() + split.excluded.len() + split.left_alone.len(),
        457
    );
    let left_alone: Vec<&str> = split.left_alone.iter().map(String::as_str).collect();
    assert_eq!(left_alone, LEFT_ALONE, "the requests never rewritten");

    let mut before_identification = Vec::new();
    for (label, _) in &split.replayed {
        let line = &baseline_0_2()[label.as_str()];
        let baseline_version = match &line.text {
            Some(text) => answer_version(text).1.to_owned(),
            None => "0.2".to_owned(),
        };
        let identified = baseline_version == "0.2";
        if !identified {
            before_identification.push(label.as_str());
        }
        let name = replay_0_3_record_name(label);
        let text = agreed_text(&probes[&name]);
        let restored = written_back(&text, identified, &baseline_version, &name);
        assert_eq!(restored.len(), text.len(), "{name}");
        assert_matches_line(line, label, &restored, &name);
    }
    assert_eq!(before_identification, BEFORE_IDENTIFICATION);
    assert_eq!(
        split.replayed.len(),
        457 - LEFT_ALONE.len() - EXCLUDED.len(),
        "requests replayed"
    );
}

#[test]
fn agreement_the_excluded_0_2_requests_are_exactly_those_naming_locate_or_offset() {
    // The requests of the 0.2 record that name `locate` or `offset` are excluded
    // from the rewrite and listed. Unrewritten they are still the exact 0.2 error
    // on every surface; rewritten to 0.3 the operation is recognized and the
    // request is refused at its field validation (the difference in 0.3 is that
    // the operation is recognized, not that such a request succeeds).
    let probes = probe_map();
    let split = split_0_2_record();
    let excluded: Vec<&str> = split
        .excluded
        .iter()
        .map(|(label, _, _)| label.as_str())
        .collect();
    assert_eq!(
        excluded,
        EXCLUDED.map(|(label, _)| label),
        "the requests that name locate or offset"
    );
    for ((label, original, _), (expected_label, under_0_3)) in split.excluded.iter().zip(EXCLUDED) {
        assert_eq!(label, expected_label);
        // Under its own version: the baseline's exact 0.2 error, on every surface.
        let line = &baseline_0_2()[label.as_str()];
        let text = agreed_text(&probes[&baseline_0_2_probe_name(label)]);
        assert_matches_line(line, label, &text, "the four surfaces at 0.2");
        assert_eq!(text, NOT_IN_0_2, "{label}");
        assert!(original.starts_with(HEAD_0_2), "{label}");
        // Rewritten to 0.3: recognized, then refused at its first unknown field.
        let text = agreed_text(&probes[&replay_0_3_record_name(label)]);
        assert_eq!(text, under_0_3, "{label}: rewritten to 0.3");
    }
}

// ---- contract 0.3: version gating ------------------------------------------------------------

#[test]
fn agreement_version_gating_of_locate_offset_and_phase_is_identical_on_every_surface() {
    // 0.1 naming `locate` or `offset`, with and without that operation's fields:
    // `unknown-field`, the 0.1 message. 0.2 naming either: the exact 0.2
    // `allowed-value` error with the three-name message. 0.3 naming `phase`:
    // `allowed-value` with the five-name message. Every case on the four surfaces.
    let probes = probe_map();
    for case in gating_cases() {
        let text = agreed_text(&probes[&case.probe.name]);
        assert_eq!(text, case.expected, "{}", case.probe.name);
    }
}

// ---- contract 0.3: the inverse pairs in the locate direction -------------------------------------

#[test]
fn agreement_inverse_pairs_locate_exactly_and_resolve_back_on_every_surface() {
    // Each of the 20 pairs is its own single-time `locate` request, from its
    // `time` (frame and remainder) and from its `elapsedSeconds` (as `seconds`),
    // and each of the 3 files is one batch of all its times, both ways. On the
    // four surfaces the outputs are identical and the located coordinate is the
    // pair's; resolving that coordinate back, under 0.3, gives the pair's time
    // and elapsed seconds.
    let probes = probe_map();
    let mut distinct = BTreeSet::new();
    let (mut singles, mut batched) = (0, 0);
    for case in inverse_cases() {
        let mut located_coordinates = Vec::new();
        for from_seconds in [false, true] {
            let source = source_name(from_seconds);
            for (index, pair) in case.pairs.iter().enumerate() {
                let name = inverse_locate_pair_name(&case, index, from_seconds);
                let text = agreed_text(&probes[&name]);
                let Answer::Locate(result) = answer_of(&text, &name) else {
                    panic!("{name}: a locate result");
                };
                assert_eq!(result.version, "0.3", "{name}");
                assert_eq!(result.located.len(), 1, "{name}");
                assert!(result.unavailable_spans.is_empty(), "{name}");
                let located = &result.located[0];
                assert!(
                    located.nearest_tick.is_none() && located.residual.is_none(),
                    "{name}: no divisions, no nearest tick"
                );
                assert_eq!(
                    located.point.coordinate, pair.coordinate,
                    "{name}: from {source}"
                );
                assert_eq!(located.point.time, pair.time, "{name}: time");
                assert_eq!(
                    located.point.elapsed_seconds, pair.elapsed_seconds,
                    "{name}: elapsedSeconds"
                );
                distinct.insert(format!("{}|{:?}", case.name, pair.coordinate));
                singles += 1;
            }

            let name = inverse_locate_batch_name(&case, from_seconds);
            let text = agreed_text(&probes[&name]);
            let Answer::Locate(result) = answer_of(&text, &name) else {
                panic!("{name}: a locate result");
            };
            assert_eq!(result.located.len(), case.pairs.len(), "{name}");
            for (index, (located, pair)) in result.located.iter().zip(&case.pairs).enumerate() {
                assert_eq!(located.point.coordinate, pair.coordinate, "{name}[{index}]");
                assert_eq!(located.point.time, pair.time, "{name}[{index}]: time");
                assert_eq!(
                    located.point.elapsed_seconds, pair.elapsed_seconds,
                    "{name}[{index}]: elapsedSeconds"
                );
                if !from_seconds {
                    located_coordinates.push(located.point.coordinate.clone());
                }
                batched += 1;
            }
        }

        // Resolve the located coordinates back: the request built from them is the
        // one the probes send, and its results are the pairs' times.
        let mut from_located = case.clone();
        for (pair, coordinate) in from_located.pairs.iter_mut().zip(&located_coordinates) {
            pair.coordinate = coordinate.clone();
        }
        let all: Vec<usize> = (0..case.pairs.len()).collect();
        assert_eq!(
            resolve_request_0_3(&from_located, &all),
            resolve_request_0_3(&case, &all),
            "{}: the resolve request of the located coordinates",
            case.name
        );
        for (index, pair) in case.pairs.iter().enumerate() {
            let name = inverse_resolve_0_3_pair_name(&case, index);
            let text = agreed_text(&probes[&name]);
            let Answer::Resolve(result) = answer_of(&text, &name) else {
                panic!("{name}: a resolve result");
            };
            assert_eq!(result.version, "0.3", "{name}");
            assert_eq!(result.points.len(), 1, "{name}");
            let point = &result.points[0];
            assert_eq!(point.coordinate, pair.coordinate, "{name}");
            assert_eq!(point.time, pair.time, "{name}: time");
            assert_eq!(
                point.elapsed_seconds, pair.elapsed_seconds,
                "{name}: elapsedSeconds"
            );
        }
        let name = inverse_resolve_0_3_batch_name(&case);
        let text = agreed_text(&probes[&name]);
        let Answer::Resolve(result) = answer_of(&text, &name) else {
            panic!("{name}: a resolve result");
        };
        assert_eq!(result.points.len(), case.pairs.len(), "{name}");
        for (index, (point, pair)) in result.points.iter().zip(&case.pairs).enumerate() {
            assert_eq!(point.time, pair.time, "{name}[{index}]: time");
            assert_eq!(
                point.elapsed_seconds, pair.elapsed_seconds,
                "{name}[{index}]: elapsedSeconds"
            );
        }
    }
    assert_eq!(singles, 40, "20 pairs, from the time and from the seconds");
    assert_eq!(batched, 40, "the same 20 pairs in the batches, both ways");
    assert_eq!(distinct.len(), 20, "distinct pairs");
}

// ---- contract 0.4: window, count, phase, unphase and coincidence -------------------------------

#[test]
fn agreement_every_window_count_phase_unphase_and_coincidence_example_is_identical_on_every_surface_and_equals_its_record()
 {
    // The 73 examples: 31 `window`, 13 `count`, 12 `phase`, 6 `unphase` and 11
    // `coincidence`. Each is a result whose `kind` names its operation and whose
    // version is 0.4. The library (the dispatcher), the real program, the
    // bridge's text entry and the compiled bridge in Node give exactly the
    // committed `expected` member of the file, byte for byte, and the typed entry
    // of the operation gives the same answer.
    let mut compared = 0;
    for (folder, count, kind) in WINDOW_FOLDERS {
        let cases = operation_cases(folder);
        assert_eq!(cases.len(), count, "fixtures/{folder}/");
        let prefix = format!(r#"{{"kind":"{kind}","version":"0.4""#);
        for case in &cases {
            let example = case.name.strip_prefix(&format!("{folder}/")).expect("name");
            let committed = committed_expected_text(folder, example);
            assert_eq!(
                case.expected, committed,
                "{}: the parsed and re-encoded record is the file's expected member",
                case.name
            );
            let texts = surface_texts(case);
            assert_eq!(texts.len(), 4, "{}: the four surfaces", case.name);
            for (surface, text) in &texts {
                assert_eq!(
                    text, &committed,
                    "{}: {surface} differs from the committed result",
                    case.name
                );
                assert!(text.starts_with(&prefix), "{}: {surface}", case.name);
                match (kind, answer_of(text, surface)) {
                    ("window-result", Answer::Window(_))
                    | ("count-result", Answer::Count(_))
                    | ("phase-result", Answer::Phase(_))
                    | ("unphase-result", Answer::Unphase(_))
                    | ("coincidence-result", Answer::Coincidence(_)) => {}
                    (_, other) => panic!("{}: {surface}: {other:?}", case.name),
                }
            }
            // The typed entry of the operation, built from the decoded request.
            let request = case.text().expect("a text request");
            assert!(
                typed_0_4::is_0_4_operation_request(request),
                "{}: a 0.4 operation request",
                case.name
            );
            let typed = typed_0_4::answer_through_the_typed_entry(request)
                .unwrap_or_else(|| panic!("{}: the typed request cannot be built", case.name))
                .unwrap_or_else(|error| panic!("{} (typed): {error:?}", case.name));
            assert_eq!(
                encode_answer(&typed),
                committed,
                "{}: the typed entry differs from the committed result",
                case.name
            );
            compared += 1;
        }
    }
    assert_eq!(compared, 73);
}

/// The version each of the 38 raw cases' error carries: the version of the
/// request once it was identified (0.4), and the older version for a request
/// that named a 0.4 operation under 0.1, 0.2 or 0.3.
fn raw_0_4_error_version(name: &str) -> &'static str {
    match name {
        "operation-count-in-0-1-request" => "0.1",
        "operation-phase-in-0-2-request" => "0.2",
        "operation-window-in-0-3-request" => "0.3",
        _ => "0.4",
    }
}

#[test]
fn agreement_the_38_raw_cases_added_by_0_4_are_identical_and_equal_their_committed_errors() {
    // Each case on the four surfaces equals its committed error (the raw-input
    // test above proves the two-step comparison for every raw file; this one
    // names the 38 cases of 0.4 and the version each error carries). Where the
    // request decodes to one of the five new operations, the typed entry refuses
    // it with the same error: its checks are the engine's, not the decoder's.
    let cases = all_cases();
    let mut distinct = BTreeSet::new();
    let mut typed_checked = Vec::new();
    for added in RAW_ADDED_FOR_0_4 {
        assert!(distinct.insert(added), "{added} is listed twice");
        let case = find(&cases, &format!("raw/{added}"));
        assert_agreement(&case);
        let error = error_of(&command_line(&case), &case.name);
        assert_eq!(error.version, raw_0_4_error_version(added), "{added}");
        assert_eq!(case.expected, encode_error(&error), "{added}");

        let request = case.text().expect("a text request");
        if let Some(typed) = typed_0_4::answer_through_the_typed_entry(request) {
            assert_eq!(
                typed.as_ref().err(),
                Some(&error),
                "{added}: the typed entry's answer"
            );
            typed_checked.push(added);
        }
    }
    assert_eq!(distinct.len(), 38);
    // The request-level refusals of the engine (limits, bounds, the terminal
    // rule) decode and reach the typed entry; the decoder's own refusals do not,
    // and a value beyond the typed request's bounded integers cannot be written
    // as one (the typed API's own limit).
    assert!(
        typed_checked.contains(&"window-beyond-the-endpoint-time")
            && typed_checked.contains(&"window-5001-bars-over-the-cap")
            && typed_checked.contains(&"coincidence-point-beyond-the-last-bar"),
        "{typed_checked:?}"
    );
}

#[test]
fn agreement_the_two_changed_raw_cases_list_the_eight_supported_versions_on_every_surface() {
    // `version-99-0` and `unsupported-version-0-9` are the only older raw files
    // whose answer 0.8 changes: the supported list gains 0.8, in the message and
    // in `supportedVersions`. The error is found before a version is identified,
    // so it carries 0.1. The text is written out here, and is the committed
    // expected error and the answer of every surface.
    let cases = all_cases();
    for (name, requested) in [("version-99-0", "99.0"), ("unsupported-version-0-9", "0.9")] {
        let expected = format!(
            concat!(
                r#"{{"kind":"error","version":"0.1","requestedVersion":"{requested}","#,
                r#""code":"unsupported-version","message":"Contract version {requested} is not supported. "#,
                r#"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}}"#
            ),
            requested = requested
        );
        let case = find(&cases, &format!("raw/{name}"));
        assert_eq!(case.expected, expected, "{name}: the committed file");
        let texts = surface_texts(&case);
        assert_eq!(texts.len(), 4, "{name}");
        for (surface, text) in &texts {
            assert_eq!(text, &expected, "{name}: {surface}");
            let error = error_of(text, surface);
            assert_eq!(
                error.code,
                ErrorCode::UnsupportedVersion,
                "{name}: {surface}"
            );
            assert_eq!(error.version, "0.1", "{name}: {surface}");
            assert_eq!(
                error.requested_version.as_deref(),
                Some(requested),
                "{name}: {surface}"
            );
            assert_eq!(
                error.supported_versions.as_deref(),
                Some(
                    &[
                        "0.1".to_owned(),
                        "0.2".to_owned(),
                        "0.3".to_owned(),
                        "0.4".to_owned(),
                        "0.5".to_owned(),
                        "0.6".to_owned(),
                        "0.7".to_owned(),
                        "0.8".to_owned()
                    ][..]
                ),
                "{name}: {surface}"
            );
        }
    }
}

#[test]
fn agreement_version_gating_of_the_0_4_operation_names_is_identical_on_every_surface() {
    // Each older version that names a 0.4 operation gets its own version's error,
    // and 0.4 naming an operation it does not define gets the ten-name message.
    // The texts are written out here (contract section 5.1), not read from the
    // files, and every surface gives them.
    let cases = all_cases();
    for (name, expected) in [
        (
            "operation-count-in-0-1-request",
            r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}"#,
        ),
        (
            "operation-phase-in-0-2-request",
            r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}"#,
        ),
        (
            "operation-window-in-0-3-request",
            r#"{"kind":"error","version":"0.3","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate or offset."}"#,
        ),
        (
            "operation-not-in-0-4",
            r#"{"kind":"error","version":"0.4","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count."}"#,
        ),
    ] {
        let case = find(&cases, &format!("raw/{name}"));
        let texts = surface_texts(&case);
        assert_eq!(texts.len(), 4, "{name}");
        for (surface, text) in &texts {
            assert_eq!(text, expected, "{name}: {surface}");
        }
    }
}

#[test]
fn agreement_the_program_and_the_compiled_bridge_run_the_0_4_dispatcher() {
    // A 0.4 request of each new operation is refused by the grid-only entry
    // (`answer_encoded`: `allowed-value` on `operation`). The real program and the
    // one compiled module, which in the same Node batch also answers the 0.1 grid,
    // the 0.2 `resolve` and the 0.3 `locate` examples, answer it with its result
    // kind: both run the 0.4 dispatcher, with no new argument.
    let cases = all_cases();
    for (name, kind) in [
        ("window/window-one-bar-divisions-5-6", "window-result"),
        ("count/count-8-bars-divisions-5-6", "count-result"),
        ("phase/phase-three-beat-cycle-in-4-4", "phase-result"),
        (
            "unphase/unphase-inverse-of-phase-three-beat",
            "unphase-result",
        ),
        ("coincidence/coincidence-period-only", "coincidence-result"),
    ] {
        let case = find(&cases, name);
        let refusal = answer_encoded(&case.bytes).expect_err("the grid-only entry refuses it");
        assert_eq!(refusal.field.as_deref(), Some("operation"), "{name}");
        assert_eq!(refusal.rule.as_deref(), Some("allowed-value"), "{name}");

        let program = command_line(&case);
        let compiled = node().outputs[&case.name].clone();
        for (surface, text) in [
            ("timetravel program", &program),
            ("compiled bridge in Node", &compiled),
        ] {
            assert!(
                text.starts_with(&format!(r#"{{"kind":"{kind}","version":"0.4""#)),
                "{name}: {surface}: {}",
                &text[..text.len().min(80)]
            );
            assert_eq!(text, &case.expected, "{name}: {surface}");
        }
    }
    // The same compiled module answered the older operations in the same run.
    for old in [
        "grid/one-bar-divisions-5-6",
        "resolve/resolve-unavailable-division",
        "locate/quantize-5-6-ties-and-residuals",
        "offset/offset-dotted-eighth-over-a-beat",
    ] {
        assert!(node().outputs.contains_key(old), "{old}");
    }
}

// ---- contract 0.4: the three frozen records and the replays (plan step 9) -----------------------
//
// The dispatcher is the same on every surface. Every input below is a probe: it goes
// to the library, the real program, the bridge's text entry and the compiled bridge,
// the four texts must be identical, and the text must be the record's answer (the exact
// text for an error, the byte length and SHA-256 for a result). The records are read,
// never written: `outcomes-0-1.tsv` and `outcomes-0-2.tsv` by the tests above (and the
// 821 matrix requests by `matrix.rs`), `outcomes-0-3.tsv` and `generated-0-3.jsonl`
// here.

/// The cases of the 0.3 record (21 operation fixtures, 21 raw cases, 46 inverse
/// `locate` requests, 400 generated requests, and the 457 cases of the 0.2 record
/// as the 0.3 build answered them, under the labels `0-2/...`).
const CASES_0_3: usize = 21 + 21 + 46 + 400 + 457;

/// The SHA-256 of `generated-0-3.jsonl`, as captured.
const GENERATED_0_3_DIGEST: &str =
    "24e6577fa559f795e0958719354945a160916063be81c74aa217378446969488";

/// The start of a 0.3 request: the version first.
const HEAD_0_3: &str = r#"{"version":"0.3","#;

static BASELINE_0_3: OnceLock<BTreeMap<String, BaselineLine>> = OnceLock::new();

/// The 0.3 baseline by label (`fixtures/compat/outcomes-0-3.tsv`, captured once from
/// the unchanged 0.3 build at dc25b11): `op/<folder>/<name>`, `raw/<name>`,
/// `inverse-locate/<case>/...`, `gen/locate/<n>`, `gen/offset/<n>` and the 0.2
/// record's cases as `0-2/<label>`, 945 lines.
fn baseline_0_3() -> &'static BTreeMap<String, BaselineLine> {
    BASELINE_0_3.get_or_init(|| {
        parse_baseline_file(
            "fixtures/compat/outcomes-0-3.tsv",
            CASES_0_3,
            &[
                "grid-result",
                "resolve-result",
                "reexpress-result",
                "locate-result",
                "offset-result",
            ],
        )
    })
}

/// Requires `text` to be the 0.3 baseline's answer for `label`.
fn assert_matches_baseline_0_3_line(label: &str, text: &str, surface: &str) {
    let line = baseline_0_3()
        .get(label)
        .unwrap_or_else(|| panic!("the 0.3 baseline has no line {label}"));
    assert_matches_line(line, label, text, surface);
}

/// The 400 generated requests the 0.3 record holds (`generated-0-3.jsonl`): 200
/// `locate`, then 200 `offset`.
fn generated_0_3_requests() -> Vec<String> {
    let path = workspace_root().join("fixtures/compat/generated-0-3.jsonl");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(
        sha256_hex(text.as_bytes()),
        GENERATED_0_3_DIGEST,
        "generated-0-3.jsonl is a frozen file and has changed"
    );
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    assert_eq!(lines.len(), 400, "the generated requests of the 0.3 record");
    lines
}

/// The request behind every label of the 0.3 record, 945 in all.
fn baseline_0_3_inputs() -> Vec<(String, Vec<u8>)> {
    let generated = generated_0_3_requests();
    let cases = all_cases();
    let inverse = inverse_cases();
    let zero_two: HashMap<String, Vec<u8>> = baseline_0_2_inputs().into_iter().collect();
    let mut inputs = Vec::new();
    for label in baseline_0_3().keys() {
        let bytes = if let Some(rest) = label.strip_prefix("0-2/") {
            zero_two
                .get(rest)
                .unwrap_or_else(|| panic!("{label}: the 0.2 record has no {rest}"))
                .clone()
        } else if let Some(name) = label.strip_prefix("op/") {
            find(&cases, name).bytes
        } else if label.starts_with("raw/") {
            find(&cases, label).bytes
        } else if let Some(rest) = label.strip_prefix("inverse-locate/") {
            inverse_locate_bytes(&inverse, label, rest)
        } else if let Some(number) = label.strip_prefix("gen/locate/") {
            let number: usize = number.parse().expect("a number");
            generated[number - 1].clone().into_bytes()
        } else if let Some(number) = label.strip_prefix("gen/offset/") {
            let number: usize = number.parse().expect("a number");
            generated[200 + number - 1].clone().into_bytes()
        } else {
            panic!("{label}: a label of no known kind");
        };
        inputs.push((label.clone(), bytes));
    }
    assert_eq!(inputs.len(), CASES_0_3, "the 0.3 record's inputs");
    inputs
}

/// The `locate` request of an `inverse-locate/<case>/pair-<i>/<time|seconds>` or
/// `inverse-locate/<case>/batch-<time|seconds>` label (`rest` is the label without
/// its first part).
fn inverse_locate_bytes(inverse: &[InverseCase], label: &str, rest: &str) -> Vec<u8> {
    let (case, indexes, from_seconds) = if let Some((name, source)) = rest.rsplit_once("/batch-") {
        let case = inverse
            .iter()
            .find(|case| case.name == name)
            .unwrap_or_else(|| panic!("{label}: no inverse case {name}"));
        (
            case.clone(),
            (0..case.pairs.len()).collect(),
            source == "seconds",
        )
    } else {
        let mut parts = rest.rsplitn(3, '/');
        let source = parts.next().expect("a source");
        let pair = parts.next().expect("a pair");
        let name = parts.next().expect("a case name");
        let case = inverse
            .iter()
            .find(|case| case.name == name)
            .unwrap_or_else(|| panic!("{label}: no inverse case {name}"));
        let index: usize = pair
            .strip_prefix("pair-")
            .and_then(|number| number.parse().ok())
            .unwrap_or_else(|| panic!("{label}: pair-<n>"));
        (case.clone(), vec![index], source == "seconds")
    };
    case.locate_request_text(&indexes, from_seconds)
        .into_bytes()
}

fn baseline_0_3_probe_name(label: &str) -> String {
    format!("baseline-0-3/{label}")
}

/// The unsupported-version lines the 0.3 record holds: `version-99-0` and
/// `unsupported-version-0-9` of its own, and `version-99-0` of the 0.2 record it repeats.
const CHANGED_0_3: [&str; 3] = [
    "raw/unsupported-version-0-9",
    "raw/version-99-0",
    "0-2/raw/version-99-0",
];

/// One record's requests, split by what the 0.4 replay does with each: the label and
/// the request with its leading version rewritten to 0.4.
struct Replay04 {
    /// Starts with the record's version and names no operation 0.4 newly recognizes.
    replayed: Vec<(String, String)>,
    /// Starts with the record's version and names an operation its own version did
    /// not recognize and 0.4 does: excluded; the label, the request as written, and
    /// the request rewritten to 0.4.
    excluded: Vec<(String, String, String)>,
    /// Does not start with the record's version: never rewritten.
    left_alone: Vec<String>,
}

fn split_for_0_4(inputs: Vec<(String, Vec<u8>)>, head: &str, newly: &[&str]) -> Replay04 {
    let mut split = Replay04 {
        replayed: Vec::new(),
        excluded: Vec::new(),
        left_alone: Vec::new(),
    };
    for (label, bytes) in inputs {
        let Some(text) = std::str::from_utf8(&bytes)
            .ok()
            .filter(|text| text.starts_with(head))
        else {
            split.left_alone.push(label);
            continue;
        };
        let rewritten = format!(
            r#"{{"version":"0.4",{}"#,
            text.strip_prefix(head).expect("the record's head")
        );
        match operation_named(text) {
            Some(operation) if newly.contains(&operation) => {
                split.excluded.push((label, text.to_owned(), rewritten));
            }
            _ => split.replayed.push((label, rewritten)),
        }
    }
    split
}

/// The operations the 0.2 build did not recognize and 0.4 does, and the same for 0.3.
const NEW_SINCE_0_2: [&str; 7] = [
    "locate",
    "offset",
    "phase",
    "unphase",
    "coincidence",
    "window",
    "count",
];
const NEW_SINCE_0_3: [&str; 5] = ["phase", "unphase", "coincidence", "window", "count"];

fn split_0_2_record_for_0_4() -> Replay04 {
    split_for_0_4(baseline_0_2_inputs(), HEAD_0_2, &NEW_SINCE_0_2)
}

/// The 0.3 record's own inputs (not the `0-2/` lines it repeats, which the 0.2
/// record's replay covers).
fn split_0_3_record_for_0_4() -> Replay04 {
    let own = baseline_0_3_inputs()
        .into_iter()
        .filter(|(label, _)| !label.starts_with("0-2/"))
        .collect();
    split_for_0_4(own, HEAD_0_3, &NEW_SINCE_0_3)
}

fn replay_0_4_light_name(variant: &str, label: &str) -> String {
    format!("replay-0-4/{variant}/{label}")
}

fn replay_0_4_record_name(record: &str, label: &str) -> String {
    format!("replay-0-4/record-{record}/{label}")
}

/// The 0.2 record's requests the 0.4 replay leaves alone, those it excludes, and the
/// 0.4 answer to each excluded request once its version is rewritten. 0.4 recognizes
/// `locate`, and the request, which carries grid fields, is refused at its first field
/// the operation does not define.
const LEFT_ALONE_0_2_FOR_0_4: [&str; 2] = ["raw/operation-in-0-1-request", "raw/version-99-0"];
const EXCLUDED_0_2_FOR_0_4: [(&str, &str); 1] = [(
    "raw/operation-not-in-0-2",
    r#"{"kind":"error","version":"0.4","code":"invalid-field","field":"startBar","rule":"unknown-field","message":"The request has a field the locate operation does not define: startBar."}"#,
)];

/// The 0.3 record's own requests the 0.4 replay leaves alone and excludes: the
/// excluded one names `phase` with `times`, a field `phase` does not define.
const LEFT_ALONE_0_3_FOR_0_4: [&str; 4] = [
    "raw/operation-locate-in-0-1-request",
    "raw/operation-offset-in-0-2-request",
    "raw/unsupported-version-0-9",
    "raw/version-99-0",
];
const EXCLUDED_0_3_FOR_0_4: [(&str, &str); 1] = [(
    "raw/operation-not-in-0-3",
    r#"{"kind":"error","version":"0.4","code":"invalid-field","field":"times","rule":"unknown-field","message":"The request has a field the phase operation does not define: times."}"#,
)];

/// The 0.1, 0.2 and 0.3 requests that name one of the five operations 0.4 adds, in
/// every combination the gating rule decides: 0.1 `unknown-field`, 0.2 and 0.3 their
/// own `allowed-value` message, and, for 0.4, a name it does not define.
fn gating_0_4_cases() -> Vec<GatingCase> {
    const BAR: &str = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}"#;
    let window = r#""window":{"firstFrame":"0","endFrameExclusive":"1"}"#.to_owned();
    let cycle = format!(r#""cycleLength":{BAR}"#);
    let operations: [(&str, String, &str); 5] = [
        ("window", window.clone(), "window"),
        ("count", window, "window"),
        ("phase", format!(r#"{cycle},"points":[]"#), "cycleLength"),
        ("unphase", format!(r#"{cycle},"items":[]"#), "cycleLength"),
        (
            "coincidence",
            format!(r#""cycleLengths":[{BAR}]"#),
            "cycleLengths",
        ),
    ];
    let mut cases = Vec::new();
    let mut add = |version: &str, operation: &str, own: Option<(&str, &str)>| {
        let field_sets: Vec<(&str, &str, Option<&str>)> = vec![
            (
                "own fields",
                own.map_or(GATING_GRID_FIELDS, |(_, text)| text),
                own.map(|(name, _)| name),
            ),
            ("grid fields", GATING_GRID_FIELDS, None),
            ("no fields", "", None),
        ];
        for (fields_label, fields, own_name) in field_sets {
            for last in [false, true] {
                let operation_member = format!(r#""operation":"{operation}""#);
                let mut members = vec![format!(r#""version":"{version}""#)];
                if !last {
                    members.push(operation_member.clone());
                }
                members.push(GATING_TIMELINE.to_owned());
                if !fields.is_empty() {
                    members.push(fields.to_owned());
                }
                if last {
                    members.push(operation_member);
                }
                let request = format!("{{{}}}", members.join(","));
                let expected = match version {
                    "0.1" => {
                        // The first member 0.1 does not define, in document order:
                        // the operation's own field when it comes before `operation`.
                        let field = match (last, own_name) {
                            (true, Some(name)) => name,
                            _ => "operation",
                        };
                        format!(
                            r#"{{"kind":"error","version":"0.1","code":"invalid-field","field":"{field}","rule":"unknown-field","message":"The request has a field this version does not define: {field}."}}"#
                        )
                    }
                    "0.2" => NOT_IN_0_2.to_owned(),
                    "0.3" => NOT_IN_0_3.to_owned(),
                    _ => NOT_IN_0_4.to_owned(),
                };
                cases.push(GatingCase {
                    probe: Probe {
                        name: format!(
                            "gating-0-4/{version}/{operation}/{fields_label}/{}",
                            if last { "last" } else { "first" }
                        ),
                        bytes: request.into_bytes(),
                    },
                    expected,
                });
            }
        }
    };
    for version in ["0.1", "0.2", "0.3"] {
        for (operation, text, first) in &operations {
            add(version, operation, Some((first, text)));
        }
    }
    add("0.4", "ramp", None);
    assert_eq!(cases.len(), (3 * 5 + 1) * 3 * 2, "the 0.4 gating cases");
    cases
}

/// The exact 0.4 error for an operation 0.4 does not define.
const NOT_IN_0_4: &str = r#"{"kind":"error","version":"0.4","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count."}"#;

/// Every input of the 0.4 compatibility checks that has no recorded text of its own.
fn contract_0_4_probes() -> Vec<Probe> {
    let mut probes = Vec::new();

    // The 0.3 record's own cases, each as the 0.3 build was asked it (the 0.2 record's
    // cases it repeats are the `baseline-0-2/` probes).
    for (label, bytes) in baseline_0_3_inputs() {
        if !label.starts_with("0-2/") {
            probes.push(Probe {
                name: baseline_0_3_probe_name(&label),
                bytes,
            });
        }
    }

    // The light set under 0.4, `operation` omitted and `grid`.
    for (label, request) in light_set() {
        for (variant, with_operation) in [("omitted", false), ("grid", true)] {
            probes.push(Probe {
                name: replay_0_4_light_name(variant, &label),
                bytes: replay_text_at(&request, "0.4", with_operation).into_bytes(),
            });
        }
    }

    // The 0.2 record and the 0.3 record's own cases under 0.4; the excluded requests
    // as rewritten (as written, they are the baseline probes).
    for (record, split) in [
        ("0-2", split_0_2_record_for_0_4()),
        ("0-3", split_0_3_record_for_0_4()),
    ] {
        for (label, rewritten) in &split.replayed {
            probes.push(Probe {
                name: replay_0_4_record_name(record, label),
                bytes: rewritten.clone().into_bytes(),
            });
        }
        for (label, _, rewritten) in &split.excluded {
            probes.push(Probe {
                name: replay_0_4_record_name(record, label),
                bytes: rewritten.clone().into_bytes(),
            });
        }
    }

    // The gating of the five new operations by the older versions.
    probes.extend(gating_0_4_cases().into_iter().map(|case| case.probe));
    probes
}

#[test]
fn agreement_the_0_3_record_through_the_dispatcher_equals_the_frozen_baseline_on_every_surface() {
    // The 21 `locate` and `offset` fixtures, the 20 raw cases 0.3 added and
    // `version-99-0`, the 46 inverse `locate` requests and the 400 generated requests:
    // each surface's text is the 0.3 baseline line (the exact text for an error, the
    // byte length and SHA-256 for a result) and the four surfaces are identical. The
    // two unsupported-version lines of the record's own cases change on purpose and
    // are checked apart, below.
    let probes = probe_map();
    let inputs = baseline_0_3_inputs();
    let own: Vec<&String> = inputs
        .iter()
        .map(|(label, _)| label)
        .filter(|label| !label.starts_with("0-2/"))
        .collect();
    let count = |prefix: &str| own.iter().filter(|label| label.starts_with(prefix)).count();
    assert_eq!(count("op/"), 21);
    assert_eq!(
        count("raw/"),
        21,
        "the 20 raw cases of 0.3 and version-99-0"
    );
    assert_eq!(count("inverse-locate/"), 46);
    assert_eq!(count("gen/"), 400);

    let mut compared = 0;
    for label in own {
        if CHANGED_0_3.contains(&label.as_str()) {
            continue;
        }
        let name = baseline_0_3_probe_name(label);
        let text = agreed_text(&probes[&name]);
        assert_matches_baseline_0_3_line(label, &text, "the four surfaces");
        compared += 1;
    }
    assert_eq!(compared, 488 - 2, "baseline lines compared");

    // The 457 lines of the 0.2 record the 0.3 record repeats are the 0.2 record's
    // own lines (so the surfaces' agreement with the 0.2 record, above, covers them).
    let mut repeated = 0;
    for (label, line) in baseline_0_2() {
        let again = &baseline_0_3()[&format!("0-2/{label}")];
        if label == "raw/version-99-0" {
            continue;
        }
        assert_eq!(
            (&line.kind, line.length, &line.digest, &line.text),
            (&again.kind, again.length, &again.digest, &again.text),
            "0-2/{label}"
        );
        repeated += 1;
    }
    assert_eq!(repeated, 456);
}

#[test]
fn agreement_the_unsupported_version_lines_of_the_0_3_record_change_on_every_surface() {
    // The unsupported-version lines of the 0.3 record are exactly `version-99-0` and
    // `unsupported-version-0-9` (and the 0.2 record's `version-99-0` it repeats). Each
    // record error with only the sentence's list and the supported list changed is the
    // committed new answer, which every surface gives to the record's own input.
    // (The map is ordered by label, so the lists are compared in label order.)
    let mut expected_labels = CHANGED_0_3.to_vec();
    expected_labels.sort_unstable();
    assert_eq!(unsupported_baseline_labels(baseline_0_3()), expected_labels);
    let probes = probe_map();
    for (label, probe_name, fixture) in [
        (
            "raw/version-99-0",
            baseline_0_3_probe_name("raw/version-99-0"),
            "version-99-0",
        ),
        (
            "raw/unsupported-version-0-9",
            baseline_0_3_probe_name("raw/unsupported-version-0-9"),
            "unsupported-version-0-9",
        ),
        (
            "0-2/raw/version-99-0",
            baseline_0_2_probe_name("raw/version-99-0"),
            "version-99-0",
        ),
    ] {
        let old = baseline_0_3()[label]
            .text
            .clone()
            .expect("an error line holds its text");
        let (message_old, list_old) = (
            "Supported versions: 0.1, 0.2, 0.3.",
            r#""supportedVersions":["0.1","0.2","0.3"]"#,
        );
        assert_eq!(old.matches(message_old).count(), 1, "{label}");
        assert_eq!(old.matches(list_old).count(), 1, "{label}");
        let edited = old
            .replace(
                message_old,
                "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
            )
            .replace(
                list_old,
                r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
            );
        assert_ne!(edited, old, "{label}");

        let path = workspace_root().join(format!("fixtures/raw/{fixture}.json"));
        let committed = parse_raw_input_case(&fs::read_to_string(&path).expect("the fixture"))
            .expect("a raw-input case");
        let committed_text = encode_error(&committed.expected);
        assert_eq!(
            edited, committed_text,
            "{label}: the record with only the two edits"
        );

        let text = agreed_text(&probes[&probe_name]);
        assert_eq!(text, committed_text, "{label}");
        let error = error_of(&text, "the four surfaces");
        assert_eq!(error.code, ErrorCode::UnsupportedVersion, "{label}");
        assert_eq!(error.version, "0.1", "{label}: found before identification");
        assert_eq!(
            error.supported_versions.as_deref(),
            Some(&EIGHT_VERSIONS.map(str::to_owned)[..]),
            "{label}"
        );
    }
}

#[test]
fn agreement_the_light_set_replayed_under_0_4_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // The 16 grid and 2 viewer requests with the leading version rewritten to 0.4,
    // once with `operation` omitted and once with `"operation":"grid"` inserted right
    // after the version. Each is a result, so each carries 0.4; with that version
    // written back to 0.1 it is the 0.1 baseline line (byte length and SHA-256), and
    // the four surfaces are identical.
    let probes = probe_map();
    let result_head = r#"{"kind":"grid-result","version":"0.4","#;
    let mut checked = 0;
    for (label, _) in light_set() {
        for variant in ["omitted", "grid"] {
            let name = replay_0_4_light_name(variant, &label);
            let text = agreed_text(&probes[&name]);
            assert!(
                text.starts_with(result_head),
                "{name}: not a 0.4 grid result: {}",
                &text[..text.len().min(80)]
            );
            let restored = written_back_from(&text, "0.4", true, "0.1", &name);
            assert_eq!(restored.len(), text.len(), "{name}");
            assert_matches_baseline_line(&label, &restored, &name);
            checked += 1;
        }
    }
    assert_eq!(checked, 36, "18 requests, replayed twice");
}

/// Replays a record under 0.4 on the four surfaces and requires its baseline answer
/// with only the version changed. Returns the labels whose error was found before a
/// version was identified.
fn replay_record_under_0_4(
    record: &str,
    split: &Replay04,
    lines: &BTreeMap<String, BaselineLine>,
    record_version: &str,
) -> Vec<String> {
    let probes = probe_map();
    let mut before_identification = Vec::new();
    for (label, _) in &split.replayed {
        let line = &lines[label.as_str()];
        // What the record's build carried: an error has its version in its text, and a
        // result of a request of the record's version carries that version.
        let baseline_version = match &line.text {
            Some(text) => answer_version(text).1.to_owned(),
            None => record_version.to_owned(),
        };
        let identified = baseline_version == record_version;
        if !identified {
            before_identification.push(label.clone());
        }
        let name = replay_0_4_record_name(record, label);
        let text = agreed_text(&probes[&name]);
        let restored = written_back_from(&text, "0.4", identified, &baseline_version, &name);
        assert_eq!(restored.len(), text.len(), "{name}");
        assert_matches_line(line, label, &restored, &name);
    }
    before_identification
}

#[test]
fn agreement_the_0_2_record_replayed_under_0_4_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // Every request of the 0.2 record that starts with the 0.2 version and names no
    // operation 0.4 newly recognizes, rewritten to 0.4: the 0.2 answer with only the
    // version changed (0.4 where the version was identified, 0.1 for an error found
    // before), identical on the four surfaces.
    let split = split_0_2_record_for_0_4();
    assert_eq!(
        split.replayed.len() + split.excluded.len() + split.left_alone.len(),
        457
    );
    let left_alone: Vec<&str> = split.left_alone.iter().map(String::as_str).collect();
    assert_eq!(left_alone, LEFT_ALONE_0_2_FOR_0_4, "never rewritten");
    let before = replay_record_under_0_4("0-2", &split, baseline_0_2(), "0.2");
    assert_eq!(before, ["raw/duplicate-key-before-version"]);
    assert_eq!(
        split.replayed.len(),
        457 - LEFT_ALONE_0_2_FOR_0_4.len() - EXCLUDED_0_2_FOR_0_4.len(),
        "requests replayed"
    );
}

#[test]
fn agreement_the_0_3_record_replayed_under_0_4_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // The same for the 0.3 record's own cases that start with the 0.3 version: the 21
    // `locate` and `offset` fixtures, 20 raw cases, 46 inverse `locate` requests and
    // 400 generated requests, by the operation each names.
    let split = split_0_3_record_for_0_4();
    assert_eq!(
        split.replayed.len() + split.excluded.len() + split.left_alone.len(),
        CASES_0_3 - 457
    );
    let left_alone: Vec<&str> = split.left_alone.iter().map(String::as_str).collect();
    assert_eq!(left_alone, LEFT_ALONE_0_3_FOR_0_4, "never rewritten");
    let before = replay_record_under_0_4("0-3", &split, baseline_0_3(), "0.3");
    assert!(before.is_empty(), "{before:?}");
    assert_eq!(
        split.replayed.len(),
        (21 + 21 + 46 + 400) - LEFT_ALONE_0_3_FOR_0_4.len() - EXCLUDED_0_3_FOR_0_4.len(),
        "requests replayed"
    );
}

#[test]
fn agreement_the_excluded_requests_are_exactly_those_naming_an_operation_0_4_newly_recognizes() {
    // The requests of a record that name an operation its own version did not
    // recognize and 0.4 does are excluded from the rewrite and listed. As written they
    // are still the record's exact answer on every surface; rewritten to 0.4 the
    // operation is recognized and the request is refused at its field validation.
    let probes = probe_map();
    let zero_three_own: Vec<(String, Vec<u8>)> = baseline_0_3_inputs()
        .into_iter()
        .filter(|(label, _)| !label.starts_with("0-2/"))
        .collect();
    for (record, split, inputs, expected, record_baseline, newly, own_probe) in [
        (
            "0-2",
            split_0_2_record_for_0_4(),
            baseline_0_2_inputs(),
            EXCLUDED_0_2_FOR_0_4,
            baseline_0_2(),
            &NEW_SINCE_0_2[..],
            baseline_0_2_probe_name as fn(&str) -> String,
        ),
        (
            "0-3",
            split_0_3_record_for_0_4(),
            zero_three_own,
            EXCLUDED_0_3_FOR_0_4,
            baseline_0_3(),
            &NEW_SINCE_0_3[..],
            baseline_0_3_probe_name as fn(&str) -> String,
        ),
    ] {
        let excluded: Vec<&str> = split
            .excluded
            .iter()
            .map(|(label, _, _)| label.as_str())
            .collect();
        assert_eq!(
            excluded,
            expected.map(|(label, _)| label),
            "{record}: the requests that name a newly recognized operation"
        );
        // No other request of the record names one anywhere in its text.
        for (label, bytes) in &inputs {
            if excluded.contains(&label.as_str()) {
                continue;
            }
            let text = String::from_utf8_lossy(bytes);
            for operation in newly {
                assert!(
                    !text.contains(&format!(r#""operation":"{operation}""#)),
                    "{record} {label} names {operation}"
                );
            }
        }
        for ((label, _, _), (expected_label, under_0_4)) in split.excluded.iter().zip(expected) {
            assert_eq!(label, expected_label);
            let line = &record_baseline[label.as_str()];
            let text = agreed_text(&probes[&own_probe(label)]);
            assert_matches_line(line, label, &text, "the four surfaces, as written");
            let text = agreed_text(&probes[&replay_0_4_record_name(record, label)]);
            assert_eq!(text, under_0_4, "{record} {label}: rewritten to 0.4");
        }
    }
}

#[test]
fn agreement_version_gating_of_the_five_new_operations_is_identical_on_every_surface() {
    // 0.1 naming `window`, `count`, `phase`, `unphase` or `coincidence`, with and
    // without that operation's fields: `unknown-field`, the 0.1 message. 0.2 and 0.3
    // naming any of them: the exact `allowed-value` error of their own version, with its
    // three- or five-name message. 0.4 naming `ramp`: `allowed-value` with the ten-name
    // message. Every case on the four surfaces.
    let probes = probe_map();
    for case in gating_0_4_cases() {
        let text = agreed_text(&probes[&case.probe.name]);
        assert_eq!(text, case.expected, "{}", case.probe.name);
    }
}

#[test]
fn agreement_the_contract_0_5_fixtures_are_identical_on_every_surface_and_equal_their_record() {
    // 13 grid fixtures, 41 operation examples (27 ratio examples and 14 bound
    // pairs) and 39 raw cases. Each is answered by the library, the real
    // program, the bridge's text entry and the compiled bridge in Node, and all
    // give the committed result or error.
    let cases = contract_0_5_cases();
    assert_eq!(cases.len(), 13 + 41 + 39);
    for case in &cases {
        assert_agreement(case);
    }
}

#[test]
fn agreement_the_contract_0_6_fixtures_are_identical_on_every_surface_and_equal_their_record() {
    // 7 grid fixtures, 56 operation examples and 32 raw cases of pre-roll and signed
    // positions: the library, the real program, the bridge's text entry and the compiled
    // bridge in Node give the committed result or error, byte for byte.
    let cases = contract_0_6_cases();
    assert_eq!(cases.len(), 7 + 56 + 32);
    for case in &cases {
        assert_agreement(case);
    }
}

#[test]
fn agreement_the_contract_0_7_fixtures_are_identical_on_every_surface_and_equal_their_record() {
    // 8 grid fixtures, 59 operation examples and 41 raw cases of tempo and meter maps: the
    // library, the real program, the bridge's text entry and the compiled bridge in Node give
    // the committed result or error, byte for byte. Their requests carry `changes`.
    let cases = contract_0_7_cases();
    assert_eq!(cases.len(), 8 + 59 + 41);
    assert!(
        cases.iter().any(|case| case
            .text()
            .is_some_and(|text| text.contains(r#""changes":[{"#))),
        "some case carries a non-empty `changes`"
    );
    for case in &cases {
        assert_agreement(case);
    }
}

// ---- contract 0.8: pulse trains (`pulses` and `pulse-count`) ----------------------------

#[test]
fn agreement_the_contract_0_8_fixtures_are_identical_on_every_surface_and_equal_their_record() {
    // 1 grid fixture (the original version probe), 5 operation examples and 6 raw cases of
    // pulse trains: the library, the real program, the bridge's text entry and the compiled
    // bridge in Node give the committed result or error, byte for byte.
    let cases = contract_0_8_cases();
    assert_eq!(cases.len(), 1 + 5 + 6);
    assert!(
        cases.iter().any(|case| case
            .text()
            .is_some_and(|text| text.contains(r#""operation":"pulses""#))),
        "some case asks for pulses"
    );
    for case in &cases {
        assert_agreement(case);
    }
}

/// 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz: a bar is 96,000 frames.
const TRAIN_PLAIN: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
/// 140 quarter-note BPM, 4/4 grouped 2+2: a whole note is 82,285 5/7 frames.
const TRAIN_FRACTIONAL: &str = r#""tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000"#;
const TRAIN_ANCHOR_BAR_1: &str =
    r#""anchor":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const TRAIN_ANCHOR_FRAME_0: &str = r#""anchor":{"frame":"0"}"#;
const TRAIN_THREE_EIGHTHS: &str =
    r#""cycleLength":{"amount":{"numerator":"3","denominator":"8"},"unit":"whole-notes"}"#;

/// The exact text of the 0.8 error `limit-exceeded`, limit `pulses`, for 10,001 pulses.
const PULSES_LIMIT_10001: &str = r#"{"kind":"error","version":"0.8","code":"limit-exceeded","limit":{"name":"pulses","value":"10000"},"message":"This request would list 10001 pulses; at most 10000 are listed.","suggestion":"Use a shorter window or a longer cycle length, or ask pulse-count, which answers 10001."}"#;
/// A count above 2^127 - 1, judged before the limit of 10,000 pulses (PC3).
const PULSES_UNREPRESENTABLE_COUNT: &str = r#"{"kind":"error","version":"0.8","code":"unrepresentable-value","field":"window","rule":"exact-value-bound","limit":{"name":"exact-integer-magnitude","value":"170141183460469231731687303715884105727"},"message":"A required exact value is too large to represent."}"#;
/// The 0.1 answer to any request that has an `operation` member.
const OPERATION_AT_0_1: &str = r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}"#;

/// A request of `operation` at `version`: the timeline, the cycle length, the anchor
/// (or none), the window, and the rest of the members, in the order the design writes.
fn train_request(
    version: &str,
    operation: &str,
    timeline: &str,
    cycle: &str,
    anchor: &str,
    window: (&str, &str),
    rest: &str,
) -> String {
    let anchor = if anchor.is_empty() {
        String::new()
    } else {
        format!(",{anchor}")
    };
    format!(
        r#"{{"version":"{version}","operation":"{operation}",{timeline},{cycle}{anchor},"window":{{"firstFrame":"{}","endFrameExclusive":"{}"}}{rest}}}"#,
        window.0, window.1
    )
}

fn train_window(first: &str, end: &str, frame_count: &str) -> String {
    format!(
        r#"{{"firstFrame":"{first}","endFrameExclusive":"{end}","frameCount":"{frame_count}"}}"#
    )
}

fn train_count_answer(window: &str, count: &str) -> String {
    format!(
        r#"{{"kind":"pulse-count-result","version":"0.8","window":{window},"count":"{count}"}}"#
    )
}

fn train_pulses_answer(window: &str, positions: &[&str]) -> String {
    format!(
        r#"{{"kind":"pulses-result","version":"0.8","window":{window},"positions":[{}]}}"#,
        positions.join(",")
    )
}

/// The 0.8 requests and the exact answer of each, written out. The pulse tables come
/// from the independent oracle of the engine's `pulses.rs` (PT1, PT8b, CL4, PC1 to PC3),
/// and the error texts from the design.
fn pulse_cases() -> Vec<GatingCase> {
    let mut cases: Vec<GatingCase> = Vec::new();
    let mut add = |name: String, request: String, expected: String| {
        cases.push(GatingCase {
            probe: Probe {
                name: format!("pulses-0-8/{name}"),
                bytes: request.into_bytes(),
            },
            expected,
        });
    };

    // PT1: a pulse every 3/8 of a whole note, 36,000 frames; the first four pulses.
    let pt1_window = train_window("0", "144000", "144000");
    add(
        "pt1/pulses".to_owned(),
        train_request(
            "0.8",
            "pulses",
            TRAIN_PLAIN,
            TRAIN_THREE_EIGHTHS,
            TRAIN_ANCHOR_BAR_1,
            ("0", "144000"),
            "",
        ),
        concat!(
            r#"{"kind":"pulses-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"144000","frameCount":"144000"},"positions":["#,
            r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"cycle":"0"},"#,
            r#"{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"cycle":"1"},"#,
            r#"{"coordinate":{"bar":1,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"72000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"2"},"frames":["72000"],"cycle":"2"},"#,
            r#"{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"108000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"4"},"frames":["108000"],"cycle":"3"}]}"#
        )
        .to_owned(),
    );
    add(
        "pt1/pulse-count".to_owned(),
        train_request(
            "0.8",
            "pulse-count",
            TRAIN_PLAIN,
            TRAIN_THREE_EIGHTHS,
            TRAIN_ANCHOR_BAR_1,
            ("0", "144000"),
            "",
        ),
        train_count_answer(&pt1_window, "4"),
    );

    // PT8b: 140 BPM, so a pulse at 123,428 4/7 lies between frames 123,428 and 123,429
    // (cycle 4), and one at 154,285 5/7 between 154,285 and 154,286 (cycle 5). By time a
    // pulse belongs to the window of its floor frame; by nearest frame, to its nearest.
    let pulse_4 = |nearest: bool| {
        format!(
            r#"{{"coordinate":{{"bar":2,"span":2,"fraction":{{"numerator":"0","denominator":"1"}}}},"time":{{"frame":"123428","remainder":{{"numerator":"4","denominator":"7"}}}},"elapsedSeconds":{{"numerator":"18","denominator":"7"}},"frames":["123428","123429"]{},"cycle":"4"}}"#,
            if nearest {
                r#","nearestFrame":"123429""#
            } else {
                ""
            }
        )
    };
    let pulse_5 = |nearest: bool| {
        format!(
            r#"{{"coordinate":{{"bar":2,"span":2,"fraction":{{"numerator":"3","denominator":"4"}}}},"time":{{"frame":"154285","remainder":{{"numerator":"5","denominator":"7"}}}},"elapsedSeconds":{{"numerator":"45","denominator":"14"}},"frames":["154285","154286"]{},"cycle":"5"}}"#,
            if nearest {
                r#","nearestFrame":"154286""#
            } else {
                ""
            }
        )
    };
    let by_nearest = r#","assign":"nearest-frame""#;
    let first_window = train_window("120000", "123429", "3429");
    let second_window = train_window("123429", "160000", "36571");
    for (name, window, assign, positions) in [
        (
            "pt8b/by-time-first",
            ("120000", "123429"),
            "",
            vec![pulse_4(false)],
        ),
        (
            "pt8b/by-time-second",
            ("123429", "160000"),
            "",
            vec![pulse_5(false)],
        ),
        (
            "pt8b/by-nearest-first",
            ("120000", "123429"),
            by_nearest,
            vec![],
        ),
        (
            "pt8b/by-nearest-second",
            ("123429", "160000"),
            by_nearest,
            vec![pulse_4(true), pulse_5(true)],
        ),
    ] {
        let window_text = if window.0 == "120000" {
            &first_window
        } else {
            &second_window
        };
        let positions: Vec<&str> = positions.iter().map(String::as_str).collect();
        for operation in ["pulses", "pulse-count"] {
            let request = train_request(
                "0.8",
                operation,
                TRAIN_FRACTIONAL,
                TRAIN_THREE_EIGHTHS,
                TRAIN_ANCHOR_FRAME_0,
                window,
                assign,
            );
            let expected = if operation == "pulses" {
                train_pulses_answer(window_text, &positions)
            } else {
                train_count_answer(window_text, &positions.len().to_string())
            };
            add(format!("{name}/{operation}"), request, expected);
        }
    }

    // CL4: by nearest frame, the pulse of cycle -192,000,001 rounds to frame -96,000,000
    // but lies before the timeline, so it is not in the window; the pulse of cycle
    // -192,000,000 is, with frame and nearest frame -96,000,000 (bar -999).
    let cl4_window = train_window("-96000000", "-95999999", "1");
    for operation in ["pulses", "pulse-count"] {
        add(
            format!("cl4/{operation}"),
            train_request(
                "0.8",
                operation,
                TRAIN_PLAIN,
                r#""cycleLength":{"amount":{"numerator":"1","denominator":"2"},"unit":"frames"}"#,
                TRAIN_ANCHOR_BAR_1,
                ("-96000000", "-95999999"),
                by_nearest,
            ),
            if operation == "pulses" {
                train_pulses_answer(
                    &cl4_window,
                    &[
                        r#"{"coordinate":{"bar":-999,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"-96000000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"-2000","denominator":"1"},"frames":["-96000000"],"nearestFrame":"-96000000","cycle":"-192000000"}"#,
                    ],
                )
            } else {
                train_count_answer(&cl4_window, "1")
            },
        );
    }

    // PC2: one pulse a frame, window [0, 10,001): `pulses` refuses with the limit, no
    // field, and the suggestion names `pulse-count`, which answers 10,001.
    let one_frame =
        r#""cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"frames"}"#;
    add(
        "pc2/pulses-limit".to_owned(),
        train_request(
            "0.8",
            "pulses",
            TRAIN_PLAIN,
            one_frame,
            "",
            ("0", "10001"),
            "",
        ),
        PULSES_LIMIT_10001.to_owned(),
    );
    add(
        "pc2/pulse-count".to_owned(),
        train_request(
            "0.8",
            "pulse-count",
            TRAIN_PLAIN,
            one_frame,
            "",
            ("0", "10001"),
            "",
        ),
        train_count_answer(&train_window("0", "10001", "10001"), "10001"),
    );

    // PC3: a cycle of 1/10^30 frame over a window of 10^9 frames is 10^39 pulses, above
    // 2^127 - 1: both operations are `unrepresentable-value` at `window`, before the limit.
    let tiny = r#""cycleLength":{"amount":{"numerator":"1","denominator":"1000000000000000000000000000000"},"unit":"frames"}"#;
    for operation in ["pulses", "pulse-count"] {
        add(
            format!("pc3/{operation}"),
            train_request(
                "0.8",
                operation,
                TRAIN_PLAIN,
                tiny,
                "",
                ("0", "1000000000"),
                "",
            ),
            PULSES_UNREPRESENTABLE_COUNT.to_owned(),
        );
    }

    // The legacy rejection: at 0.2 to 0.7 the two names are not operations, and the
    // answer is byte for byte the one to `frobnicate`; at 0.1 `operation` is not a field.
    for (version, message) in [
        (
            "0.2",
            "Operation must be one of grid, resolve or reexpress.",
        ),
        (
            "0.3",
            "Operation must be one of grid, resolve, reexpress, locate or offset.",
        ),
        ("0.4", TEN_OPERATIONS_MESSAGE),
        ("0.5", TEN_OPERATIONS_MESSAGE),
        ("0.6", TEN_OPERATIONS_MESSAGE),
        ("0.7", TEN_OPERATIONS_MESSAGE),
    ] {
        let expected = format!(
            r#"{{"kind":"error","version":"{version}","code":"invalid-field","field":"operation","rule":"allowed-value","message":"{message}"}}"#
        );
        for operation in ["frobnicate", "pulses", "pulse-count"] {
            add(
                format!("legacy/{version}/{operation}"),
                train_request(
                    version,
                    operation,
                    TRAIN_PLAIN,
                    TRAIN_THREE_EIGHTHS,
                    TRAIN_ANCHOR_BAR_1,
                    ("0", "144000"),
                    "",
                ),
                expected.clone(),
            );
        }
    }
    for operation in ["pulses", "pulse-count"] {
        add(
            format!("legacy/0.1/{operation}"),
            train_request(
                "0.1",
                operation,
                TRAIN_PLAIN,
                TRAIN_THREE_EIGHTHS,
                TRAIN_ANCHOR_BAR_1,
                ("0", "144000"),
                "",
            ),
            OPERATION_AT_0_1.to_owned(),
        );
    }
    cases
}

/// What 0.4 to 0.7 say to an operation they do not define.
const TEN_OPERATIONS_MESSAGE: &str = "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.";

fn pulse_probes() -> Vec<Probe> {
    pulse_cases().into_iter().map(|case| case.probe).collect()
}

#[test]
fn agreement_pulse_trains_are_identical_on_every_surface_and_equal_the_written_answers() {
    // PT1 (`pulses` and `pulse-count`), PT8b and CL4 (both assignment rules), the
    // `pulses` limit refusal and the unrepresentable count (PC2, PC3): the library,
    // the real program, the bridge's text entry and the compiled bridge in Node give the
    // exact text written out above, byte for byte.
    let probes = probe_map();
    let cases: Vec<GatingCase> = pulse_cases()
        .into_iter()
        .filter(|case| !case.probe.name.starts_with("pulses-0-8/legacy/"))
        .collect();
    assert_eq!(cases.len(), 2 + 8 + 2 + 2 + 2, "the 0.8 cases");
    for case in &cases {
        let text = agreed_text(&probes[&case.probe.name]);
        assert_eq!(text, case.expected, "{}", case.probe.name);
    }
}

#[test]
fn agreement_pulses_and_pulse_count_before_0_8_are_the_unknown_operation_answer_on_every_surface() {
    // At 0.2 to 0.7 `pulses` and `pulse-count` are answered byte for byte as `frobnicate`
    // is (the version's own `allowed-value` message); at 0.1 `operation` is an
    // `unknown-field`. Every case on the four surfaces.
    let probes = probe_map();
    let cases: Vec<GatingCase> = pulse_cases()
        .into_iter()
        .filter(|case| case.probe.name.starts_with("pulses-0-8/legacy/"))
        .collect();
    assert_eq!(cases.len(), 6 * 3 + 2, "the legacy cases");
    for case in &cases {
        let text = agreed_text(&probes[&case.probe.name]);
        assert_eq!(text, case.expected, "{}", case.probe.name);
    }
}

#[test]
fn agreement_the_0_8_pulse_limit_refusal_has_the_pulses_limit_and_no_field_on_every_surface() {
    // The fields of the refusal, read from the decoded text of one surface agreed on by all.
    let probes = probe_map();
    let text = agreed_text(&probes["pulses-0-8/pc2/pulses-limit"]);
    let error = error_of(&text, "the four surfaces");
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(error.version, "0.8");
    assert_eq!(error.field, None);
    let limit = error.limit.as_ref().expect("a limit");
    assert_eq!(
        (limit.name.as_str(), limit.value.as_str()),
        ("pulses", "10000")
    );
}

// ---- pulse trains across `changes` and a ratio tempo (PT2, PT13) and GV1, built at run time ----
//
// No committed fixture bytes: the requests are made here and the expected answers are the tables
// below, which are the independent oracle's values for the design cases PT2, PT13 and GV1 (the same
// literals as the engine's `pulses.rs`).

/// PT2: from bar 3, 90 BPM 7/8 grouped 2+2+3.
const TRAIN_TEMPO_CHANGE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
/// PT13 and GV1: a ratio tempo, then 267/2 BPM in 7/8 grouped 2+2+3 from bar 3.
const TRAIN_RATIO_CHANGE: &str = r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"267/2","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;

/// One pulse: `cycle`, time frame and remainder (numerator, denominator), coordinate bar, span and
/// fraction (numerator, denominator), elapsed seconds (numerator, denominator) and the frames.
type TrainPulse = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    u32,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
);

#[rustfmt::skip]
const PT2_PULSES: &[TrainPulse] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"]),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"]),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"]),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"]),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"]),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"]),
    ("6", "224000", "0", "1", 3, 2, "0", "1", "14", "3", &["224000"]),
    ("7", "272000", "0", "1", 3, 3, "1", "3", "17", "3", &["272000"]),
    ("8", "320000", "0", "1", 4, 1, "1", "2", "20", "3", &["320000"]),
];
#[rustfmt::skip]
const PT13_PULSES: &[TrainPulse] = &[
    ("-2", "-64800", "0", "1", 0, 2, "0", "1", "-27", "20", &["-64800"]),
    ("-1", "-32400", "0", "1", 0, 3, "1", "2", "-27", "40", &["-32400"]),
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"]),
    ("1", "32400", "0", "1", 1, 2, "1", "2", "27", "40", &["32400"]),
    ("2", "64800", "0", "1", 1, 4, "0", "1", "27", "20", &["64800"]),
    ("3", "97200", "0", "1", 2, 1, "1", "2", "81", "40", &["97200"]),
    ("4", "129600", "0", "1", 2, 3, "0", "1", "27", "10", &["129600"]),
    ("5", "162000", "0", "1", 2, 4, "1", "2", "27", "8", &["162000"]),
    ("6", "194373", "3", "89", 3, 2, "0", "1", "1802", "445", &["194373", "194374"]),
    ("7", "226732", "52", "89", 3, 3, "1", "3", "2102", "445", &["226732", "226733"]),
    ("8", "259092", "12", "89", 4, 1, "1", "2", "2402", "445", &["259092", "259093"]),
];

struct ChangeTrain {
    name: &'static str,
    timeline: &'static str,
    /// `firstFrame`, `endFrameExclusive` and the `frameCount` the answer states.
    window: (&'static str, &'static str, &'static str),
    pulses: &'static [TrainPulse],
}

fn change_trains() -> [ChangeTrain; 2] {
    [
        ChangeTrain {
            name: "pt2",
            timeline: TRAIN_TEMPO_CHANGE,
            window: ("0", "330000", "330000"),
            pulses: PT2_PULSES,
        },
        ChangeTrain {
            name: "pt13",
            timeline: TRAIN_RATIO_CHANGE,
            window: ("-86400", "260000", "346400"),
            pulses: PT13_PULSES,
        },
    ]
}

fn train_position(pulse: &TrainPulse) -> String {
    let (cycle, frame, rn, rd, bar, span, fnum, fden, sn, sd, frames) = *pulse;
    let frames = frames
        .iter()
        .map(|frame| format!("\"{frame}\""))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        r#"{{"coordinate":{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{fnum}","denominator":"{fden}"}}}},"time":{{"frame":"{frame}","remainder":{{"numerator":"{rn}","denominator":"{rd}"}}}},"elapsedSeconds":{{"numerator":"{sn}","denominator":"{sd}"}},"frames":[{frames}],"cycle":"{cycle}"}}"#
    )
}

fn change_train_name(train: &ChangeTrain, operation: &str) -> String {
    format!("pulses-0-8/changes/{}/{operation}", train.name)
}

/// GV1: the five positions of `resolve`, before bar 1, across the join and after it.
const GV1_POINTS: &str = r#""points":[{"bar":0,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":0,"span":4,"fraction":{"numerator":"1","denominator":"2"}},{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":3,"span":3,"fraction":{"numerator":"1","denominator":"2"}},{"bar":4,"span":1,"fraction":{"numerator":"0","denominator":"1"}}]"#;

fn gv1_request(version: &str) -> String {
    format!(r#"{{"version":"{version}","operation":"resolve",{TRAIN_RATIO_CHANGE},{GV1_POINTS}}}"#)
}

const GV1_NAME_0_8: &str = "pulses-0-8/changes/gv1/resolve-at-0-8";
const GV1_NAME_0_7: &str = "pulses-0-8/changes/gv1/resolve-at-0-7";

fn change_train_probes() -> Vec<Probe> {
    let mut probes = Vec::new();
    for train in change_trains() {
        for operation in ["pulses", "pulse-count"] {
            probes.push(Probe {
                name: change_train_name(&train, operation),
                bytes: train_request(
                    "0.8",
                    operation,
                    train.timeline,
                    TRAIN_THREE_EIGHTHS,
                    TRAIN_ANCHOR_BAR_1,
                    (train.window.0, train.window.1),
                    "",
                )
                .into_bytes(),
            });
        }
    }
    for (name, version) in [(GV1_NAME_0_8, "0.8"), (GV1_NAME_0_7, "0.7")] {
        probes.push(Probe {
            name: name.to_owned(),
            bytes: gv1_request(version).into_bytes(),
        });
    }
    probes
}

#[test]
fn agreement_pulse_trains_across_changes_and_a_ratio_tempo_are_identical_on_every_surface_and_equal_the_oracle()
 {
    // PT2 (a tempo and meter change between pulses 5 and 6, a step of 44,000 frames) and PT13 (a ratio
    // tempo, pre-roll and a change together): `pulses` gives the written table and `pulse-count` its
    // length, byte for byte, on the library, the real program, the bridge's text entry and the compiled
    // bridge in Node.
    let probes = probe_map();
    for train in change_trains() {
        let (first, end, frame_count) = train.window;
        let window = train_window(first, end, frame_count);
        let positions: Vec<String> = train.pulses.iter().map(train_position).collect();
        let positions: Vec<&str> = positions.iter().map(String::as_str).collect();

        let name = change_train_name(&train, "pulses");
        assert_eq!(
            agreed_text(&probes[&name]),
            train_pulses_answer(&window, &positions),
            "{name}"
        );
        let name = change_train_name(&train, "pulse-count");
        assert_eq!(
            agreed_text(&probes[&name]),
            train_count_answer(&window, &train.pulses.len().to_string()),
            "{name}"
        );
    }
}

#[test]
fn agreement_gv1_resolve_at_0_8_keeps_ratio_tempo_pre_roll_and_changes_on_every_surface() {
    // GV1: `resolve` at 0.8 gives frames -86,400; -10,800; 172,800; 232,125 75/89 and 248,305 55/89
    // (the design's values), every surface agrees, and the answer is the 0.7 answer with the version
    // 0.8 (both versions on every surface).
    let probes = probe_map();
    let at_0_8 = agreed_text(&probes[GV1_NAME_0_8]);
    let at_0_7 = agreed_text(&probes[GV1_NAME_0_7]);
    assert_eq!(
        at_0_8.replacen(r#""version":"0.8""#, r#""version":"0.7""#, 1),
        at_0_7
    );
    assert!(at_0_8.starts_with(r#"{"kind":"resolve-result","version":"0.8","#));
    assert_eq!(at_0_8.matches(r#""coordinate":"#).count(), 5);
    let mut from = 0;
    for (frame, numerator, denominator) in [
        ("-86400", "0", "1"),
        ("-10800", "0", "1"),
        ("172800", "0", "1"),
        ("232125", "75", "89"),
        ("248305", "55", "89"),
    ] {
        let time = format!(
            r#""time":{{"frame":"{frame}","remainder":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
        );
        let at = at_0_8[from..]
            .find(&time)
            .unwrap_or_else(|| panic!("{time}\nnot found in order in\n{at_0_8}"));
        from += at + time.len();
    }
}
