//! The runner itself. See the crate documentation.
//!
//! The order of one run (BR5.2): read the input to its end while enforcing the
//! byte cap, call the decoder and the engine inside a panic catch, build the
//! whole outcome text, and only then write it. Standard output is therefore
//! empty on every failure but one: a write to standard output that fails after
//! part of the result went out cannot be taken back.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::{Mutex, PoisonError};

use timetravel_contract::{Answer, ContractError, ErrorCode, encode_answer, encode_error, limits};

/// The answer was written to standard output.
pub const EXIT_OK: i32 = 0;
/// An internal failure: the engine, the host or a stream failed.
pub const EXIT_INTERNAL_FAILURE: i32 = 1;
/// A request failure: the request was refused with a structured error.
pub const EXIT_REQUEST_FAILURE: i32 = 2;

/// Why the input could not be taken.
enum ReadFailure {
    /// More than the cap arrived.
    TooLarge,
    /// The reader failed.
    Io,
}

/// Reads at most the cap plus one byte, so an oversized input is detected
/// without ever holding, or even asking for, more than that.
fn read_capped<R: Read>(input: R) -> Result<Vec<u8>, ReadFailure> {
    let mut bytes = Vec::new();
    let room = u64::try_from(limits::REQUEST_BYTES).map_or(u64::MAX, |cap| cap.saturating_add(1));
    input
        .take(room)
        .read_to_end(&mut bytes)
        .map_err(|_| ReadFailure::Io)?;
    if bytes.len() > limits::REQUEST_BYTES {
        return Err(ReadFailure::TooLarge);
    }
    Ok(bytes)
}

/// The previous panic hook cannot be swapped by two runs at once, so a run
/// holds this lock while its own silent hook is installed. Parallel callers
/// (tests) therefore never interleave hooks.
static HOOK_LOCK: Mutex<()> = Mutex::new(());

type PanicHook = Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static>;

/// Installs a silent panic hook and puts the previous one back when dropped,
/// in every case.
struct SilentHook {
    previous: Option<PanicHook>,
}

impl SilentHook {
    fn install() -> Self {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(|_| {}));
        Self {
            previous: Some(previous),
        }
    }
}

impl Drop for SilentHook {
    fn drop(&mut self) {
        if let Some(previous) = self.previous.take() {
            panic::set_hook(previous);
        }
    }
}

/// Runs `call` inside a panic catch with the default panic text silenced for
/// its duration. `None` means the call panicked.
fn caught<T>(call: impl FnOnce() -> T) -> Option<T> {
    let _exclusive = HOOK_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let _silent = SilentHook::install();
    panic::catch_unwind(AssertUnwindSafe(call)).ok()
}

/// Writes `text` and a newline as one line, then flushes. Any failure is `false`.
fn write_line<W: Write>(writer: &mut W, mut text: String) -> bool {
    text.push('\n');
    writer
        .write_all(text.as_bytes())
        .and_then(|()| writer.flush())
        .is_ok()
}

/// Reports one error on standard error and returns the exit code it carries:
/// 1 for an internal failure, 2 for every request failure. If standard error
/// cannot be written the code is 1 and nothing else happens.
fn report<E: Write>(stderr: &mut E, error: &ContractError) -> i32 {
    let code = match error.code {
        ErrorCode::InternalFailure => EXIT_INTERNAL_FAILURE,
        _ => EXIT_REQUEST_FAILURE,
    };
    if write_line(stderr, encode_error(error)) {
        code
    } else {
        EXIT_INTERNAL_FAILURE
    }
}

