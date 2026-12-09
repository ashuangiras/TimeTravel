//! Step 4c: the success matrix on every surface (rules BR3.1 to BR3.5; NFR2.1,
//! NFR2.2, NFR3.4, NFR8.5, NFR10.5, NFR10.10 to NFR10.12; scenarios S7, S15, S16).
//!
//! All 821 requests of `fixtures/matrix/requests.jsonl` run through the library,
//! a fresh real `timetravel` process per request, and the compiled bridge (one
//! Node batch), and the three outputs must be the same text. A difference names
//! the line, its section and the surface, with the first differing offset and a
//! short window. The three `deliberately-refused` lines must be `limit-exceeded`
//! on `positions` everywhere, and every other line a grid result. The CLI half
//! of the split 24,000/24,001 check also lives here: the program's and the
//! bridge's answers to that request equal the library's (the library's equals the
//! independent reference model's in `reference_model.rs`).
//!
//! Contract 0.2 adds three tests that compare the same 821 requests with the
//! frozen 0.1 baseline (`fixtures/compat/outcomes-0-1.tsv`, never written here)
//! on all three surfaces: as written, then with the leading version rewritten to
//! `0.2` and `operation` omitted, then with `"operation":"grid"` inserted after
//! the version. The expected answer is the baseline line (the exact text for an
//! error, the byte length and SHA-256 for a result); under 0.2 only the version
//! at the start of the answer changes, and the test writes it back to `0.1` in
//! place before it compares.
//!
//! Contract 0.3 adds two more of the same kind: the leading version rewritten to
//! `0.3`, once with `operation` omitted and once with `"operation":"grid"`. Every
//! matrix request is a version 0.1 request whose only errors (the three refusals
//! for size) are found after the version is identified, so each replayed answer
//! carries 0.3 and is the baseline line with that version written back to `0.1`.
//!
//! Contract 0.4 (plan Steps 9 and 10) adds two more replays the same way (the
//! leading version rewritten to `0.4`, `operation` omitted and `"operation":"grid"`),
//! and three tests of the new operations whose expected texts come from an
//! independent exact model written for them (`support/model_0_4.rs`; the engine's
//! `reference_model.rs` is the other, `BigRational` one): a seeded set of `window`,
//! `count`, `phase`, `unphase` and `coincidence` requests, the 200,000-position
//! window (WI5b) with the request one position beyond it, and the 8- and 32-bar
//! windows (WS1). The library, the real program and the compiled bridge must each
//! give the model's text, byte for byte.
//!
//! Every test is `#[ignore]`d: `cargo test --workspace` and the coverage run do
//! not run them. `scripts/check.sh` runs them as step 4c with
//!
//! ```text
//! cargo test -p timetravel-cli --test matrix --locked -- --ignored
//! ```
//!
//! on this file only, never workspace-wide. The bridge's answers (about 185 MB)
//! go through scratch files under `target/agreement/matrix/`, cleared at the start
//! of each run and removed at its end; they are read one at a time.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use timetravel_contract::{
    Answer, AnswerOutcome, ErrorCode, GridRequest, Outcome, decode_answer, decode_outcome,
    decode_request,
};

mod support;
use support::{
    describe_difference, library_text, line_label, remove_node_scratch, run_node, run_program,
    sha256_hex, workspace_root,
};

// The independent exact model of the five 0.4 operations, for the seeded matrix and the
// run-time window checks.
#[path = "support/model_0_4.rs"]
mod model_0_4;

// ---- the matrix files ------------------------------------------------------------

fn matrix_folder() -> PathBuf {
    workspace_root().join("fixtures/matrix")
}

/// One section of `manifest.json`.
struct Section {
    name: String,
    first_line: usize,
    lines: usize,
    expect: String,
}

/// The text of `"key": "value"` in one manifest line.
fn text_field(line: &str, key: &str) -> String {
    let marker = format!("\"{key}\": \"");
    let start = line
        .find(&marker)
        .unwrap_or_else(|| panic!("{key} in {line}"))
        + marker.len();
    let rest = &line[start..];
    rest[..rest.find('"').expect("a closing quote")].to_owned()
}

