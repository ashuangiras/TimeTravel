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
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use timetravel_bridge::handle_request;
use timetravel_contract::fixtures::{parse_grid_fixture, parse_raw_input_case};
use timetravel_contract::{
    ContractError, ErrorCode, GridResult, Outcome, decode_outcome, encode_error, encode_outcome,
    encode_result, limits,
};
use timetravel_engine::api::answer_encoded;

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

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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
    encode_outcome(&answer_encoded(&case.bytes))
}

/// The real `timetravel` program. Returns the one outcome line with its stream
/// choice and exit code checked and then normalised away.
fn command_line(case: &Case) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_timetravel"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the timetravel program starts");
    let mut stdin = child.stdin.take().expect("a piped standard input");
    let bytes = case.bytes.clone();
    let feeder = std::thread::spawn(move || {
        // The tool may stop reading at the cap and close its end: not an error.
        let _ = stdin.write_all(&bytes);
    });
    let output = child.wait_with_output().expect("the program finishes");
    feeder.join().expect("the feeder thread");

    let stdout = String::from_utf8(output.stdout).expect("text on standard output");
    let stderr = String::from_utf8(output.stderr).expect("text on standard error");
    let code = output.status.code();
    let name = &case.name;
    let (line, stream_was_stdout) = match (stdout.is_empty(), stderr.is_empty()) {
        (false, true) => (stdout, true),
        (true, false) => (stderr, false),
        _ => panic!(
            "{name}: exactly one stream must hold the outcome (stdout {stdout:?}, stderr {stderr:?})"
        ),
    };
    // A result is exit 0 on standard output; every error here is a request
    // failure, exit 2, on standard error (BR5.2).
    assert_eq!(code, Some(if stream_was_stdout { 0 } else { 2 }), "{name}");
    let text = line
        .strip_suffix('\n')
        .unwrap_or_else(|| panic!("{name}: the line is not newline-terminated"));
    assert!(!text.contains('\n'), "{name}: more than one line");
    text.to_owned()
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

/// The version `scripts/tool-versions.env` records, the one source of truth.
fn recorded(key: &str) -> String {
    let text = fs::read_to_string(workspace_root().join("scripts/tool-versions.env"))
        .expect("scripts/tool-versions.env");
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key}=")))
        .map(|value| value.trim().trim_matches('"').to_owned())
        .unwrap_or_else(|| panic!("{key} is not recorded in scripts/tool-versions.env"))
}

/// A command run from the workspace root with the coverage and build flags of
/// an outer `cargo llvm-cov` or `cargo test` removed, so the WebAssembly build
/// is a plain one.
fn clean_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command.current_dir(workspace_root());
    for (key, _) in std::env::vars() {
        let drop = key.starts_with("CARGO_LLVM_COV")
            || matches!(
                key.as_str(),
                "RUSTFLAGS"
                    | "CARGO_ENCODED_RUSTFLAGS"
                    | "RUSTDOCFLAGS"
                    | "RUSTC_WRAPPER"
                    | "RUSTC_WORKSPACE_WRAPPER"
                    | "CARGO_TARGET_DIR"
                    | "CARGO_BUILD_TARGET"
                    | "CARGO_BUILD_TARGET_DIR"
                    | "CARGO_BUILD_RUSTFLAGS"
                    | "CARGO_INCREMENTAL"
                    | "LLVM_PROFILE_FILE"
            );
        if drop {
            command.env_remove(key);
        }
    }
    command
}

/// [`clean_command`] with arguments.
fn clean_command_with(program: &str, args: &[&str]) -> Command {
    let mut command = clean_command(program);
    command.args(args);
    command
}

