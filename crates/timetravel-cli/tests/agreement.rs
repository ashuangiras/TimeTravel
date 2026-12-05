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

// ---- the cases ------------------------------------------------------------

/// One input and the outcome text the contract expects for it.
#[derive(Clone)]
struct Case {
    name: String,
    bytes: Vec<u8>,
    expected: String,
}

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
    cases.extend(raw_cases());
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
    let tail = request
        .strip_prefix(HEAD_0_1)
        .unwrap_or_else(|| panic!("a request that does not start with {HEAD_0_1}"));
    if with_operation {
        format!(r#"{{"version":"0.2","operation":"grid",{tail}"#)
    } else {
        format!(r#"{{"version":"0.2",{tail}"#)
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
    probes
}

fn probe_map() -> HashMap<String, Probe> {
    probes()
        .into_iter()
        .map(|probe| (probe.name.clone(), probe))
        .collect()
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

/// The baseline by label: `matrix/<n>`, `raw/<name>`, `grid/<name>`,
/// `viewer/<name>` and `generated/oversized-request`, 869 lines. Header lines
/// start with `#`.
fn baseline() -> &'static BTreeMap<String, BaselineLine> {
    BASELINE.get_or_init(|| {
        let path = workspace_root().join("fixtures/compat/outcomes-0-1.tsv");
        let content =
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let mut lines = BTreeMap::new();
        for line in content.lines().filter(|line| !line.starts_with('#')) {
            let columns: Vec<&str> = line.split('\t').collect();
            let label = columns[0].to_owned();
            let kind = columns.get(1).copied().unwrap_or_default();
            match (kind, columns.len()) {
                ("grid-result", 4) | ("error", 5) => {}
                _ => panic!("{label}: a baseline line of kind {kind:?}"),
            }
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
        assert_eq!(lines.len(), 869, "the baseline's cases");
        lines
    })
}

/// Requires `text` to be the baseline's answer for `label`: the exact text for
/// an error, the byte length and the SHA-256 for a result. A mismatch names
/// the label and the surface.
fn assert_matches_baseline_line(label: &str, text: &str, surface: &str) {
    let line = baseline()
        .get(label)
        .unwrap_or_else(|| panic!("the baseline has no line {label}"));
    match line.kind.as_str() {
        "error" => {
            let expected = line.text.as_deref().expect("an error line holds its text");
            if let Some(message) = support::describe_difference(label, surface, expected, text) {
                panic!("the baseline error differs: {message}");
            }
            assert_eq!(text.len(), line.length, "{label}: {surface}: length");
        }
        "grid-result" => {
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
        other => panic!("{label}: a baseline line of kind {other}"),
    }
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
    // The 29 raw inputs of 0.1 (the frozen baseline holds exactly these) and
    // the 19 cases contract 0.2 adds; the baseline is read below.
    let baseline_raw = baseline()
        .keys()
        .filter(|label| label.starts_with("raw/"))
        .count();
    assert_eq!(baseline_raw, 29, "the raw inputs of 0.1");
    assert_eq!(paths.len(), baseline_raw + 19, "{} raw cases", paths.len());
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
        .filter(|case| case.name.starts_with("raw/") && !baseline().contains_key(&case.name))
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
    let (message_old, message_new) = ("Supported versions: 0.1.", "Supported versions: 0.1, 0.2.");
    let (list_old, list_new) = (
        r#""supportedVersions":["0.1"]"#,
        r#""supportedVersions":["0.1","0.2"]"#,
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
            Some(&["0.1".to_owned(), "0.2".to_owned()][..]),
            "{surface}"
        );
    }
}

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
