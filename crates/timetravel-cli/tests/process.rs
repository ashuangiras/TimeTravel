//! The real `timetravel` program as a process (BR1.1, BR2.4; NFR10.1, NFR10.8,
//! NFR10.9).
//!
//! Two things only a real process can show:
//!
//! * an argument is refused at once, **while standard input stays open and
//!   delivers nothing** (the pipe is kept open by the test, never closed first);
//! * a closed standard output ends the run as one internal failure, exit 1.
//!
//! A program that fails to end must not hang `scripts/check.sh`: every wait is
//! bounded, by polling `try_wait`, and a child that outlives its bound is killed
//! and reaped before the test fails.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use timetravel_contract::fixtures::{
    RawInput, parse_grid_fixture, parse_operation_example, parse_raw_input_case,
};
use timetravel_contract::{
    AnswerOutcome, ContractError, ErrorCode, Outcome, decode_outcome, encode_answer, encode_error,
    encode_outcome, limits,
};
use timetravel_engine::api::answer_encoded;

// The bounded wait, the process runner, the Node runner and the difference
// reporter are shared with the cross-surface tests.
mod support;
use support::{
    ProcessRun, describe_difference, kill_and_reap, library_text, line_label, run_bounded,
    wait_bounded,
};

/// How long a test waits for the program to end.
const WAIT_BOUND: Duration = Duration::from_secs(10);

// ---- the bounded wait ---------------------------------------------------------

/// The program's exit status, or a failure after the child was killed.
fn finish(child: &mut Child, what: &str) -> ExitStatus {
    wait_bounded(child, WAIT_BOUND)
        .unwrap_or_else(|| panic!("{what}: the program did not end within {WAIT_BOUND:?}"))
}

// ---- the program ----------------------------------------------------------------

fn spawn(arguments: &[OsString]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_timetravel"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the timetravel program starts")
}

fn read_all(stream: &mut impl Read) -> String {
    let mut text = String::new();
    stream
        .read_to_string(&mut text)
        .expect("text on a finished program's stream");
    text
}

/// The one error line of standard error, decoded.
fn one_error_line(stderr: &str) -> ContractError {
    let line = stderr
        .strip_suffix('\n')
        .unwrap_or_else(|| panic!("not newline-terminated: {stderr:?}"));
    assert!(!line.contains('\n'), "more than one line: {stderr:?}");
    let Ok(Outcome::Error(error)) = decode_outcome(line) else {
        panic!("not an error document: {line}");
    };
    error
}

// ---- an argument ends the run although standard input stays open -------------------

/// Starts the program with `arguments`, keeps its standard input open and
/// silent, and requires the one `unexpected-argument` line and exit 2 within the
/// bound.
fn assert_refused_while_input_stays_open(arguments: &[OsString], label: &str) {
    let mut child = spawn(arguments);
    // Held, not written to, not closed: if the program read it, it would wait.
    let held_open = child.stdin.take().expect("a piped standard input");

    let status = finish(&mut child, label);
    drop(held_open);

    assert_eq!(status.code(), Some(2), "{label}: {status:?}");
    let stdout = read_all(&mut child.stdout.take().expect("piped standard output"));
    assert!(stdout.is_empty(), "{label}: standard output {stdout:?}");
    let stderr = read_all(&mut child.stderr.take().expect("piped standard error"));
    let error = one_error_line(&stderr);
    assert_eq!(error.code, ErrorCode::MalformedRequest, "{label}");
    assert_eq!(
        error.rule.as_deref(),
        Some("unexpected-argument"),
        "{label}"
    );
    assert_eq!(error.field, None, "{label}");
    assert!(
        error.message.contains("timetravel < request.json"),
        "{label}: {}",
        error.message
    );
}

#[test]
fn process_help_ends_at_once_with_the_refusal_while_standard_input_is_open() {
    assert_refused_while_input_stays_open(&[OsString::from("--help")], "--help");
}