/// Runs a tool and returns its standard output, or the failure with `fix`.
fn tool_output(mut command: Command, what: &str, fix: &str) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|error| format!("{what} could not be started ({error}). {fix}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr
            .lines()
            .rev()
            .take(25)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        return Err(format!("{what} failed ({}). {fix}\n{tail}", output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn node_run() -> Result<NodeRun, String> {
    let setup = "Run scripts/setup-tools.sh --through 3 (needs the network).";

    // The tools are required, never skipped.
    tool_output(
        clean_command_with("node", &["--version"]),
        "Node",
        "Node is the required local WebAssembly test runner; install it (nodejs.org).",
    )?;
    let wasm_bindgen = tool_output(
        clean_command_with("wasm-bindgen", &["--version"]),
        "wasm-bindgen",
        setup,
    )?;
    let wanted = format!("wasm-bindgen {}", recorded("WASM_BINDGEN_VERSION"));
    if wasm_bindgen.trim() != wanted {
        return Err(format!(
            "wasm-bindgen is '{}', expected '{wanted}'. {setup}",
            wasm_bindgen.trim()
        ));
    }

    let work = workspace_root().join("target/agreement");
    let target_dir = work.join("wasm-target");
    let package_dir = work.join("node-package");
    let cases_dir = work.join("node-cases");
    for dir in [&package_dir, &cases_dir] {
        fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    }

    // 1. Build the bridge for WebAssembly, in a folder of its own.
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let mut build = clean_command(cargo);
    build
        .args([
            "build",
            "-p",
            "timetravel-bridge",
            "--target",
            "wasm32-unknown-unknown",
            "--locked",
        ])
        .arg("--target-dir")
        .arg(&target_dir);
    tool_output(build, "The WebAssembly build of timetravel-bridge", setup)?;
    let module = target_dir.join("wasm32-unknown-unknown/debug/timetravel_bridge.wasm");

    // 2. Generate the Node package from it.
    let mut bindgen = clean_command("wasm-bindgen");
    bindgen
        .args([
            "--target",
            "nodejs",
            "--out-name",
            "timetravel_bridge",
            "--out-dir",
        ])
        .arg(&package_dir)
        .arg(&module);
    tool_output(bindgen, "wasm-bindgen", setup)?;

    // 3. Write every text case to a file and let Node answer each one.
    let cases: Vec<Case> = all_cases()
        .into_iter()
        .filter(|case| case.text().is_some())
        .collect();
    for (index, case) in cases.iter().enumerate() {
        let file = cases_dir.join(format!("{index}.txt"));
        fs::write(&file, &case.bytes).map_err(|error| format!("{}: {error}", file.display()))?;
    }
    let mut run = clean_command("node");
    run.arg(workspace_root().join("scripts/wasm-agreement.mjs"))
        .arg(&package_dir)
        .arg(&cases_dir)
        .arg(cases.len().to_string());
    let report = tool_output(
        run,
        "The Node run of the compiled bridge",
        "See scripts/wasm-agreement.mjs.",
    )?;

    let mut lines = report.lines();
    let header = lines.next().ok_or("Node printed nothing")?;
    let fields: Vec<&str> = header.split('\t').collect();
    let [tag, size, kind] = fields[..] else {
        return Err(format!("unexpected header from Node: {header}"));
    };
    if tag != "module" || kind != "function" {
        return Err(format!("unexpected header from Node: {header}"));
    }
    let wasm_bytes: usize = size
        .parse()
        .map_err(|_| format!("bad module size in {header}"))?;

    let mut outputs = HashMap::new();
    for line in lines {
        let (index, document) = line
            .split_once('\t')
            .ok_or_else(|| format!("bad line from Node: {line}"))?;
        let index: usize = index
            .parse()
            .map_err(|_| format!("bad case number in: {line}"))?;
        let case = cases
            .get(index)
            .ok_or_else(|| format!("Node answered unknown case {index}"))?;
        outputs.insert(case.name.clone(), document.to_owned());
    }
    Ok(NodeRun {
        answered: outputs.len(),
        outputs,
        wasm_bytes,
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

#[test]
fn agreement_two_bar_and_nearest_fixtures_are_identical_on_every_surface() {
    let cases = grid_cases();
    assert_eq!(cases.len(), 4);
    for case in &cases {
        assert_agreement(case);
    }
}

#[test]
fn agreement_every_raw_input_case_is_identical_on_every_surface_that_takes_it() {
    let cases = raw_cases();
    assert!(cases.len() >= 16, "{} raw cases", cases.len());
    let mut bytes_only = 0;
    for case in &cases {
        if case.text().is_none() {
            bytes_only += 1;
        }
        assert_agreement(case);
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