/// Runs the tool once: reads one request from `input`, answers it with
/// `engine` and writes the outcome, returning the exit code.
///
/// * `0`: one result line on `stdout`, `stderr` empty.
/// * `2`: one error line on `stderr` for a request failure, `stdout` empty.
/// * `1`: one `internal-failure` line on `stderr` when the input could not be
///   read, the engine call panicked, or the answer could not be written;
///   `stdout` is empty unless a write failed after part of the result was
///   written (the stated exception). If `stderr` cannot be written either,
///   nothing else is reported.
///
/// `engine` receives the bytes of the request (at most the cap) and does the
/// decoding and the answering; it runs inside the panic catch. It returns any
/// result that converts to an [`Answer`]: a grid result (`answer_encoded`) or an
/// answer of any operation (`answer_any_encoded`, which `main` passes). The
/// line written is `encode_answer` of it, which for a grid result is the text
/// `encode_result` writes, byte for byte.
pub fn run<R, O, E, A, F>(input: R, stdout: &mut O, stderr: &mut E, engine: F) -> i32
where
    R: Read,
    O: Write,
    E: Write,
    A: Into<Answer>,
    F: FnOnce(&[u8]) -> Result<A, ContractError>,
{
    let bytes = match read_capped(input) {
        Ok(bytes) => bytes,
        Err(ReadFailure::TooLarge) => return report(stderr, &ContractError::request_bytes()),
        Err(ReadFailure::Io) => return report(stderr, &ContractError::engine_failure()),
    };
    // The conversion to an `Answer` is part of the call, inside the panic catch.
    match caught(|| engine(&bytes).map(Into::into)) {
        Some(Ok(answer)) => {
            // The whole line is built before anything is written.
            if write_line(stdout, encode_answer(&answer)) {
                EXIT_OK
            } else {
                report(stderr, &ContractError::engine_failure())
            }
        }
        Some(Err(error)) => report(stderr, &error),
        None => report(stderr, &ContractError::engine_failure()),
    }
}