#[test]
fn process_an_ordinary_argument_ends_at_once_while_standard_input_is_open() {
    assert_refused_while_input_stays_open(&[OsString::from("request.json")], "request.json");
}

#[test]
fn process_an_argument_that_is_not_valid_utf_8_ends_at_once_with_the_refusal() {
    let bytes = b"\xff\xfe-secret-\x80".to_vec();
    assert!(std::str::from_utf8(&bytes).is_err());

    assert_refused_while_input_stays_open(&[OsString::from_vec(bytes)], "non-UTF-8 argument");
}

// ---- the broken pipe ------------------------------------------------------------------

/// Case d of the measurements, generated here (10,000 bars of 4/4 at 120
/// quarter-note BPM and 48 kHz, no divisions) so no measurement file is read.
fn ruler_request() -> String {
    r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":10000,"divisions":[]}"#
        .to_owned()
}

#[test]
fn process_a_closed_standard_output_is_one_internal_failure_with_exit_1() {
    let request = ruler_request();
    // The whole answer is far larger than a pipe holds, so the program is still
    // writing when the reader goes away.
    let whole = encode_outcome(&answer_encoded(request.as_bytes()));
    assert!(
        matches!(decode_outcome(&whole), Ok(Outcome::GridResult(_))),
        "case d must be a result"
    );
    assert!(
        whole.len() > limits::REQUEST_BYTES,
        "the result is only {} bytes",
        whole.len()
    );

    let mut child = spawn(&[]);
    let mut stdin = child.stdin.take().expect("a piped standard input");
    stdin
        .write_all(request.as_bytes())
        .expect("the request is written");
    drop(stdin);

    // Read exactly one byte, then drop the handle: the pipe is closed. The read
    // is on a thread so a program that never writes cannot hang the test.
    let mut stdout = child.stdout.take().expect("a piped standard output");
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut byte = [0_u8; 1];
        let result = stdout.read_exact(&mut byte).map(|()| byte[0]);
        drop(stdout);
        let _ = sender.send(result.map_err(|error| error.to_string()));
    });
    match receiver.recv_timeout(WAIT_BOUND) {
        Ok(Ok(first)) => assert_eq!(first, b'{', "the result line starts with a brace"),
        Ok(Err(error)) => {
            kill_and_reap(&mut child);
            panic!("the first byte could not be read: {error}");
        }
        Err(_) => {
            kill_and_reap(&mut child);
            panic!("no byte on standard output within {WAIT_BOUND:?}");
        }
    }
    reader.join().expect("the reader thread");

    let status = finish(&mut child, "closed standard output");

    assert_eq!(status.code(), Some(1), "{status:?}");
    let stderr = read_all(&mut child.stderr.take().expect("piped standard error"));
    let error = one_error_line(&stderr);
    assert_eq!(error.code, ErrorCode::InternalFailure);
}

// ---- the bounded wait itself -----------------------------------------------------------

#[test]
fn process_the_bounded_wait_kills_and_reaps_a_child_that_never_ends() {
    let mut child = Command::new("sleep")
        .arg("30")
        .spawn()
        .expect("sleep starts");
    let started = Instant::now();

    let result = wait_bounded(&mut child, Duration::from_millis(200));

    assert!(result.is_none(), "the child was not expected to end");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the wait took {:?}",
        started.elapsed()
    );
    // Reaped: the status is already collected, and it is a kill (signal 9).
    let status = child
        .try_wait()
        .expect("polling the reaped child")
        .expect("the child was reaped");
    assert_eq!(status.code(), None);
    assert_eq!(status.signal(), Some(9));
}

#[test]
fn process_the_bounded_wait_returns_the_status_of_a_child_that_ends() {
    let mut child = Command::new("sleep")
        .arg("0")
        .spawn()
        .expect("sleep starts");

    let status = wait_bounded(&mut child, WAIT_BOUND).expect("the child ends");

    assert_eq!(status.code(), Some(0));
}

