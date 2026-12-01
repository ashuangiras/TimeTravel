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

use timetravel_contract::{
    ContractError, ErrorCode, Outcome, decode_outcome, encode_outcome, limits,
};
use timetravel_engine::api::answer_encoded;

/// How long a test waits for the program to end.
const WAIT_BOUND: Duration = Duration::from_secs(10);
/// How often the wait looks at the child.
const POLL: Duration = Duration::from_millis(10);

// ---- the bounded wait ---------------------------------------------------------

/// Waits for `child` to end for at most `bound`. On timeout the child is killed
/// and reaped, and `None` is returned.
fn wait_bounded(child: &mut Child, bound: Duration) -> Option<ExitStatus> {
    let deadline = Instant::now() + bound;
    loop {
        if let Some(status) = child.try_wait().expect("polling the child") {
            return Some(status);
        }
        if Instant::now() >= deadline {
            kill_and_reap(child);
            return None;
        }
        thread::sleep(POLL);
    }
}

/// Kills the child (it may have just ended, which is fine) and waits for it, so
/// no process is left behind.
fn kill_and_reap(child: &mut Child) {
    let _ = child.kill();
    child.wait().expect("reaping the child");
}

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