/// Runs the tool once, given the program's arguments (without its name).
///
/// The tool takes no arguments (BR1.1). If `arguments` yields anything, even
/// an empty or non-UTF-8 argument, the run is refused with one
/// `malformed-request` / `unexpected-argument` line on `stderr` and exit code
/// 2, `stdout` stays empty and `input` is **never read**. The arguments stay
/// `OsString`s: they are never decoded, opened, interpreted or repeated, so no
/// argument value can reach the output (SC1, SC2). If `stderr` cannot be
/// written the code is 1 and nothing else happens (RD1). With no arguments the
/// call is exactly [`run`].
pub fn run_with_args<I, R, O, E, A, F>(
    arguments: I,
    input: R,
    stdout: &mut O,
    stderr: &mut E,
    engine: F,
) -> i32
where
    I: IntoIterator<Item = OsString>,
    R: Read,
    O: Write,
    E: Write,
    A: Into<Answer>,
    F: FnOnce(&[u8]) -> Result<A, ContractError>,
{
    if arguments.into_iter().next().is_some() {
        return report(stderr, &ContractError::unexpected_argument());
    }
    run(input, stdout, stderr, engine)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::ffi::OsString;
    use std::fs;
    use std::io::{self, Read, Write};
    use std::os::unix::ffi::OsStringExt;
    use std::path::Path;
    use std::rc::Rc;

    use timetravel_contract::fixtures::{
        parse_grid_fixture, parse_operation_example, parse_raw_input_case,
    };
    use timetravel_contract::{
        Answer, AnswerOutcome, ContractError, ErrorCode, GridResult, Outcome, decode_outcome,
        encode_answer, encode_error, encode_result, limits,
    };
    use timetravel_engine::api::{answer_any_encoded, answer_encoded};

    use super::{EXIT_INTERNAL_FAILURE, EXIT_OK, EXIT_REQUEST_FAILURE, run, run_with_args};

    // ---- injected streams -------------------------------------------------

    /// A reader that fails at once.
    struct FailingReader;

    impl Read for FailingReader {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("injected read failure"))
        }
    }

    /// A reader that hands over some bytes and then fails.
    struct FailsPartWay {
        head: &'static [u8],
    }

    impl Read for FailsPartWay {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.head.is_empty() {
                return Err(io::Error::other("injected read failure"));
            }
            let count = self.head.len().min(buffer.len());
            buffer[..count].copy_from_slice(&self.head[..count]);
            self.head = &self.head[count..];
            Ok(count)
        }
    }

    /// An endless reader of spaces that counts what was asked of it.
    struct Endless {
        served: Rc<Cell<usize>>,
    }

    impl Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            buffer.fill(b' ');
            self.served.set(self.served.get() + buffer.len());
            Ok(buffer.len())
        }
    }

    /// A writer that accepts `room` bytes in all and then fails.
    struct RoomFor {
        room: usize,
        written: Vec<u8>,
    }

    impl Write for RoomFor {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.room == 0 {
                return Err(io::Error::other("injected write failure"));
            }
            let count = bytes.len().min(self.room);
            self.written.extend_from_slice(&bytes[..count]);
            self.room -= count;
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A writer whose writes work and whose flush fails.
    struct FlushFails {
        written: Vec<u8>,
    }

    impl Write for FlushFails {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.written.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("injected flush failure"))
        }
    }

    // ---- helpers -----------------------------------------------------------

    fn fixture(folder: &str, name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(folder)
            .join(format!("{name}.json"));
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    }

    fn one_bar() -> (String, GridResult) {
        let fixture =
            parse_grid_fixture(&fixture("grid", "one-bar-divisions-5-6")).expect("fixture");
        let Outcome::GridResult(result) = fixture.expected else {
            panic!("a success fixture");
        };
        (fixture.request, result)
    }

    fn line(error: &ContractError) -> Vec<u8> {
        let mut text = encode_error(error);
        text.push('\n');
        text.into_bytes()
    }

    fn engine_failure_line() -> Vec<u8> {
        line(&ContractError::engine_failure())
    }

    fn panicking_engine(_input: &[u8]) -> Result<GridResult, ContractError> {
        panic!("injected engine panic")
    }

    // ---- exits 0, 1 and 2 ---------------------------------------------------

    #[test]
    fn runner_success_writes_one_result_line_leaves_stderr_empty_and_exits_0() {
        let (request, result) = one_bar();
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(request.as_bytes(), &mut stdout, &mut stderr, answer_encoded);

        assert_eq!(code, EXIT_OK);
        let mut expected = encode_result(&result).into_bytes();
        expected.push(b'\n');
        assert_eq!(stdout, expected);
        assert!(stderr.is_empty());
    }

    #[test]
    fn runner_with_the_dispatcher_a_grid_request_writes_the_same_line_as_before() {
        // The entry `main` passes. A 0.1 grid request: the same line, exit code
        // and empty standard error as the grid-only entry gives.
        let (request, result) = one_bar();
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(
            request.as_bytes(),
            &mut stdout,
            &mut stderr,
            answer_any_encoded,
        );

        assert_eq!(code, EXIT_OK);
        let mut expected = encode_result(&result).into_bytes();
        expected.push(b'\n');
        assert_eq!(stdout, expected);
        assert!(stderr.is_empty());
    }

    #[test]
    fn runner_with_the_dispatcher_a_resolve_request_writes_one_resolve_result_line() {
        let example = parse_operation_example(&fixture("resolve", "resolve-unavailable-division"))
            .expect("an example");
        let AnswerOutcome::Answer(expected) = &example.expected else {
            panic!("a success example");
        };
        assert!(matches!(expected, Answer::Resolve(_)));
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(
            example.request.as_bytes(),
            &mut stdout,
            &mut stderr,
            answer_any_encoded,
        );

        assert_eq!(code, EXIT_OK);
        let mut line = encode_answer(expected).into_bytes();
        line.push(b'\n');
        assert_eq!(stdout, line);
        assert!(stderr.is_empty());
    }

    #[test]
    fn runner_request_failure_writes_one_error_line_leaves_stdout_empty_and_exits_2() {
        let case = parse_raw_input_case(&fixture("raw", "unknown-field")).expect("case");
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(
            case.input.to_bytes().as_slice(),
            &mut stdout,
            &mut stderr,
            answer_encoded,
        );

        assert_eq!(code, EXIT_REQUEST_FAILURE);
        assert!(stdout.is_empty());
        assert_eq!(stderr, line(&case.expected));
    }

    #[test]
    fn runner_every_request_failure_code_exits_2_and_an_internal_failure_code_exits_1() {
        for case_name in [
            "empty-input",
            "invalid-json",
            "version-99-0",
            "frame-rounding-floor",
            "invalid-tempo-text-abc",
            "nesting-depth-over-limit",
        ] {
            let case = parse_raw_input_case(&fixture("raw", case_name)).expect("case");
            let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
            let code = run(
                case.input.to_bytes().as_slice(),
                &mut stdout,
                &mut stderr,
                answer_encoded,
            );
            assert_eq!(code, EXIT_REQUEST_FAILURE, "{case_name}");
            assert!(stdout.is_empty(), "{case_name}");
        }

        // The engine itself reporting an internal failure is exit 1.
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = run(&b"{}"[..], &mut stdout, &mut stderr, |_| {
            Err::<GridResult, _>(ContractError::engine_failure())
        });
        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.is_empty());
        assert_eq!(stderr, engine_failure_line());
    }

    #[test]
    fn runner_invalid_utf_8_is_a_request_failure_with_exit_2() {
        let case = parse_raw_input_case(&fixture("raw", "invalid-utf-8")).expect("case");
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(
            case.input.to_bytes().as_slice(),
            &mut stdout,
            &mut stderr,
            answer_encoded,
        );

        assert_eq!(code, EXIT_REQUEST_FAILURE);
        assert!(stdout.is_empty());
        assert_eq!(stderr, line(&case.expected));
        assert_eq!(case.expected.rule.as_deref(), Some("not-utf-8"));
    }

    // ---- the byte cap while reading ------------------------------------------

    #[test]
    fn runner_stops_reading_one_byte_past_the_cap_and_refuses_the_request() {
        let served = Rc::new(Cell::new(0));
        let reader = Endless {
            served: Rc::clone(&served),
        };
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let engine_ran = Cell::new(false);

        let code = run(reader, &mut stdout, &mut stderr, |input| {
            engine_ran.set(true);
            answer_encoded(input)
        });

        assert_eq!(code, EXIT_REQUEST_FAILURE);
        assert!(stdout.is_empty());
        assert_eq!(stderr, line(&ContractError::request_bytes()));
        // It never asked for more than the cap plus one byte, and never parsed.
        assert_eq!(served.get(), limits::REQUEST_BYTES + 1);
        assert!(!engine_ran.get());
    }

    #[test]
    fn runner_accepts_a_request_of_exactly_the_cap() {
        let mut exact = br#"{"version":"0.1"}"#.to_vec();
        exact.resize(limits::REQUEST_BYTES, b' ');
        let handed_over = Cell::new(0);
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(exact.as_slice(), &mut stdout, &mut stderr, |input| {
            handed_over.set(input.len());
            answer_encoded(input)
        });

        // The whole input reached the decoder, which then judged its content.
        assert_eq!(handed_over.get(), limits::REQUEST_BYTES);
        assert_eq!(code, EXIT_REQUEST_FAILURE);
        let error = String::from_utf8(stderr).expect("text");
        assert!(!error.contains("request-bytes"), "{error}");
        assert!(error.contains(ErrorCode::InvalidField.as_str()), "{error}");
        assert!(stdout.is_empty());
    }

    // ---- injected failures ------------------------------------------------------

    #[test]
    fn runner_a_failing_reader_is_an_internal_failure_with_exit_1() {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(FailingReader, &mut stdout, &mut stderr, answer_encoded);

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.is_empty());
        assert_eq!(stderr, engine_failure_line());
    }

    #[test]
    fn runner_a_reader_that_fails_part_way_never_reaches_the_engine() {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let engine_ran = Cell::new(false);
        let reader = FailsPartWay {
            head: b"{\"version\"",
        };

        let code = run(reader, &mut stdout, &mut stderr, |input| {
            engine_ran.set(true);
            answer_encoded(input)
        });

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.is_empty());
        assert_eq!(stderr, engine_failure_line());
        assert!(!engine_ran.get());
    }

    #[test]
    fn runner_a_panicking_engine_call_is_caught_as_one_internal_failure_line() {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run(&b"{}"[..], &mut stdout, &mut stderr, panicking_engine);

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.is_empty());
        assert_eq!(stderr, engine_failure_line());
    }

    #[test]
    fn runner_a_stdout_writer_that_fails_before_any_byte_leaves_stdout_empty() {
        let (request, _) = one_bar();
        let mut stdout = RoomFor {
            room: 0,
            written: Vec::new(),
        };
        let mut stderr = Vec::new();

        let code = run(request.as_bytes(), &mut stdout, &mut stderr, answer_encoded);

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.written.is_empty());
        assert_eq!(stderr, engine_failure_line());
    }

    #[test]
    fn runner_a_stdout_writer_that_fails_after_a_partial_write_keeps_the_partial_output() {
        // The stated exception (BR5.2): written output cannot be taken back, so
        // the tool exits 1 and reports one internal failure on standard error.
        let (request, result) = one_bar();
        let mut stdout = RoomFor {
            room: 100,
            written: Vec::new(),
        };
        let mut stderr = Vec::new();

        let code = run(request.as_bytes(), &mut stdout, &mut stderr, answer_encoded);

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        let full = encode_result(&result);
        assert_eq!(stdout.written, full.as_bytes()[..100]);
        assert_eq!(stderr, engine_failure_line());
    }

    #[test]
    fn runner_a_stdout_flush_failure_is_an_internal_failure_too() {
        let (request, _) = one_bar();
        let mut stdout = FlushFails {
            written: Vec::new(),
        };
        let mut stderr = Vec::new();

        let code = run(request.as_bytes(), &mut stdout, &mut stderr, answer_encoded);

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert_eq!(stderr, engine_failure_line());
    }

    #[test]
    fn runner_a_failing_stderr_writer_exits_1_and_writes_nothing_else() {
        let mut stdout = Vec::new();
        let mut stderr = RoomFor {
            room: 0,
            written: Vec::new(),
        };

        // While reporting a request failure...
        let code = run(&b""[..], &mut stdout, &mut stderr, answer_encoded);
        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.is_empty());
        assert!(stderr.written.is_empty());

        // ...and while reporting a caught panic.
        let code = run(&b"{}"[..], &mut stdout, &mut stderr, panicking_engine);
        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.is_empty());
        assert!(stderr.written.is_empty());
    }

    #[test]
    fn runner_the_stdout_failure_with_a_failing_stderr_is_exit_1_and_nothing_else() {
        let (request, _) = one_bar();
        let mut stdout = RoomFor {
            room: 10,
            written: Vec::new(),
        };
        let mut stderr = RoomFor {
            room: 0,
            written: Vec::new(),
        };

        let code = run(request.as_bytes(), &mut stdout, &mut stderr, answer_encoded);

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert_eq!(stdout.written.len(), 10);
        assert!(stderr.written.is_empty());
    }

    // ---- arguments are refused before anything is read (BR1.1, BR1.2) ----------

    /// A reader that serves no bytes and counts how often it was asked.
    struct CountingReader {
        reads: Rc<Cell<usize>>,
    }

    impl Read for CountingReader {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            self.reads.set(self.reads.get() + 1);
            Ok(0)
        }
    }

    /// Everything one run with arguments left behind.
    struct Refusal {
        code: i32,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        reads: usize,
        engine_calls: usize,
    }

    fn run_with(arguments: Vec<OsString>) -> Refusal {
        let reads = Rc::new(Cell::new(0));
        let engine_calls = Cell::new(0);
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let reader = CountingReader {
            reads: Rc::clone(&reads),
        };

        let code = run_with_args(arguments, reader, &mut stdout, &mut stderr, |_| {
            engine_calls.set(engine_calls.get() + 1);
            Err::<GridResult, _>(ContractError::engine_failure())
        });

        Refusal {
            code,
            stdout,
            stderr,
            reads: reads.get(),
            engine_calls: engine_calls.get(),
        }
    }

    fn os(text: &str) -> OsString {
        OsString::from(text)
    }

    /// The one error line of a refusal, decoded; the line is also checked to be
    /// exactly one newline-terminated line.
    fn refusal_error(stderr: &[u8]) -> ContractError {
        let text = std::str::from_utf8(stderr).expect("text on standard error");
        let line = text
            .strip_suffix('\n')
            .unwrap_or_else(|| panic!("not newline-terminated: {text:?}"));
        assert!(!line.contains('\n'), "more than one line: {text:?}");
        let Ok(Outcome::Error(error)) = decode_outcome(line) else {
            panic!("not an error document: {line}");
        };
        error
    }

    /// The shared expectations of every refusal: exit 2, nothing on standard
    /// output, one `unexpected-argument` line that shows the invocation, and
    /// the input never read nor the engine called.
    fn assert_refused(refusal: &Refusal, label: &str) {
        assert_eq!(refusal.code, EXIT_REQUEST_FAILURE, "{label}: exit code");
        assert!(refusal.stdout.is_empty(), "{label}: standard output");
        let error = refusal_error(&refusal.stderr);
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
        assert_eq!(refusal.reads, 0, "{label}: the input was read");
        assert_eq!(refusal.engine_calls, 0, "{label}: the engine was called");
    }

    #[test]
    fn runner_an_ordinary_argument_is_refused_without_reading_the_input() {
        let refusal = run_with(vec![os("request.json")]);

        assert_refused(&refusal, "request.json");
    }

    #[test]
    fn runner_help_is_an_argument_like_any_other() {
        let refusal = run_with(vec![os("--help")]);

        assert_refused(&refusal, "--help");
    }

    #[test]
    fn runner_an_empty_argument_is_still_an_argument() {
        let refusal = run_with(vec![os("")]);

        assert_refused(&refusal, "empty argument");
    }

    #[test]
    fn runner_an_argument_that_is_not_valid_utf_8_is_refused_without_a_panic() {
        let bytes = b"\xff\xfe-secret-\x80".to_vec();
        assert!(std::str::from_utf8(&bytes).is_err());

        let refusal = run_with(vec![OsString::from_vec(bytes)]);

        assert_refused(&refusal, "non-UTF-8 argument");
        let text = String::from_utf8(refusal.stderr).expect("text on standard error");
        assert!(!text.contains("secret"), "{text}");
        assert!(!text.contains('\u{fffd}'), "{text}");
    }

    #[test]
    fn runner_several_arguments_give_the_same_one_refusal() {
        let refusal = run_with(vec![os("-"), os("request.json"), os("--help")]);

        assert_refused(&refusal, "several arguments");
        assert_eq!(refusal.stderr, run_with(vec![os("--help")]).stderr);
    }

    #[test]
    fn runner_the_refusal_is_one_constant_line_that_never_echoes_an_argument() {
        let secrets = ["token-7f3a91", "/home/someone/private.json", "-x=hunter2"];
        let reference = run_with(vec![os("--help")]).stderr;

        for secret in secrets {
            let refusal = run_with(vec![os(secret)]);
            assert_refused(&refusal, secret);
            let text = String::from_utf8(refusal.stderr.clone()).expect("text");
            assert!(!text.contains(secret), "{secret} was echoed: {text}");
            // The same bytes whatever the argument was.
            assert_eq!(refusal.stderr, reference, "{secret}");
        }
    }

    #[test]
    fn runner_no_arguments_runs_the_tool_as_before() {
        let (request, result) = one_bar();
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

        let code = run_with_args(
            Vec::<OsString>::new(),
            request.as_bytes(),
            &mut stdout,
            &mut stderr,
            answer_encoded,
        );

        assert_eq!(code, EXIT_OK);
        let mut expected = encode_result(&result).into_bytes();
        expected.push(b'\n');
        assert_eq!(stdout, expected);
        assert!(stderr.is_empty());
    }

    #[test]
    fn runner_a_refusal_with_a_failing_stderr_writer_exits_1_and_writes_nothing_else() {
        // RD1: the refusal is reported like every other request failure.
        let reads = Rc::new(Cell::new(0));
        let reader = CountingReader {
            reads: Rc::clone(&reads),
        };
        let mut stdout = Vec::new();
        let mut stderr = RoomFor {
            room: 0,
            written: Vec::new(),
        };

        let code = run_with_args(
            vec![os("--help")],
            reader,
            &mut stdout,
            &mut stderr,
            answer_encoded,
        );

        assert_eq!(code, EXIT_INTERNAL_FAILURE);
        assert!(stdout.is_empty());
        assert!(stderr.written.is_empty());
        assert_eq!(reads.get(), 0, "the input was read");
    }
}