// ---- the shared helper's own tests (tests/support/mod.rs) ---------------------------------

/// The one-bar request of the U1 fixture, as the bytes a surface receives.
fn one_bar_request() -> Vec<u8> {
    let path = format!(
        "{}/../../fixtures/grid/one-bar-divisions-5-6.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("the one-bar fixture");
    parse_grid_fixture(&text)
        .expect("a grid fixture")
        .request
        .into_bytes()
}

#[test]
fn process_the_real_program_answers_0_3_locate_and_offset_and_a_0_1_grid_request_unchanged() {
    // One fresh process each: a result is exit 0, the one line (and its newline)
    // on standard output, nothing on standard error. The 0.3 requests are the
    // recorded `locate` and `offset` examples; the 0.1 request is the one-bar
    // grid fixture, whose text is the library's (the dispatcher's) and the
    // grid-only entry's.
    let recorded = |folder: &str, name: &str| -> (Vec<u8>, String) {
        let path = format!(
            "{}/../../fixtures/{folder}/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(path).expect("a recorded example");
        let example = parse_operation_example(&text).expect("an operation example");
        let AnswerOutcome::Answer(answer) = &example.expected else {
            panic!("{name}: a recorded result");
        };
        (example.request.into_bytes(), encode_answer(answer))
    };
    let mut cases = vec![
        recorded("locate", "quantize-5-6-ties-and-residuals"),
        recorded("offset", "offset-dotted-eighth-over-a-beat"),
    ];
    let grid = one_bar_request();
    cases.push((grid.clone(), encode_outcome(&answer_encoded(&grid))));

    for (request, expected) in cases {
        let run = support::run_program(&request).expect("the program ends");
        assert_eq!(run.code, Some(0), "{}", run.describe());
        assert!(run.stderr.is_empty(), "{}", run.describe());
        let outcome = run.outcome_line().expect("one line on standard output");
        assert!(outcome.on_stdout);
        assert_eq!(outcome.text, expected);
    }
}

#[test]
fn process_the_real_program_answers_each_0_4_operation_and_refuses_a_bad_0_4_request() {
    // Contract 0.4 adds no argument: the same program, run with the request on
    // standard input, answers the five new operations. One recorded example of
    // each is a result: exit 0, the one line (and its newline) on standard
    // output, nothing on standard error, equal to the committed document. Each of
    // the raw cases is a request failure: exit 2, nothing on standard output, the
    // one error line on standard error, equal to the committed error. These cover
    // the decoder's refusal, an engine limit (`positions`), the terminal rule
    // (`bar-number`), a value check and a version gate.
    for (folder, name, kind) in [
        ("window", "window-one-bar-divisions-5-6", "window-result"),
        ("count", "count-8-bars-divisions-5-6", "count-result"),
        ("phase", "phase-three-beat-cycle-in-4-4", "phase-result"),
        (
            "unphase",
            "unphase-inverse-of-phase-three-beat",
            "unphase-result",
        ),
        (
            "coincidence",
            "coincidence-period-only",
            "coincidence-result",
        ),
    ] {
        let path = format!(
            "{}/../../fixtures/{folder}/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(path).expect("a recorded example");
        let example = parse_operation_example(&text).expect("an operation example");
        let AnswerOutcome::Answer(answer) = &example.expected else {
            panic!("{name}: a recorded result");
        };
        let run = support::run_program(example.request.as_bytes()).expect("the program ends");
        assert_eq!(run.code, Some(0), "{name}: {}", run.describe());
        assert!(run.stderr.is_empty(), "{name}: {}", run.describe());
        let outcome = run.outcome_line().expect("one line on standard output");
        assert!(outcome.on_stdout, "{name}");
        assert_eq!(outcome.text, encode_answer(answer), "{name}");
        assert!(
            outcome
                .text
                .starts_with(&format!(r#"{{"kind":"{kind}","version":"0.4""#)),
            "{name}: {}",
            &outcome.text[..outcome.text.len().min(80)]
        );
    }

    for name in [
        "window-end-before-first",
        "window-one-beyond-the-positions-limit",
        "window-beyond-the-endpoint-time",
        "phase-zero-cycle",
        "coincidence-unit-mix",
        "operation-window-in-0-3-request",
        "operation-not-in-0-4",
    ] {
        let path = format!(
            "{}/../../fixtures/raw/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(path).expect("a raw case");
        let case = parse_raw_input_case(&text).expect("a raw-input case");
        let RawInput::Text(request) = &case.input else {
            panic!("{name}: a text request");
        };
        let run = support::run_program(request.as_bytes()).expect("the program ends");
        assert_eq!(run.code, Some(2), "{name}: {}", run.describe());
        assert!(run.stdout.is_empty(), "{name}: {}", run.describe());
        let outcome = run.outcome_line().expect("one line on standard error");
        assert!(!outcome.on_stdout, "{name}");
        assert_eq!(outcome.text, encode_error(&case.expected), "{name}");
    }
}

#[test]
fn support_run_bounded_kills_and_reaps_a_child_that_never_ends() {
    let mut command = Command::new("sleep");
    command.arg("30");
    let started = Instant::now();

    let outcome = run_bounded(command, None, Duration::from_millis(200));

    let message = outcome.expect_err("the child never ends");
    assert!(message.contains("did not end within"), "{message}");
    assert!(message.contains("killed"), "{message}");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the run took {:?}",
        started.elapsed()
    );
}

#[test]
fn support_run_bounded_drains_a_child_that_fills_both_output_pipes() {
    // Three megabytes on each stream is far more than a pipe holds (about
    // 64 KiB): a runner that read one stream after the other would hang here.
    let mut command = Command::new("sh");
    command.args([
        "-c",
        "head -c 3000000 /dev/zero; head -c 3000000 /dev/zero >&2; exit 3",
    ]);

    let run = run_bounded(command, None, Duration::from_secs(30)).expect("the child ends");

    assert_eq!(run.code, Some(3));
    assert_eq!(run.stdout.len(), 3_000_000);
    assert_eq!(run.stderr.len(), 3_000_000);
}

#[test]
fn support_run_bounded_feeds_standard_input_while_the_output_is_drained() {
    // `cat` copies three megabytes back while they are still being written: it
    // only ends if input and output move at the same time.
    let input: Vec<u8> = (0..3_000_000_u32).map(|n| b'a' + (n % 26) as u8).collect();

    let run = run_bounded(
        Command::new("cat"),
        Some(input.clone()),
        Duration::from_secs(30),
    )
    .expect("the child ends");

    assert_eq!(run.code, Some(0));
    assert_eq!(run.stdout, input);
    assert!(run.stderr.is_empty());
}

#[test]
fn support_a_program_outcome_is_classified_by_code_stream_and_line() {
    let run = |code: Option<i32>, stdout: &str, stderr: &str| ProcessRun {
        code,
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    };

    let result = run(Some(0), "{\"a\":1}\n", "")
        .outcome_line()
        .expect("a result");
    assert_eq!(
        (result.text.as_str(), result.on_stdout),
        ("{\"a\":1}", true)
    );
    let error = run(Some(2), "", "{\"b\":2}\n")
        .outcome_line()
        .expect("an error");
    assert_eq!((error.text.as_str(), error.on_stdout), ("{\"b\":2}", false));

    for (label, bad) in [
        ("a result with exit code 2", run(Some(2), "{}\n", "")),
        ("an error with exit code 0", run(Some(0), "", "{}\n")),
        ("an error with exit code 1", run(Some(1), "", "{}\n")),
        ("a signal", run(None, "{}\n", "")),
        ("both streams", run(Some(0), "{}\n", "{}\n")),
        ("no output", run(Some(0), "", "")),
        ("no newline", run(Some(0), "{}", "")),
        ("two lines", run(Some(0), "{}\n{}\n", "")),
        (
            "an empty line after the outcome",
            run(Some(0), "{}\n\n", ""),
        ),
    ] {
        let message = bad.outcome_line().expect_err(label);
        assert!(
            message.contains("exit code") || message.contains("newline"),
            "{label}: {message}"
        );
    }
    // The message says what each stream held, without printing it.
    let message = run(Some(0), "abc\n", "x").outcome_line().expect_err("both");
    assert!(message.contains("4 bytes"), "{message}");
    assert!(message.contains("1 bytes"), "{message}");
}

#[test]
fn support_the_reporter_names_the_line_the_section_the_surface_and_the_offset() {
    let library = library_text(&one_bar_request());
    assert!(library.len() > 6_000, "{} bytes", library.len());

    // Identical texts are no difference.
    assert_eq!(
        describe_difference(
            &line_label(12, "nfr2-matrix"),
            "compiled bridge",
            &library,
            &library
        ),
        None
    );

    // One byte altered deep inside a result of more than 10,000 bytes.
    let offset = 5_000;
    let mut altered = library.clone().into_bytes();
    altered[offset] = if altered[offset] == b'7' { b'8' } else { b'7' };
    let altered = String::from_utf8(altered).expect("ASCII");
    let message = describe_difference(
        &line_label(12, "nfr2-matrix"),
        "compiled bridge",
        &library,
        &altered,
    )
    .expect("a difference");
    assert!(message.contains("line 12 (nfr2-matrix)"), "{message}");
    assert!(message.contains("compiled bridge"), "{message}");
    assert!(
        message.contains(&format!("byte offset {offset}")),
        "{message}"
    );
    // A short window of both texts, never the whole result.
    assert!(message.len() < 700, "{} bytes of message", message.len());

    // A text that stops short differs where it stops.
    let shorter = &library[..300];
    let message =
        describe_difference("case", "timetravel program", &library, shorter).expect("a difference");
    assert!(message.contains("byte offset 300"), "{message}");
}

#[test]
fn support_node_without_an_answers_directory_prints_every_answer() {
    // The three-argument mode of scripts/wasm-agreement.mjs, as agreement.rs
    // uses it: the answers come back on standard output.
    let cases = vec![one_bar_request(), b"not json".to_vec()];

    let batch = support::run_node("support-node-inline", &cases, false).expect("Node ran");

    assert_eq!(batch.len(), 2);
    for (index, case) in cases.iter().enumerate() {
        assert_eq!(batch.answer(index), Ok(library_text(case)), "case {index}");
    }
    assert!(batch.stdout_bytes > 10_000, "{} bytes", batch.stdout_bytes);
    assert!(batch.wasm_bytes > 10_000);
    support::remove_node_scratch("support-node-inline");
}

#[test]
fn support_node_with_an_answers_directory_writes_files_and_prints_only_lengths() {
    let cases = vec![one_bar_request(), b"not json".to_vec()];

    let batch = support::run_node("support-node-files", &cases, true).expect("Node ran");

    assert_eq!(batch.len(), 2);
    // Standard output carried only the module line and one length per case.
    assert!(batch.stdout_bytes < 200, "{} bytes", batch.stdout_bytes);
    let (_, answers) = support::node_folders("support-node-files");
    for (index, case) in cases.iter().enumerate() {
        let expected = library_text(case);
        assert_eq!(batch.answer(index), Ok(expected.clone()), "case {index}");
        let on_disk =
            std::fs::read_to_string(answers.join(format!("{index}.txt"))).expect("the answer file");
        assert_eq!(on_disk, expected);
    }
    // The scratch is cleared on the next run and can be removed by the caller.
    support::remove_node_scratch("support-node-files");
    assert!(!answers.exists());
}