/// The number of `"key": 123` in one manifest line.
fn number_field(line: &str, key: &str) -> usize {
    let marker = format!("\"{key}\": ");
    let start = line
        .find(&marker)
        .unwrap_or_else(|| panic!("{key} in {line}"))
        + marker.len();
    let digits: String = line[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().unwrap_or_else(|_| panic!("{key} in {line}"))
}

/// The sections of `manifest.json`, one entry per line of the file.
fn sections() -> Vec<Section> {
    let text = fs::read_to_string(matrix_folder().join("manifest.json")).expect("the manifest");
    text.lines()
        .filter(|line| line.contains("\"firstLine\":"))
        .map(|line| Section {
            name: text_field(line, "name"),
            first_line: number_field(line, "firstLine"),
            lines: number_field(line, "lines"),
            expect: text_field(line, "expect"),
        })
        .collect()
}

/// One request line of the matrix, with where it came from.
struct MatrixLine {
    /// 1 to 821, named in every failure message.
    number: usize,
    section: String,
    text: String,
    /// Whether the section expects a grid result (otherwise `limit-exceeded`
    /// on `positions`).
    expects_result: bool,
}

impl MatrixLine {
    fn label(&self) -> String {
        line_label(self.number, &self.section)
    }
}

fn request_lines() -> Vec<String> {
    let text =
        fs::read_to_string(matrix_folder().join("requests.jsonl")).expect("the requests file");
    assert!(text.ends_with('\n'), "requests.jsonl ends with a newline");
    text.lines().map(str::to_owned).collect()
}

fn matrix_lines() -> Vec<MatrixLine> {
    let requests = request_lines();
    let mut lines = Vec::new();
    for section in sections() {
        let expects_result = match section.expect.as_str() {
            "grid-result" => true,
            "error:limit-exceeded limit=positions" => false,
            other => panic!(
                "{}: an expectation this check does not know: {other}",
                section.name
            ),
        };
        for number in section.first_line..section.first_line + section.lines {
            let text = requests
                .get(number - 1)
                .unwrap_or_else(|| panic!("{}: line {number} is not in the file", section.name));
            lines.push(MatrixLine {
                number,
                section: section.name.clone(),
                text: text.clone(),
                expects_result,
            });
        }
    }
    assert_eq!(
        lines.len(),
        requests.len(),
        "every line belongs to a section"
    );
    lines
}

// ---- the comparison --------------------------------------------------------------------

/// Compares the three texts of one line: the library's is the comparison point.
/// Returns one message for each surface that differs.
fn compare_line(label: &str, library: &str, program: &str, bridge: &str) -> Vec<String> {
    [("timetravel program", program), ("compiled bridge", bridge)]
        .into_iter()
        .filter_map(|(surface, text)| describe_difference(label, surface, library, text))
        .collect()
}

/// A line is what its section says: a grid result, or the refusal for size.
fn check_kind(line: &MatrixLine, library: &str) -> Result<(), String> {
    let label = line.label();
    match (line.expects_result, decode_prefix(library)) {
        (true, Kind::GridResult) | (false, Kind::Error) => {}
        (expected, found) => {
            return Err(format!(
                "{label}: expected {}, the library gave {found:?}",
                if expected {
                    "a grid result"
                } else {
                    "an error"
                }
            ));
        }
    }
    if line.expects_result {
        return Ok(());
    }
    match decode_outcome(library) {
        Ok(Outcome::Error(error))
            if error.code == ErrorCode::LimitExceeded
                && error.limit.as_ref().map(|limit| limit.name.as_str()) == Some("positions") =>
        {
            Ok(())
        }
        other => Err(format!(
            "{label}: expected limit-exceeded on positions, the library gave {other:?}"
        )),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Kind {
    GridResult,
    Error,
    Other,
}

/// Tells a result from an error without decoding a result of megabytes.
fn decode_prefix(text: &str) -> Kind {
    if text.starts_with(r#"{"kind":"grid-result""#) {
        Kind::GridResult
    } else if text.starts_with(r#"{"kind":"error""#) {
        Kind::Error
    } else {
        Kind::Other
    }
}

fn seconds(duration: Duration) -> String {
    format!("{:.1} s", duration.as_secs_f64())
}

fn fail_with(problems: &[String], what: &str) -> ! {
    let shown: Vec<&str> = problems.iter().take(8).map(String::as_str).collect();
    panic!(
        "{what}: {} problem(s); the first {}:\n{}",
        problems.len(),
        shown.len(),
        shown.join("\n")
    );
}

// ---- the manifest and the tested range ------------------------------------------------------

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_manifest_sections_cover_every_line_of_the_file() {
    let sections = sections();
    let shape: Vec<(&str, usize, usize)> = sections
        .iter()
        .map(|section| (section.name.as_str(), section.first_line, section.lines))
        .collect();
    assert_eq!(
        shape,
        [
            ("worked-examples", 1, 18),
            ("nfr2-matrix", 19, 400),
            ("seeded", 419, 400),
            ("deliberately-refused", 819, 3),
        ]
    );
    for section in &sections[..3] {
        assert_eq!(section.expect, "grid-result", "{}", section.name);
    }
    assert_eq!(sections[3].expect, "error:limit-exceeded limit=positions");
    assert_eq!(request_lines().len(), 821);
    assert_eq!(matrix_lines().len(), 821);
}

fn decoded_section(name: &str) -> Vec<GridRequest> {
    matrix_lines()
        .into_iter()
        .filter(|line| line.section == name)
        .map(|line| {
            decode_request(line.text.as_bytes())
                .unwrap_or_else(|error| panic!("{}: {error:?}", line.label()))
        })
        .collect()
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_file_still_covers_the_tested_range() {
    // The range of AC6.2.3 (BR3.2), read from the file itself, so a regenerated
    // file that lost part of it fails here and not silently. This is test
    // coverage, not a limit on accepted values.
    let matrix = decoded_section("nfr2-matrix");
    assert_eq!(matrix.len(), 400);

    // Sample rates 44.1, 48, 88.2, 96 and 192 kHz.
    let mut rates: Vec<u64> = matrix
        .iter()
        .map(|request| request.sample_rate.to_u64().expect("a small rate"))
        .collect();
    rates.sort_unstable();
    rates.dedup();
    assert_eq!(rates, [44_100, 48_000, 88_200, 96_000, 192_000]);

    // Tempos from 20 to 400 BPM, fractional ones included.
    let tempos: Vec<&str> = matrix
        .iter()
        .map(|request| request.tempo.value.as_str())
        .collect();
    let values: Vec<f64> = tempos
        .iter()
        .map(|text| text.parse().expect("a decimal tempo"))
        .collect();
    let (lowest, highest) = values
        .iter()
        .fold((f64::MAX, f64::MIN), |(low, high), value| {
            (low.min(*value), high.max(*value))
        });
    assert!(
        lowest <= 20.0 && highest >= 400.0 - 0.01,
        "{lowest} to {highest}"
    );
    assert!(tempos.contains(&"20") && tempos.contains(&"400"));
    let mut fractional: Vec<&str> = tempos.iter().copied().filter(|t| t.contains('.')).collect();
    fractional.sort_unstable();
    fractional.dedup();
    assert!(fractional.len() >= 3, "fractional tempos: {fractional:?}");

    // Positions near the origin and hundreds of bars in.
    let starts: Vec<u64> = matrix
        .iter()
        .map(|request| request.start_bar.to_u64().expect("a small bar"))
        .collect();
    assert!(starts.iter().any(|bar| *bar <= 2), "no near-origin start");
    assert!(
        starts.iter().any(|bar| *bar >= 300),
        "no start hundreds of bars in"
    );

    // Each of the four agreed meters: 4/4, 3/4, 6/8 grouped 3+3 with a
    // dotted-quarter tempo, and 7/8 grouped 2+2+3.
    let has_meter = |numerator: u64, denominator: u64, grouping: &[u64], dotted: bool| {
        matrix.iter().any(|request| {
            request.meter.numerator.to_u64() == Some(numerator)
                && request.meter.denominator.to_u64() == Some(denominator)
                && request
                    .beat_grouping
                    .iter()
                    .map(|part| part.to_u64())
                    .eq(grouping.iter().map(|part| Some(*part)))
                && request.tempo.dotted == dotted
                && (!dotted || request.tempo.note == "quarter")
        })
    };
    assert!(has_meter(4, 4, &[1, 1, 1, 1], false), "4/4");
    assert!(has_meter(3, 4, &[1, 1, 1], false), "3/4");
    assert!(
        has_meter(6, 8, &[3, 3], true),
        "6/8 grouped 3+3, dotted quarter"
    );
    assert!(has_meter(7, 8, &[2, 2, 3], false), "7/8 grouped 2+2+3");

    // Several groups of divisions, with and without frame rounding.
    let mut groups: Vec<Vec<u64>> = matrix
        .iter()
        .map(|request| {
            let mut group: Vec<u64> = request
                .divisions
                .iter()
                .map(|d| d.to_u64().expect("small"))
                .collect();
            group.sort_unstable();
            group.dedup();
            group
        })
        .collect();
    groups.sort();
    groups.dedup();
    assert!(groups.len() >= 5, "division groups: {groups:?}");
    assert!(
        matrix
            .iter()
            .any(|request| request.frame_rounding.is_none())
    );
    assert!(
        matrix
            .iter()
            .any(|request| request.frame_rounding.as_deref() == Some("nearest"))
    );

    // The worked examples and the seeded set are all there (BR3.2).
    assert_eq!(decoded_section("worked-examples").len(), 18);
    assert_eq!(decoded_section("seeded").len(), 400);
}

// ---- the three surfaces, line by line -------------------------------------------------------------

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_agrees_on_the_library_the_program_and_the_bridge() {
    let started = Instant::now();
    let lines = matrix_lines();
    assert_eq!(lines.len(), 821);

    // The bridge answers every line in one batch; its answers are files, read
    // one at a time below.
    let inputs: Vec<Vec<u8>> = lines
        .iter()
        .map(|line| line.text.clone().into_bytes())
        .collect();
    let node_started = Instant::now();
    let batch = run_node("matrix/lines", &inputs, true)
        .unwrap_or_else(|message| panic!("the compiled-bridge step could not run: {message}"));
    let node_time = node_started.elapsed();
    assert_eq!(batch.len(), 821);

    let mut problems: Vec<String> = Vec::new();
    let (mut library_time, mut program_time) = (Duration::ZERO, Duration::ZERO);
    let mut results = 0_usize;
    for (index, line) in lines.iter().enumerate() {
        let label = line.label();

        let at = Instant::now();
        let library = library_text(line.text.as_bytes());
        library_time += at.elapsed();
        if let Err(message) = check_kind(line, &library) {
            problems.push(message);
            continue;
        }
        results += usize::from(line.expects_result);

        let at = Instant::now();
        let program = run_program(line.text.as_bytes()).and_then(|run| run.outcome_line());
        program_time += at.elapsed();
        let program = match program {
            Ok(outcome) if outcome.on_stdout == line.expects_result => outcome.text,
            Ok(outcome) => {
                problems.push(format!(
                    "{label}: timetravel program: the outcome arrived on standard {}",
                    if outcome.on_stdout { "output" } else { "error" }
                ));
                continue;
            }
            Err(message) => {
                problems.push(format!("{label}: timetravel program: {message}"));
                continue;
            }
        };

        let bridge = match batch.answer(index) {
            Ok(text) => text,
            Err(message) => {
                problems.push(format!("{label}: compiled bridge: {message}"));
                continue;
            }
        };
        problems.extend(compare_line(&label, &library, &program, &bridge));
    }
    remove_node_scratch("matrix/lines");

    println!(
        "matrix: {} lines ({results} grid results, {} refused) on three surfaces in {}: \
         Node batch {}, library {}, real program {} (one process per request)",
        lines.len(),
        lines.len() - results,
        seconds(started.elapsed()),
        seconds(node_time),
        seconds(library_time),
        seconds(program_time),
    );
    if !problems.is_empty() {
        fail_with(&problems, "the matrix");
    }
    assert_eq!(
        results, 818,
        "every line but the three refused is a grid result"
    );
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_deliberately_refused_lines_are_limit_exceeded_on_positions_on_every_surface() {
    let refused: Vec<MatrixLine> = matrix_lines()
        .into_iter()
        .filter(|line| line.section == "deliberately-refused")
        .collect();
    assert_eq!(refused.len(), 3);

    let inputs: Vec<Vec<u8>> = refused
        .iter()
        .map(|line| line.text.clone().into_bytes())
        .collect();
    let batch = run_node("matrix/refused", &inputs, false)
        .unwrap_or_else(|message| panic!("the compiled-bridge step could not run: {message}"));
    for (index, line) in refused.iter().enumerate() {
        let label = line.label();
        for (surface, text) in [
            ("library", library_text(line.text.as_bytes())),
            (
                "timetravel program",
                run_program(line.text.as_bytes())
                    .and_then(|run| run.outcome_line())
                    .map(|outcome| {
                        assert!(
                            !outcome.on_stdout,
                            "{label}: an error arrives on standard error"
                        );
                        outcome.text
                    })
                    .unwrap_or_else(|message| panic!("{label}: {message}")),
            ),
            (
                "compiled bridge",
                batch
                    .answer(index)
                    .unwrap_or_else(|message| panic!("{label}: {message}")),
            ),
        ] {
            let Ok(Outcome::Error(error)) = decode_outcome(&text) else {
                panic!("{label}: the {surface} did not give an error: {text}");
            };
            assert_eq!(error.code, ErrorCode::LimitExceeded, "{label}: {surface}");
            let limit = error.limit.as_ref().expect("a named limit");
            assert_eq!(limit.name, "positions", "{label}: {surface}");
            assert_eq!(limit.value, "200000", "{label}: {surface}");
        }
    }
    remove_node_scratch("matrix/refused");
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_a_difference_is_reported_with_its_line_its_section_and_the_surface() {
    // Line 4 is bar 5 alone, in the worked examples. A surface that differs is
    // named, the one that agrees is not.
    let lines = matrix_lines();
    let line = &lines[3];
    assert_eq!(line.section, "worked-examples");
    let library = library_text(line.text.as_bytes());

    let mut bridge = library.clone().into_bytes();
    let offset = bridge.len() / 2;
    bridge[offset] = if bridge[offset] == b'7' { b'8' } else { b'7' };
    let bridge = String::from_utf8(bridge).expect("ASCII");

    let messages = compare_line(&line.label(), &library, &library, &bridge);
    assert_eq!(messages.len(), 1, "{messages:?}");
    let message = &messages[0];
    assert!(message.contains("line 4 (worked-examples)"), "{message}");
    assert!(message.contains("compiled bridge"), "{message}");
    assert!(
        message.contains(&format!("byte offset {offset}")),
        "{message}"
    );
    assert!(!message.contains("timetravel program"), "{message}");

    // Both differ: both are named. Neither differs: nothing is reported.
    let both = compare_line(&line.label(), &library, &bridge, &bridge);
    assert_eq!(both.len(), 2, "{both:?}");
    assert!(compare_line(&line.label(), &library, &library, &library).is_empty());
}

// ---- contract 0.2: the matrix against the frozen 0.1 baseline ----------------------------------------

/// One matrix line of `fixtures/compat/outcomes-0-1.tsv`: what the unchanged 0.1
/// build (commit 1e5d6a6) answered. The file is read here and never written.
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

/// The 821 `matrix/<n>` lines of the baseline, in order of `n`.
fn matrix_baseline() -> Vec<BaselineLine> {
    let path = workspace_root().join("fixtures/compat/outcomes-0-1.tsv");
    let content = fs::read_to_string(&path).expect("fixtures/compat/outcomes-0-1.tsv");
    let mut found: Vec<(usize, BaselineLine)> = Vec::new();
    for line in content.lines().filter(|line| !line.starts_with('#')) {
        let columns: Vec<&str> = line.split('\t').collect();
        let Some(number) = columns[0].strip_prefix("matrix/") else {
            continue;
        };
        let number: usize = number.parse().expect("a matrix line number");
        let kind = columns[1];
        assert!(
            matches!((kind, columns.len()), ("grid-result", 4) | ("error", 5)),
            "matrix/{number}: a baseline line of kind {kind:?}"
        );
        found.push((
            number,
            BaselineLine {
                kind: kind.to_owned(),
                length: columns[2].parse().expect("a byte length"),
                digest: columns[3].to_owned(),
                text: columns.get(4).map(|text| (*text).to_owned()),
            },
        ));
    }
    let numbers: Vec<usize> = found.iter().map(|(number, _)| *number).collect();
    assert_eq!(
        numbers,
        (1..=821).collect::<Vec<_>>(),
        "the baseline holds matrix/1 to matrix/821 in order"
    );
    found.into_iter().map(|(_, line)| line).collect()
}

/// How the matrix requests are sent.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    /// As written: version 0.1.
    AsWritten,
    /// The leading version rewritten to 0.2, `operation` omitted.
    OmittedAt0_2,
    /// The leading version rewritten to 0.2 and `"operation":"grid"` inserted
    /// right after the version member.
    GridAt0_2,
    /// The leading version rewritten to 0.3, `operation` omitted.
    OmittedAt0_3,
    /// The leading version rewritten to 0.3 and `"operation":"grid"` inserted
    /// right after the version member.
    GridAt0_3,
    /// The leading version rewritten to 0.4, `operation` omitted.
    OmittedAt0_4,
    /// The leading version rewritten to 0.4 and `"operation":"grid"` inserted
    /// right after the version member.
    GridAt0_4,
    /// The leading version rewritten to 0.5, `operation` omitted.
    OmittedAt0_5,
    /// The leading version rewritten to 0.5 and `"operation":"grid"` inserted
    /// right after the version member.
    GridAt0_5,
    /// The leading version rewritten to 0.6, `operation` omitted.
    OmittedAt0_6,
    /// The leading version rewritten to 0.6 and `"operation":"grid"` inserted
    /// right after the version member.
    GridAt0_6,
    /// The leading version rewritten to 0.7, `operation` omitted.
    OmittedAt0_7,
    /// The leading version rewritten to 0.7 and `"operation":"grid"` inserted
    /// right after the version member.
    GridAt0_7,
    /// As `OmittedAt0_7`, with `"changes":[]` added after the version member.
    OmittedChangesAt0_7,
    /// As `GridAt0_7`, with `"changes":[]` added after the operation member.
    GridChangesAt0_7,
}

const HEAD_0_1: &str = r#"{"version":"0.1","#;

impl Variant {
    /// The version the replayed answers carry; `None` as written (0.1).
    fn replayed_version(self) -> Option<&'static str> {
        match self {
            Self::AsWritten => None,
            Self::OmittedAt0_2 | Self::GridAt0_2 => Some("0.2"),
            Self::OmittedAt0_3 | Self::GridAt0_3 => Some("0.3"),
            Self::OmittedAt0_4 | Self::GridAt0_4 => Some("0.4"),
            Self::OmittedAt0_5 | Self::GridAt0_5 => Some("0.5"),
            Self::OmittedAt0_6 | Self::GridAt0_6 => Some("0.6"),
            Self::OmittedAt0_7
            | Self::GridAt0_7
            | Self::OmittedChangesAt0_7
            | Self::GridChangesAt0_7 => Some("0.7"),
        }
    }

    fn request(self, line: &MatrixLine) -> Vec<u8> {
        let tail = line.text.strip_prefix(HEAD_0_1).unwrap_or_else(|| {
            panic!(
                "{}: a request that does not start with {HEAD_0_1}",
                line.label()
            )
        });
        match self {
            Self::AsWritten => line.text.clone(),
            Self::OmittedAt0_2 => format!(r#"{{"version":"0.2",{tail}"#),
            Self::GridAt0_2 => format!(r#"{{"version":"0.2","operation":"grid",{tail}"#),
            Self::OmittedAt0_3 => format!(r#"{{"version":"0.3",{tail}"#),
            Self::GridAt0_3 => format!(r#"{{"version":"0.3","operation":"grid",{tail}"#),
            Self::OmittedAt0_4 => format!(r#"{{"version":"0.4",{tail}"#),
            Self::GridAt0_4 => format!(r#"{{"version":"0.4","operation":"grid",{tail}"#),
            Self::OmittedAt0_5 => format!(r#"{{"version":"0.5",{tail}"#),
            Self::GridAt0_5 => format!(r#"{{"version":"0.5","operation":"grid",{tail}"#),
            Self::OmittedAt0_6 => format!(r#"{{"version":"0.6",{tail}"#),
            Self::GridAt0_6 => format!(r#"{{"version":"0.6","operation":"grid",{tail}"#),
            Self::OmittedAt0_7 => format!(r#"{{"version":"0.7",{tail}"#),
            Self::GridAt0_7 => format!(r#"{{"version":"0.7","operation":"grid",{tail}"#),
            Self::OmittedChangesAt0_7 => format!(r#"{{"version":"0.7","changes":[],{tail}"#),
            Self::GridChangesAt0_7 => {
                format!(r#"{{"version":"0.7","operation":"grid","changes":[],{tail}"#)
            }
        }
        .into_bytes()
    }
}

/// Requires `text` to be the baseline's answer to `line`: the exact text for an
/// error, the byte length and the SHA-256 for a result. For a replay under 0.2,
/// 0.3 or 0.4 the leading `"version"` of the answer is first written back to `0.1`
/// in place (the same length, no second copy of a large answer), and the answer
/// must carry the replayed version to begin with: every matrix request is
/// version 0.1 and each error the matrix has is found after the version was
/// identified.
fn matches_baseline(
    line: &MatrixLine,
    baseline: &BaselineLine,
    text: String,
    variant: Variant,
    surface: &str,
) -> Result<(), String> {
    let label = line.label();
    let mut bytes = text.into_bytes();
    if let Some(replayed) = variant.replayed_version() {
        let marker = format!(r#""version":"{replayed}""#).into_bytes();
        let head = &bytes[..bytes.len().min(64)];
        let at = head
            .windows(marker.len())
            .position(|window| window == marker.as_slice())
            .ok_or_else(|| {
                format!(
                    "{label}: {surface}: the answer does not carry version {replayed} at its start: {}",
                    String::from_utf8_lossy(head)
                )
            })?;
        bytes[at + marker.len() - 4..at + marker.len() - 1].copy_from_slice(b"0.1");
    }
    let text = String::from_utf8(bytes).map_err(|_| format!("{label}: {surface}: not UTF-8"))?;
    match baseline.kind.as_str() {
        "error" => {
            let expected = baseline
                .text
                .as_deref()
                .expect("an error line holds its text");
            if let Some(message) = describe_difference(&label, surface, expected, &text) {
                return Err(format!("the baseline error differs: {message}"));
            }
            Ok(())
        }
        _ if text.len() != baseline.length => Err(format!(
            "{label}: {surface}: {} bytes, the baseline has {}",
            text.len(),
            baseline.length
        )),
        _ if sha256_hex(text.as_bytes()) != baseline.digest => Err(format!(
            "{label}: {surface}: the SHA-256 differs from the baseline"
        )),
        _ => Ok(()),
    }
}

/// The 821 requests, sent as `variant` to the library (the dispatcher), the real
/// program and the compiled bridge, each answer compared with its baseline line.
/// Never more than one large answer is held at a time: the bridge's answers are
/// files read one by one, and each surface's text is dropped after its check.
fn matrix_against_baseline(folder: &str, variant: Variant) {
    let started = Instant::now();
    let lines = matrix_lines();
    assert_eq!(lines.len(), 821);
    let baseline = matrix_baseline();

    // The matrix has no error found before the version was identified (the
    // request cap, empty or non-UTF-8 input, not JSON, nesting depth, a
    // duplicate key, a non-object, the version's own faults): all 821 requests
    // start with the version 0.1, and the only errors in the baseline are the
    // three refusals for size, found after it. So every replayed answer carries
    // the replayed version (0.2, 0.3 or 0.4).
    for (line, base) in lines.iter().zip(&baseline) {
        assert!(line.text.starts_with(HEAD_0_1), "{}", line.label());
        let refused = base.text.as_deref().is_some_and(|text| {
            text.contains(r#""code":"limit-exceeded""#)
                && text.contains(r#""limit":{"name":"positions""#)
        });
        assert_eq!(
            base.kind == "error",
            refused,
            "{}: a baseline error that is not the refusal for size",
            line.label()
        );
        assert_eq!(
            base.kind == "grid-result",
            line.expects_result,
            "{}: the baseline kind against the manifest",
            line.label()
        );
    }

    let inputs: Vec<Vec<u8>> = lines.iter().map(|line| variant.request(line)).collect();
    let node_started = Instant::now();
    let batch = run_node(folder, &inputs, true)
        .unwrap_or_else(|message| panic!("the compiled-bridge step could not run: {message}"));
    let node_time = node_started.elapsed();
    assert_eq!(batch.len(), 821);

    let mut problems: Vec<String> = Vec::new();
    let (mut library_time, mut program_time) = (Duration::ZERO, Duration::ZERO);
    for (index, (line, base)) in lines.iter().zip(&baseline).enumerate() {
        let input = &inputs[index];

        let at = Instant::now();
        let library = library_text(input);
        library_time += at.elapsed();
        if let Err(message) = matches_baseline(line, base, library, variant, "library") {
            problems.push(message);
        }

        let at = Instant::now();
        let program = run_program(input).and_then(|run| run.outcome_line());
        program_time += at.elapsed();
        match program {
            Ok(outcome) if outcome.on_stdout == line.expects_result => {
                if let Err(message) =
                    matches_baseline(line, base, outcome.text, variant, "timetravel program")
                {
                    problems.push(message);
                }
            }
            Ok(outcome) => problems.push(format!(
                "{}: timetravel program: the outcome arrived on standard {}",
                line.label(),
                if outcome.on_stdout { "output" } else { "error" }
            )),
            Err(message) => {
                problems.push(format!("{}: timetravel program: {message}", line.label()))
            }
        }

        match batch.answer(index) {
            Ok(text) => {
                if let Err(message) = matches_baseline(line, base, text, variant, "compiled bridge")
                {
                    problems.push(message);
                }
            }
            Err(message) => problems.push(format!("{}: compiled bridge: {message}", line.label())),
        }
    }
    remove_node_scratch(folder);

    println!(
        "matrix against the 0.1 baseline ({}): 821 lines on three surfaces in {}: \
         Node batch {}, library {}, real program {} (one process per request)",
        match variant {
            Variant::AsWritten => "as written, version 0.1",
            Variant::OmittedAt0_2 => "version 0.2, operation omitted",
            Variant::GridAt0_2 => "version 0.2, operation grid",
            Variant::OmittedAt0_3 => "version 0.3, operation omitted",
            Variant::GridAt0_3 => "version 0.3, operation grid",
            Variant::OmittedAt0_4 => "version 0.4, operation omitted",
            Variant::GridAt0_4 => "version 0.4, operation grid",
            Variant::OmittedAt0_5 => "version 0.5, operation omitted",
            Variant::GridAt0_5 => "version 0.5, operation grid",
            Variant::OmittedAt0_6 => "version 0.6, operation omitted",
            Variant::GridAt0_6 => "version 0.6, operation grid",
            Variant::OmittedAt0_7 => "version 0.7, operation omitted",
            Variant::GridAt0_7 => "version 0.7, operation grid",
            Variant::OmittedChangesAt0_7 => "version 0.7, operation omitted, changes []",
            Variant::GridChangesAt0_7 => "version 0.7, operation grid, changes []",
        },
        seconds(started.elapsed()),
        seconds(node_time),
        seconds(library_time),
        seconds(program_time),
    );
    if !problems.is_empty() {
        fail_with(&problems, "the matrix against the baseline");
    }
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_equals_its_0_1_baseline_on_the_library_the_program_and_the_bridge() {
    matrix_against_baseline("matrix/baseline", Variant::AsWritten);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_2_with_operation_omitted_equals_the_baseline_but_the_version()
{
    matrix_against_baseline("matrix/replay-omitted", Variant::OmittedAt0_2);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_2_with_operation_grid_equals_the_baseline_but_the_version() {
    matrix_against_baseline("matrix/replay-grid", Variant::GridAt0_2);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_3_with_operation_omitted_equals_the_baseline_but_the_version()
{
    matrix_against_baseline("matrix/replay-0-3-omitted", Variant::OmittedAt0_3);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_3_with_operation_grid_equals_the_baseline_but_the_version() {
    matrix_against_baseline("matrix/replay-0-3-grid", Variant::GridAt0_3);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_4_with_operation_omitted_equals_the_baseline_but_the_version()
{
    matrix_against_baseline("matrix/replay-0-4-omitted", Variant::OmittedAt0_4);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_4_with_operation_grid_equals_the_baseline_but_the_version() {
    matrix_against_baseline("matrix/replay-0-4-grid", Variant::GridAt0_4);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_5_with_operation_omitted_equals_the_baseline_but_the_version()
{
    matrix_against_baseline("matrix/replay-0-5-omitted", Variant::OmittedAt0_5);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_5_with_operation_grid_equals_the_baseline_but_the_version() {
    matrix_against_baseline("matrix/replay-0-5-grid", Variant::GridAt0_5);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_6_with_operation_omitted_equals_the_baseline_but_the_version()
{
    matrix_against_baseline("matrix/replay-0-6-omitted", Variant::OmittedAt0_6);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_6_with_operation_grid_equals_the_baseline_but_the_version() {
    matrix_against_baseline("matrix/replay-0-6-grid", Variant::GridAt0_6);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_7_with_operation_omitted_equals_the_baseline_but_the_version()
{
    matrix_against_baseline("matrix/replay-0-7-omitted", Variant::OmittedAt0_7);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_7_with_operation_grid_equals_the_baseline_but_the_version() {
    matrix_against_baseline("matrix/replay-0-7-grid", Variant::GridAt0_7);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_7_with_operation_omitted_and_empty_changes_equals_the_baseline_but_the_version()
 {
    matrix_against_baseline(
        "matrix/replay-0-7-omitted-changes",
        Variant::OmittedChangesAt0_7,
    );
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_every_line_replayed_under_0_7_with_operation_grid_and_empty_changes_equals_the_baseline_but_the_version()
 {
    matrix_against_baseline("matrix/replay-0-7-grid-changes", Variant::GridChangesAt0_7);
}

// ---- contract 0.4: the new operations against an independent model --------------------------------------

/// The seed of the seeded 0.4 requests (SplitMix64).
const SEED_0_4: u64 = 0x0004_2026_1208_0010;

/// One request and the response the model expects.
struct ModelCase {
    label: String,
    request: String,
    expected: String,
}

/// A difference between a surface's text and the model's, reported with the first
/// differing offset and a short window of both (never a whole result).
fn difference_from_the_model(
    label: &str,
    surface: &str,
    expected: &str,
    text: &str,
) -> Option<String> {
    describe_difference(label, surface, expected, text).map(|message| {
        message
            .replace("from the library", "from the reference model")
            .replace("(library ", "(reference model ")
            .replace("  library:", "  reference model:")
    })
}

/// Sends each case to the library, the real program and the compiled bridge, and
/// compares each surface's text with the model's, byte for byte. A result arrives on
/// standard output and an error on standard error. Returns every problem found.
/// The cases are checked one at a time, so no more than one large answer per surface
/// is held; the compiled bridge's answers are files when `to_files`.
fn against_the_model(folder: &str, cases: &[ModelCase], to_files: bool) -> Vec<String> {
    let inputs: Vec<Vec<u8>> = cases
        .iter()
        .map(|case| case.request.clone().into_bytes())
        .collect();
    let batch = run_node(folder, &inputs, to_files)
        .unwrap_or_else(|message| panic!("the compiled-bridge step could not run: {message}"));
    assert_eq!(batch.len(), cases.len(), "Node answered every case");

    let mut problems: Vec<String> = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let is_error = case.expected.starts_with(r#"{"kind":"error""#);

        let library = library_text(&inputs[index]);
        problems.extend(difference_from_the_model(
            &case.label,
            "library",
            &case.expected,
            &library,
        ));
        drop(library);

        match run_program(&inputs[index]).and_then(|run| run.outcome_line()) {
            Ok(outcome) => {
                if outcome.on_stdout == is_error {
                    problems.push(format!(
                        "{}: timetravel program: the outcome arrived on standard {}",
                        case.label,
                        if outcome.on_stdout { "output" } else { "error" }
                    ));
                }
                problems.extend(difference_from_the_model(
                    &case.label,
                    "timetravel program",
                    &case.expected,
                    &outcome.text,
                ));
            }
            Err(message) => problems.push(format!("{}: timetravel program: {message}", case.label)),
        }

        match batch.answer(index) {
            Ok(text) => problems.extend(difference_from_the_model(
                &case.label,
                "compiled bridge",
                &case.expected,
                &text,
            )),
            Err(message) => problems.push(format!("{}: compiled bridge: {message}", case.label)),
        }
    }
    remove_node_scratch(folder);
    problems
}

fn model_cases(seeded: Vec<model_0_4::SeededCase>) -> Vec<ModelCase> {
    seeded
        .into_iter()
        .map(|case| ModelCase {
            label: case.label,
            request: case.request,
            expected: case.expected,
        })
        .collect()
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_seeded_0_4_requests_equal_the_model_on_the_library_the_program_and_the_bridge() {
    let started = Instant::now();
    let cases = model_cases(model_0_4::seeded_cases(SEED_0_4));

    // The set is deterministic, and it covers what it is for.
    let again = model_0_4::seeded_cases(SEED_0_4);
    assert_eq!(
        cases.iter().map(|case| &case.request).collect::<Vec<_>>(),
        again.iter().map(|case| &case.request).collect::<Vec<_>>(),
        "the same seed gives the same requests"
    );
    let count = |prefix: &str| {
        cases
            .iter()
            .filter(|case| case.label.starts_with(prefix))
            .count()
    };
    assert_eq!(count("seeded/window/"), 60);
    assert_eq!(count("seeded/count/"), 60);
    assert_eq!(count("seeded/terminal/window/"), 4 * 2 * 3);
    assert_eq!(count("seeded/terminal/count/"), 4 * 2 * 3);
    assert_eq!(count("seeded/phase/"), 40);
    assert_eq!(count("seeded/unphase/"), 40);
    assert!(count("seeded/coincidence/") >= 20, "coincidence requests");
    assert!(count("seeded/long/count/") == 12, "long count windows");
    let kinds = |kind: &str| {
        cases
            .iter()
            .filter(|case| case.expected.starts_with(&format!(r#"{{"kind":"{kind}""#)))
            .count()
    };
    for kind in [
        "window-result",
        "count-result",
        "phase-result",
        "unphase-result",
        "coincidence-result",
        "error",
    ] {
        assert!(kinds(kind) > 0, "the set holds a {kind}");
    }
    // And the facets of the contract a model comparison should reach.
    let holds = |label_prefix: &str, text: &str| {
        cases
            .iter()
            .any(|case| case.label.starts_with(label_prefix) && case.expected.contains(text))
    };
    for (what, prefix, text) in [
        (
            "positions in a window",
            "seeded/window/",
            r#""positions":[{"#,
        ),
        ("an empty window", "seeded/window/", r#""positions":[]"#),
        (
            "a window with nearestFrame",
            "seeded/window/",
            r#""nearestFrame""#,
        ),
        (
            "an unavailable span in a window",
            "seeded/window/",
            r#""unavailableSpans":[{"#,
        ),
        (
            "an unavailable span in a count",
            "seeded/count/",
            r#""unavailableSpans":[{"#,
        ),
        ("a count of zero", "seeded/count/", r#""count":"0""#),
        ("a long count", "seeded/long/count/", r#""count":""#),
        (
            "the refusal for size",
            "seeded/long/window/",
            r#""name":"positions""#,
        ),
        ("a negative cycle", "seeded/phase/", r#""cycle":"-"#),
        ("a phase summary", "seeded/phase/", r#""cycleFrames""#),
        (
            "a phase without a summary",
            "seeded/phase/",
            r#""kind":"phase-result","version":"0.4","points""#,
        ),
        ("an unphase summary", "seeded/unphase/", r#""loopFrames""#),
        (
            "an unphase with divisions",
            "seeded/unphase/",
            r#""divisions":[1"#,
        ),
        (
            "a coincidence period in spans",
            "seeded/coincidence/",
            r#""periodSpans""#,
        ),
        (
            "a coincidence period in frames",
            "seeded/coincidence/",
            r#""periodFrames""#,
        ),
        (
            "a coincidence with no point",
            "seeded/coincidence/",
            r#""points":[]"#,
        ),
        (
            "a coincidence with points",
            "seeded/coincidence/",
            r#""points":[{"#,
        ),
    ] {
        assert!(holds(prefix, text), "the seeded set holds {what}");
    }
    // Every terminal window one frame beyond the endpoint is the refusal, and every
    // one that ends at it is a result.
    for case in cases
        .iter()
        .filter(|case| case.label.starts_with("seeded/terminal/"))
    {
        let beyond = case.label.ends_with("..1");
        assert_eq!(
            case.expected.starts_with(r#"{"kind":"error""#),
            beyond,
            "{}",
            case.label
        );
    }
    let distinct: std::collections::BTreeSet<&String> =
        cases.iter().map(|case| &case.request).collect();
    assert_eq!(distinct.len(), cases.len(), "distinct requests");

    let problems = against_the_model("matrix/seeded-0-4", &cases, false);
    println!(
        "seeded 0.4 matrix: {} requests ({} window, {} count, {} phase, {} unphase, {} coincidence) \
         against the model on three surfaces in {}",
        cases.len(),
        count("seeded/window/") + count("seeded/terminal/window/"),
        count("seeded/count/") + count("seeded/terminal/count/") + count("seeded/long/count/"),
        count("seeded/phase/"),
        count("seeded/unphase/"),
        count("seeded/coincidence/"),
        seconds(started.elapsed()),
    );
    if !problems.is_empty() {
        fail_with(&problems, "the seeded 0.4 matrix against the model");
    }
}

/// The seed of the seeded 0.5 requests over ratio tempos (SplitMix64).
const SEED_0_5: u64 = 0x0005_2026_1208_0010;

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_seeded_0_5_ratio_requests_equal_the_model_on_the_library_the_program_and_the_bridge()
{
    let started = Instant::now();
    let cases = model_cases(model_0_4::seeded_ratio_cases(SEED_0_5));

    let again = model_0_4::seeded_ratio_cases(SEED_0_5);
    assert_eq!(
        cases.iter().map(|case| &case.request).collect::<Vec<_>>(),
        again.iter().map(|case| &case.request).collect::<Vec<_>>(),
        "the same seed gives the same requests"
    );
    let count = |prefix: &str| {
        cases
            .iter()
            .filter(|case| case.label.starts_with(prefix))
            .count()
    };
    assert_eq!(count("ratio-seeded/window/"), 60);
    assert_eq!(count("ratio-seeded/count/"), 60);
    assert_eq!(count("ratio-seeded/phase/"), 40);
    assert_eq!(count("ratio-seeded/unphase/"), 40);
    // Every request writes a ratio tempo at 0.5 and every answer names 0.5.
    for case in &cases {
        assert!(
            case.request.starts_with(r#"{"version":"0.5","#),
            "{}",
            case.label
        );
        assert!(case.request.contains('/'), "{}", case.label);
        assert!(
            !case.expected.contains(r#""version":"0.4""#),
            "{}",
            case.label
        );
    }
    for kind in [
        "window-result",
        "count-result",
        "phase-result",
        "unphase-result",
        "coincidence-result",
    ] {
        assert!(
            cases
                .iter()
                .any(|case| case.expected.starts_with(&format!(r#"{{"kind":"{kind}""#))),
            "the set holds a {kind}"
        );
    }
    let distinct: std::collections::BTreeSet<&String> =
        cases.iter().map(|case| &case.request).collect();
    assert_eq!(distinct.len(), cases.len(), "distinct requests");

    let problems = against_the_model("matrix/seeded-0-5", &cases, false);
    println!(
        "seeded 0.5 matrix: {} ratio-tempo requests against the model on three surfaces in {}",
        cases.len(),
        seconds(started.elapsed()),
    );
    if !problems.is_empty() {
        fail_with(&problems, "the seeded 0.5 matrix against the model");
    }
}

/// The `window` request of TA, division 6, over `[0, end)`.
fn division_6_window(end: i128) -> model_0_4::WindowQuery {
    model_0_4::WindowQuery {
        first: 0,
        end,
        divisions: vec![6],
        assign: None,
        frame_rounding: false,
    }
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_200000_position_window_equals_the_model_and_one_more_is_refused_on_every_surface() {
    // WI5b (run time, not stored): TA, division 6, frames [0, 800,000,000). Division 6
    // puts a tick every 4,000 frames, so the window holds exactly the 200,000 ticks at
    // frames 0, 4,000 ... 799,996,000, the most a window may hold. One frame more
    // ([0, 800,000,001)) takes in the tick at 800,000,000, the 200,001st: it is refused
    // with `positions`, though `count` answers it.
    let started = Instant::now();
    let tl = &model_0_4::TA;
    let at_the_limit = division_6_window(800_000_000);
    let one_more = division_6_window(800_000_001);
    let (window_at_the_limit, count_at_the_limit) =
        model_0_4::window_and_count_texts(tl, &at_the_limit);
    let (window_one_more, count_one_more) = model_0_4::window_and_count_texts(tl, &one_more);

    // What the model says, before any surface is asked.
    assert!(
        window_at_the_limit.starts_with(r#"{"kind":"window-result","version":"0.4","#),
        "the window at the limit is a result"
    );
    assert!(count_at_the_limit.contains(r#""count":"200000""#));
    assert_eq!(window_one_more, model_0_4::ERROR_OVER_THE_POSITIONS_LIMIT);
    assert!(count_one_more.contains(r#""count":"200001""#));
    // The contract's section 6.1 gives 51,381,005 bytes for this window ("computed"). The
    // model's text, which the three surfaces are compared with below, is 51,381,004
    // bytes: one byte fewer. That is a finding about the contract's computed figure,
    // reported and not edited away here, so the size is printed and not asserted.
    println!(
        "WI5b: the model's window of 200,000 positions is {} bytes (the contract's computed figure: 51,381,005)",
        window_at_the_limit.len()
    );

    let cases = [
        ModelCase {
            label: "WI5b window [0, 800,000,000)".to_owned(),
            request: model_0_4::window_request(tl, "window", &at_the_limit),
            expected: window_at_the_limit,
        },
        ModelCase {
            label: "WI5b window [0, 800,000,001)".to_owned(),
            request: model_0_4::window_request(tl, "window", &one_more),
            expected: window_one_more,
        },
        ModelCase {
            label: "WI5b count [0, 800,000,000)".to_owned(),
            request: model_0_4::window_request(tl, "count", &at_the_limit),
            expected: count_at_the_limit,
        },
        ModelCase {
            label: "WI5b count [0, 800,000,001)".to_owned(),
            request: model_0_4::window_request(tl, "count", &one_more),
            expected: count_one_more,
        },
    ];
    let problems = against_the_model("matrix/wi5b", &cases, true);
    println!(
        "WI5b: the 200,000-position window and the request one position beyond it, on three surfaces, in {}",
        seconds(started.elapsed())
    );
    if !problems.is_empty() {
        fail_with(&problems, "the 200,000-position window against the model");
    }
}

/// The positions of a `window-result` text.
fn positions_of(text: &str, label: &str) -> Vec<timetravel_contract::Position> {
    match decode_answer(text) {
        Ok(AnswerOutcome::Answer(Answer::Window(result))) => result.positions,
        other => panic!("{label}: a window result was expected, got {other:?}"),
    }
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_8_and_32_bar_windows_equal_the_model_and_their_counts_on_every_surface() {
    // WS1 (run time, not stored): TA, divisions 5 and 6, [0, 768,000) (8 bars) and
    // [0, 3,072,000) (32 bars): 40 distinct ticks a bar (the tick at each span start is
    // shared by the two divisions and counted once), so 320 and 1,280 positions, with
    // `count` equal to each. The 32-bar window is four consecutive 8-bar windows,
    // position for position.
    let tl = &model_0_4::TA;
    let query = |first: i128, end: i128| model_0_4::WindowQuery {
        first,
        end,
        divisions: vec![5, 6],
        assign: None,
        frame_rounding: false,
    };
    let eight = query(0, 768_000);
    let thirty_two = query(0, 3_072_000);
    let blocks: Vec<model_0_4::WindowQuery> = (0..4)
        .map(|block| query(block * 768_000, (block + 1) * 768_000))
        .collect();

    let mut cases = Vec::new();
    let mut add = |label: &str, operation: &str, query: &model_0_4::WindowQuery| {
        let expected = if operation == "window" {
            model_0_4::window_text(tl, query)
        } else {
            model_0_4::count_text(tl, query)
        };
        cases.push(ModelCase {
            label: format!("WS1 {operation} {label}"),
            request: model_0_4::window_request(tl, operation, query),
            expected,
        });
    };
    for operation in ["window", "count"] {
        add("8 bars", operation, &eight);
        add("32 bars", operation, &thirty_two);
    }
    for (number, block) in blocks.iter().enumerate() {
        add(&format!("block {}", number + 1), "window", block);
    }

    // The model's own numbers, against the contract's.
    let expected_of = |label: &str| {
        cases
            .iter()
            .find(|case| case.label == label)
            .unwrap_or_else(|| panic!("no case {label}"))
            .expected
            .clone()
    };
    assert!(expected_of("WS1 count 8 bars").contains(r#""count":"320""#));
    assert!(expected_of("WS1 count 32 bars").contains(r#""count":"1280""#));
    let window_8 = expected_of("WS1 window 8 bars");
    let window_32 = expected_of("WS1 window 32 bars");
    println!(
        "WS1: the model's 8-bar window is {} bytes, the 32-bar window {} bytes",
        window_8.len(),
        window_32.len()
    );
    assert_eq!(
        window_8.len(),
        78_660,
        "the contract's size of the 8-bar window"
    );
    assert_eq!(
        window_32.len(),
        317_893,
        "the contract's size of the 32-bar window"
    );

    let problems = against_the_model("matrix/ws1", &cases, false);
    if !problems.is_empty() {
        fail_with(&problems, "the 8- and 32-bar windows against the model");
    }

    // Each window's positions are as many as its count says, and the four 8-bar
    // blocks, joined, are the 32-bar window (the surfaces equal the model, checked
    // above; here the library's decoded positions are compared with each other).
    let library_positions = |label: &str| {
        let case = cases
            .iter()
            .find(|case| case.label == label)
            .unwrap_or_else(|| panic!("no case {label}"));
        positions_of(&library_text(case.request.as_bytes()), label)
    };
    assert_eq!(library_positions("WS1 window 8 bars").len(), 320);
    let joined: Vec<timetravel_contract::Position> = (1..=4)
        .flat_map(|block| library_positions(&format!("WS1 window block {block}")))
        .collect();
    let whole = library_positions("WS1 window 32 bars");
    assert_eq!(whole.len(), 1280);
    assert_eq!(joined, whole, "four 8-bar windows are the 32-bar window");
}

// ---- LD-3: the largest division that is available and emitted at a ratio tempo ------------------------

/// The request of LD-3: tempo 6199999999/1000000 dotted thirty-second, 31/32 as [31],
/// 1,000,000 Hz, bar 1, division 199,999.
const REQUEST_LD3: &str = r#"{"version":"0.5","tempo":{"value":"6199999999/1000000","note":"thirty-second","dotted":true},"meter":{"numerator":31,"denominator":32},"beatGrouping":[31],"sampleRate":1000000,"startBar":1,"barCount":1,"divisions":[199999]}"#;

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_ld3_all_199999_positions_equal_the_model_on_the_library_and_the_program() {
    // The response is about 64.7 MB. It is compared on the library and the real
    // program; the compiled bridge is not asked (about 250 MiB of linear memory).
    let started = Instant::now();
    let label = "LD-3";
    assert!(REQUEST_LD3.contains(model_0_4::TLD.json));
    let library = library_text(REQUEST_LD3.as_bytes());
    let program = run_program(REQUEST_LD3.as_bytes())
        .and_then(|run| run.outcome_line())
        .unwrap_or_else(|message| panic!("{label}: timetravel program: {message}"));
    assert!(
        program.on_stdout,
        "{label}: a result arrives on standard output"
    );
    assert!(
        library == program.text,
        "{label}: the library and the program differ"
    );
    drop(program);

    // The model's positions: every tick of bar 1 at division 199,999, none unavailable
    // (the step is 1.000005 frames).
    let tl = &model_0_4::TLD;
    let ticks = model_0_4::ticks_in(tl, &[199_999], model_0_4::Q::zero(), tl.bar());
    assert_eq!(
        ticks.len(),
        199_999,
        "{label}: the positions the model emits"
    );
    let expected: Vec<String> = ticks
        .iter()
        .map(|tick| {
            model_0_4::position_json(
                tl,
                tl.time(tick.bar, tick.span, tick.fraction),
                &[199_999],
                false,
            )
        })
        .collect();
    let opening = r#""positions":["#;
    let closing = r#"],"unavailableSpans":[]}"#;
    let start = library.find(opening).expect("a positions member") + opening.len();
    assert!(library.ends_with(closing), "{label}: no unavailable span");
    let body = &library[start..library.len() - closing.len()];
    assert!(
        body == expected.join(","),
        "{label}: the positions differ from the model"
    );
    println!(
        "LD-3: {} bytes, 199,999 positions equal the model on two surfaces in {}",
        library.len(),
        seconds(started.elapsed())
    );
}

// ---- divisions 24,000 and 24,001 (the CLI half of the split check) ----------------------------------

/// The committed request file, exactly: 120 quarter-note BPM, 4/4, 48 kHz, one
/// bar from bar 1, divisions 24,000 and 24,001. The engine half
/// (`model_agrees_on_divisions_24000_and_24001`) asserts the same content, so one
/// half cannot drift to another request (NFR10.11).
const REQUEST_24000: &str = "{\"version\":\"0.1\",\"tempo\":{\"value\":\"120\",\"note\":\"quarter\"},\"meter\":{\"numerator\":4,\"denominator\":4},\"beatGrouping\":[1,1,1,1],\"sampleRate\":48000,\"startBar\":1,\"barCount\":1,\"divisions\":[24000,24001]}\n";

fn request_24000() -> String {
    fs::read_to_string(matrix_folder().join("divisions-24000-24001.json"))
        .expect("fixtures/matrix/divisions-24000-24001.json")
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_the_24000_request_file_holds_the_agreed_request() {
    let text = request_24000();
    assert_eq!(text, REQUEST_24000);
    let request = decode_request(text.as_bytes()).expect("a request");
    assert_eq!(request.tempo.value, "120");
    assert_eq!(request.tempo.note, "quarter");
    assert!(!request.tempo.dotted);
    assert_eq!(request.meter.numerator.to_u64(), Some(4));
    assert_eq!(request.meter.denominator.to_u64(), Some(4));
    assert_eq!(request.sample_rate.to_u64(), Some(48_000));
    assert_eq!(request.start_bar.to_u64(), Some(1));
    assert_eq!(request.bar_count.to_u64(), Some(1));
    let divisions: Vec<Option<u64>> = request.divisions.iter().map(|d| d.to_u64()).collect();
    assert_eq!(divisions, [Some(24_000), Some(24_001)]);
    assert_eq!(request.frame_rounding, None);
}

#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-cli --test matrix --locked -- --ignored`"]
fn matrix_divisions_24000_and_24001_agree_between_the_library_the_program_and_the_bridge() {
    let started = Instant::now();
    let text = request_24000();
    assert_eq!(text, REQUEST_24000, "the request file changed");
    let label = "divisions 24,000 and 24,001";

    let library = library_text(text.as_bytes());
    let program = run_program(text.as_bytes())
        .and_then(|run| run.outcome_line())
        .unwrap_or_else(|message| panic!("{label}: timetravel program: {message}"));
    assert!(
        program.on_stdout,
        "{label}: a result arrives on standard output"
    );
    let batch = run_node("matrix/divisions", &[text.clone().into_bytes()], true)
        .unwrap_or_else(|message| panic!("the compiled-bridge step could not run: {message}"));
    let bridge = batch
        .answer(0)
        .unwrap_or_else(|message| panic!("{label}: compiled bridge: {message}"));

    let problems = compare_line(label, &library, &program.text, &bridge);
    remove_node_scratch("matrix/divisions");
    if !problems.is_empty() {
        fail_with(&problems, label);
    }

    // The result is the one the owner described: division 24,000 is eligible (a
    // step of exactly one frame), division 24,001 is a step shorter than one
    // frame, so it is unavailable in each of the four spans.
    let Ok(Outcome::GridResult(result)) = decode_outcome(&library) else {
        panic!("{label}: the library did not give a grid result");
    };
    assert_eq!(result.positions.len(), 96_000, "4 spans x 24,000 steps");
    assert_eq!(result.unavailable_spans.len(), 4);
    for (index, span) in result.unavailable_spans.iter().enumerate() {
        assert_eq!(span.division, 24_001, "span entry {index}");
        assert_eq!(span.span, u64::try_from(index + 1).expect("small"));
        assert_eq!(span.reason, "step-shorter-than-one-frame");
        assert_eq!(span.frames_per_step.numerator, "24000");
        assert_eq!(span.frames_per_step.denominator, "24001");
    }
    println!(
        "divisions 24,000 and 24,001: {} bytes agree on three surfaces in {}",
        library.len(),
        seconds(started.elapsed())
    );
}
