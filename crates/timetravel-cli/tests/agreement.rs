//! Cross-surface agreement (BR5.4, NFR2.1, NFR10.1).
//!
//! The same input goes to every surface that can take it and the output text is
//! compared byte for byte:
//!
//! 1. the library (`answer_encoded`, then the shared encoder);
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
//! (invalid UTF-8) runs through the library and the command line tool.
//!
//! Node and the WebAssembly toolchain are required test runners: if one is
//! missing the Node step FAILS with the fix named. It is never skipped.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use timetravel_bridge::handle_request;
use timetravel_contract::fixtures::{parse_grid_fixture, parse_raw_input_case};
use timetravel_contract::{
    ContractError, ErrorCode, GridResult, Outcome, decode_outcome, encode_error, encode_outcome,
    encode_result, limits,
};
use timetravel_engine::api::answer_encoded;

// The process runner with its bounded wait, the Node runner and the difference
// reporter are shared with `process.rs` and `matrix.rs`.
mod support;
use support::workspace_root;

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

fn grid_cases() -> Vec<Case> {
    json_files("grid")
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable fixture");
            let fixture = parse_grid_fixture(&text).expect("a grid fixture");
            let Outcome::GridResult(result) = &fixture.expected else {
                panic!("{}: a grid fixture expects a result", fixture.name);
            };
            Case {
                name: format!("grid/{}", fixture.name),
                bytes: fixture.request.clone().into_bytes(),
                expected: encode_result(result),
            }
        })
        .collect()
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
    cases.extend(raw_cases());
    cases.push(oversized_case());
    cases.push(tempo_121_case());
    cases.push(exact_cap_case());
    cases.push(multibyte_over_cap_case());
    cases
}

fn find(cases: &[Case], name: &str) -> Case {
    cases
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no case named {name}"))
        .clone()
}

// ---- the surfaces ---------------------------------------------------------

fn library(case: &Case) -> String {
    support::library_text(&case.bytes)
}

/// The real `timetravel` program, a fresh process within the shared bound.
/// Returns the one outcome line with its stream choice and exit code checked
/// (a result is exit 0 on standard output; every error here is a request
/// failure, exit 2, on standard error; BR5.2) and then normalised away.
fn command_line(case: &Case) -> String {
    let name = &case.name;
    support::run_program(&case.bytes)
        .and_then(|run| run.outcome_line())
        .unwrap_or_else(|message| panic!("{name}: {message}"))
        .text
}

fn bridge_text_entry(case: &Case) -> Option<String> {
    case.text().map(handle_request)
}

// ---- the compiled bridge in Node --------------------------------------------

/// What the Node step reported.
struct NodeRun {
    /// The output text for each case, by case name.
    outputs: HashMap<String, String>,
    /// The size of the compiled module Node loaded.
    wasm_bytes: usize,
    /// How many cases Node answered.
    answered: usize,
}

static NODE_RUN: OnceLock<Result<NodeRun, String>> = OnceLock::new();

/// Runs every text case through the compiled bridge in one Node batch (the
/// shared runner builds the bridge once and bounds the run).
fn node_run() -> Result<NodeRun, String> {
    let cases: Vec<Case> = all_cases()
        .into_iter()
        .filter(|case| case.text().is_some())
        .collect();
    let inputs: Vec<Vec<u8>> = cases.iter().map(|case| case.bytes.clone()).collect();
    let batch = support::run_node("node-cases", &inputs, false)?;

    let mut outputs = HashMap::new();
    for (index, case) in cases.iter().enumerate() {
        outputs.insert(case.name.clone(), batch.answer(index)?);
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
/// unnoticed. Step two: every other surface that can take the input gives that
/// same text: the real program (a request failure is exit 2 with the one line
/// on standard error and nothing on standard output) and, for text, the bridge's
/// text entry and the compiled bridge in Node.
fn prove_raw_case(case: &Case, committed: &ContractError) {
    let name = &case.name;
    let committed_text = encode_error(committed);
    assert_eq!(case.expected, committed_text, "{name}: the case's text");

    // Step one.
    let answer = answer_encoded(&case.bytes);
    match &answer {
        Err(error) => assert_eq!(
            error, committed,
            "{name}: the library's error is not the committed expected error"
        ),
        Ok(_) => panic!("{name}: the library answered a result; the case expects an error"),
    }
    assert_eq!(
        encode_outcome(&answer),
        committed_text,
        "{name}: the library's text is not the committed expected error"
    );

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
    // The 19 raw cases of U1 to U3 and the ten U4 adds for the rules and limits
    // none of them reached (BR4.1; the completeness test names the pairs).
    assert!(paths.len() >= 29, "{} raw cases", paths.len());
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
    let mut texts = vec![
        ("library", library(case)),
        ("timetravel program", command_line(case)),
    ];
    if let Some(text) = bridge_text_entry(case) {
        texts.push(("bridge text entry", text));
        texts.push((
            "compiled bridge in Node",
            node().outputs[&case.name].clone(),
        ));
    }
    texts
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
    let text_cases = all_cases()
        .iter()
        .filter(|case| case.text().is_some())
        .count();
    // Node answered every text case, from a real WebAssembly module.
    assert_eq!(run.answered, text_cases);
    // The generated cases added in U3 are among them.
    for case in [
        tempo_121_case(),
        exact_cap_case(),
        multibyte_over_cap_case(),
    ] {
        assert!(run.outputs.contains_key(&case.name), "{}", case.name);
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
