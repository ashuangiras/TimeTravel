//! Shared helpers for the command line crate's cross-surface tests (Bolt 4;
//! rules BR3.5, BR4.2; NFR3.7, NFR8.5, NFR10.12; decisions PD4 to PD6, SE5, SE6).
//!
//! Included with `mod support;` by `process.rs`, `agreement.rs` and `matrix.rs`.
//! Each of them uses only part of it, so the module allows dead code, as
//! `crates/viewer-core/tests/common/mod.rs` does, to keep
//! `clippy --all-targets -D warnings` quiet about items one binary leaves unused.
//!
//! * **The bounded wait.** Every child is waited for with a bound and, on a
//!   miss, killed and reaped, so a hung program cannot hang `scripts/check.sh`.
//!   Standard input is written from a separate thread and both output streams
//!   are drained while the child runs, so a result of tens of megabytes cannot
//!   stall the pipe.
//! * **The outcome of a program run** is classified, not merely compared: its
//!   exit code, the stream that holds the output, exactly one line ending in a
//!   newline and an empty other stream.
//! * **The Node runner.** The compiled bridge is built once per test binary
//!   into `target/agreement/` and run by `scripts/wasm-agreement.mjs`, with the
//!   answers either printed (inline) or written one file per case.
//! * **The difference reporter** names the case, the surface, the first
//!   differing byte offset and a short window of both texts, never a whole
//!   result.
//!
//! Processes are started with fixed arguments and no shell; request text goes
//! to standard input or to case files under `target/agreement/`, never into an
//! argument.
#![allow(dead_code)]

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use timetravel_contract::encode_answer_outcome;
use timetravel_engine::api::answer_any_encoded;

// The SHA-256 of the observation programs, included by path as `compat_0_2.rs`
// of the engine does: no dependency is added. `agreement.rs` digests the
// results it compares with the frozen 0.1 baseline.
#[path = "../../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;
// Used by `agreement.rs` only; `process.rs` and `matrix.rs` leave it unused.
#[allow(unused_imports)]
pub use compat_sha256::sha256_hex;

/// How long one run of the `timetravel` program may take (far above the
/// largest result's time, short enough that a hung child cannot hang the check).
pub const PROGRAM_BOUND: Duration = Duration::from_secs(60);
/// How long the Node batch may take.
pub const NODE_BOUND: Duration = Duration::from_secs(300);
/// How often a wait looks at the child.
const POLL: Duration = Duration::from_millis(10);
/// The size of the text window a difference report shows, in bytes.
const WINDOW: usize = 80;
/// How many bytes of the window come before the first differing byte.
const WINDOW_LEAD: usize = 16;

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// ---- the bounded wait ---------------------------------------------------------

/// Waits for `child` to end for at most `bound`. On timeout the child is killed
/// and reaped, and `None` is returned.
pub fn wait_bounded(child: &mut Child, bound: Duration) -> Option<ExitStatus> {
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
pub fn kill_and_reap(child: &mut Child) {
    let _ = child.kill();
    child.wait().expect("reaping the child");
}

/// What a finished child left behind.
#[derive(Debug)]
pub struct ProcessRun {
    /// The exit code, or `None` when a signal ended the child.
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

fn drain(mut stream: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        // A read error ends the drain; what was read is still reported.
        let _ = stream.read_to_end(&mut bytes);
        bytes
    })
}

/// Runs `command` to the end within `bound`: `input` (if any) is written to its
/// standard input from a separate thread, and both output streams are read
/// while it runs. A child that outlives the bound is killed and reaped and the
/// run is an error.
pub fn run_bounded(
    mut command: Command,
    input: Option<Vec<u8>>,
    bound: Duration,
) -> Result<ProcessRun, String> {
    command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .spawn()
        .map_err(|error| format!("{program} could not be started ({error})"))?;

    let feeder = match (child.stdin.take(), input) {
        (Some(mut stdin), Some(bytes)) => Some(thread::spawn(move || {
            // The program may stop reading at its cap and close its end: not an
            // error here.
            let _ = stdin.write_all(&bytes);
        })),
        _ => None,
    };
    let stdout = drain(child.stdout.take().expect("a piped standard output"));
    let stderr = drain(child.stderr.take().expect("a piped standard error"));

    let status = wait_bounded(&mut child, bound);
    // The child has ended or been killed, so its pipes are closed.
    if let Some(feeder) = feeder {
        feeder.join().expect("the feeder thread");
    }
    let stdout = stdout.join().expect("the standard output reader");
    let stderr = stderr.join().expect("the standard error reader");
    let Some(status) = status else {
        return Err(format!(
            "{program} did not end within {bound:?} and was killed"
        ));
    };
    Ok(ProcessRun {
        code: status.code(),
        stdout,
        stderr,
    })
}

// ---- the outcome of a program run -----------------------------------------------

/// What one output stream held, in a few numbers: enough to say what went wrong
/// without printing a result that may be tens of megabytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamSummary {
    pub bytes: usize,
    /// How many newline bytes the stream holds.
    pub newlines: usize,
    pub first: Option<u8>,
    pub last: Option<u8>,
}

impl StreamSummary {
    pub fn of(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.len(),
            newlines: bytes.iter().filter(|byte| **byte == b'\n').count(),
            first: bytes.first().copied(),
            last: bytes.last().copied(),
        }
    }
}

impl std::fmt::Display for StreamSummary {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let byte = |value: Option<u8>| {
            value.map_or("none".to_owned(), |byte| format!("{:?}", char::from(byte)))
        };
        write!(
            formatter,
            "{} bytes, {} newline(s), first byte {}, last byte {}",
            self.bytes,
            self.newlines,
            byte(self.first),
            byte(self.last)
        )
    }
}

/// The one outcome line of a program run, with the stream it arrived on.
#[derive(Debug)]
pub struct ProgramOutcome {
    /// The line, without its newline.
    pub text: String,
    /// Whether it arrived on standard output (a result, exit 0) and not on
    /// standard error (an error, exit 2).
    pub on_stdout: bool,
}

impl ProcessRun {
    /// The exit code and both streams, summarised.
    pub fn describe(&self) -> String {
        format!(
            "exit code {:?}; standard output: {}; standard error: {}",
            self.code,
            StreamSummary::of(&self.stdout),
            StreamSummary::of(&self.stderr)
        )
    }

    /// Requires what the program promises: a result is exit 0 with one line on
    /// standard output, an error is exit 2 with one line on standard error, the
    /// other stream is empty, and the line ends in one newline.
    pub fn outcome_line(&self) -> Result<ProgramOutcome, String> {
        let (stream, on_stdout, expected_code) =
            match (self.stdout.is_empty(), self.stderr.is_empty()) {
                (false, true) => (&self.stdout, true, 0),
                (true, false) => (&self.stderr, false, 2),
                _ => {
                    return Err(format!(
                        "exactly one stream must hold the outcome ({})",
                        self.describe()
                    ));
                }
            };
        if self.code != Some(expected_code) {
            return Err(format!(
                "expected exit code {expected_code} for an outcome on standard {} ({})",
                if on_stdout { "output" } else { "error" },
                self.describe()
            ));
        }
        let summary = StreamSummary::of(stream);
        if stream.last() != Some(&b'\n') || summary.newlines != 1 {
            return Err(format!(
                "the outcome must be one line ending in a newline ({})",
                self.describe()
            ));
        }
        let line = &stream[..stream.len() - 1];
        let text = String::from_utf8(line.to_vec())
            .map_err(|_| format!("the outcome is not UTF-8 text ({})", self.describe()))?;
        Ok(ProgramOutcome { text, on_stdout })
    }
}

/// Runs the real `timetravel` program once on `input`, fresh, within
/// [`PROGRAM_BOUND`].
pub fn run_program(input: &[u8]) -> Result<ProcessRun, String> {
    run_bounded(
        Command::new(env!("CARGO_BIN_EXE_timetravel")),
        Some(input.to_vec()),
        PROGRAM_BOUND,
    )
}

/// The library's text for a request: the comparison point of every check. It
/// is the dispatcher (`answer_any_encoded`) the program and the compiled bridge
/// run, so the other surfaces are compared with the same entry. For a grid
/// request it is the text `answer_encoded` gives, byte for byte.
pub fn library_text(input: &[u8]) -> String {
    encode_answer_outcome(&answer_any_encoded(input))
}

// ---- the difference reporter ------------------------------------------------------

/// The label of a matrix line in every failure message.
pub fn line_label(line: usize, section: &str) -> String {
    format!("line {line} ({section})")
}

/// `None` when `actual` is `expected`; otherwise a message naming the case, the
/// surface, the first differing byte offset and a short window of both texts.
pub fn describe_difference(
    case: &str,
    surface: &str,
    expected: &str,
    actual: &str,
) -> Option<String> {
    let (expected_bytes, actual_bytes) = (expected.as_bytes(), actual.as_bytes());
    if expected_bytes == actual_bytes {
        return None;
    }
    let offset = expected_bytes
        .iter()
        .zip(actual_bytes)
        .take_while(|(left, right)| left == right)
        .count();
    let from = offset.saturating_sub(WINDOW_LEAD);
    let window = |bytes: &[u8]| {
        let end = (from + WINDOW).min(bytes.len());
        String::from_utf8_lossy(bytes.get(from..end).unwrap_or(&[])).into_owned()
    };
    Some(format!(
        "{case}: the {surface} differs from the library at byte offset {offset} \
         (library {} bytes, {surface} {} bytes)\n  library: ...{:?}\n  {surface}: ...{:?}",
        expected_bytes.len(),
        actual_bytes.len(),
        window(expected_bytes),
        window(actual_bytes),
    ))
}

// ---- the compiled bridge in Node -----------------------------------------------------

/// The version `scripts/tool-versions.env` records, the one source of truth.
pub fn recorded(key: &str) -> String {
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
pub fn clean_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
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
pub fn clean_command_with(program: &str, args: &[&str]) -> Command {
    let mut command = clean_command(program);
    command.args(args);
    command
}

/// The last lines of a tool's standard error.
fn tail(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(25)..].join("\n")
}

/// Runs a tool and returns its standard output, or the failure with `fix`.
pub fn tool_output(mut command: Command, what: &str, fix: &str) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|error| format!("{what} could not be started ({error}). {fix}"))?;
    if !output.status.success() {
        return Err(format!(
            "{what} failed ({}). {fix}\n{}",
            output.status,
            tail(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The folder the Node package, the case files and the answers live in.
pub fn agreement_folder() -> PathBuf {
    workspace_root().join("target/agreement")
}

static BRIDGE_PACKAGE: OnceLock<Result<PathBuf, String>> = OnceLock::new();

fn build_bridge_package() -> Result<PathBuf, String> {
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

    let work = agreement_folder();
    let target_dir = work.join("wasm-target");
    let package_dir = work.join("node-package");
    fs::create_dir_all(&package_dir)
        .map_err(|error| format!("{}: {error}", package_dir.display()))?;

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
    Ok(package_dir)
}

/// The Node package of the compiled bridge, built once per test binary.
pub fn bridge_package() -> Result<&'static Path, String> {
    BRIDGE_PACKAGE
        .get_or_init(build_bridge_package)
        .as_ref()
        .map(PathBuf::as_path)
        .map_err(Clone::clone)
}

enum Answers {
    /// Node printed every answer.
    Inline(Vec<String>),
    /// Node wrote answer `n` to `<dir>/n.txt` and printed its byte length.
    Files { dir: PathBuf, lengths: Vec<usize> },
}

/// What one Node batch answered.
pub struct NodeBatch {
    /// The size of the compiled module Node loaded.
    pub wasm_bytes: usize,
    /// How many bytes Node printed on standard output.
    pub stdout_bytes: usize,
    answers: Answers,
}

impl NodeBatch {
    /// How many cases Node answered.
    pub fn len(&self) -> usize {
        match &self.answers {
            Answers::Inline(answers) => answers.len(),
            Answers::Files { lengths, .. } => lengths.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The outcome document Node gave case `index`. In files mode it is read
    /// from its file, one at a time, and checked against the length Node printed.
    pub fn answer(&self, index: usize) -> Result<String, String> {
        match &self.answers {
            Answers::Inline(answers) => answers
                .get(index)
                .cloned()
                .ok_or_else(|| format!("Node gave no answer for case {index}")),
            Answers::Files { dir, lengths } => {
                let expected = *lengths
                    .get(index)
                    .ok_or_else(|| format!("Node gave no answer for case {index}"))?;
                let file = dir.join(format!("{index}.txt"));
                let text = fs::read_to_string(&file)
                    .map_err(|error| format!("{}: {error}", file.display()))?;
                if text.len() != expected {
                    return Err(format!(
                        "{}: {} bytes on disk, Node reported {expected}",
                        file.display(),
                        text.len()
                    ));
                }
                Ok(text)
            }
        }
    }
}

/// Removes a folder and everything in it; a missing folder is fine.
pub fn clear_folder(folder: &Path) -> Result<(), String> {
    match fs::remove_dir_all(folder) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", folder.display())),
    }
}

/// The case files and the answers of `folder`, under `target/agreement/`.
pub fn node_folders(folder: &str) -> (PathBuf, PathBuf) {
    let base = agreement_folder();
    (base.join(folder), base.join(format!("{folder}-answers")))
}

/// Removes the scratch files of a Node batch.
pub fn remove_node_scratch(folder: &str) {
    let (cases, answers) = node_folders(folder);
    for dir in [cases, answers] {
        let _ = clear_folder(&dir);
    }
}

/// The start of a line for a message, cut on a character boundary.
fn start_of(line: &str) -> String {
    line.chars().take(120).collect()
}

/// Runs the compiled bridge in Node on `cases` (texts: the script reads each as
/// UTF-8). The case files go to `target/agreement/<folder>/`, cleared first.
/// With `to_files` Node writes each answer to `target/agreement/<folder>-answers/`
/// (cleared first) and prints only lengths; without it Node prints every answer
/// (the three-argument mode). The run is bounded by [`NODE_BOUND`].
pub fn run_node(folder: &str, cases: &[Vec<u8>], to_files: bool) -> Result<NodeBatch, String> {
    let package_dir = bridge_package()?;
    let (cases_dir, answers_dir) = node_folders(folder);
    clear_folder(&cases_dir)?;
    clear_folder(&answers_dir)?;
    fs::create_dir_all(&cases_dir).map_err(|error| format!("{}: {error}", cases_dir.display()))?;
    for (index, bytes) in cases.iter().enumerate() {
        let file = cases_dir.join(format!("{index}.txt"));
        fs::write(&file, bytes).map_err(|error| format!("{}: {error}", file.display()))?;
    }

    let mut command = clean_command("node");
    command
        .arg(workspace_root().join("scripts/wasm-agreement.mjs"))
        .arg(package_dir)
        .arg(&cases_dir)
        .arg(cases.len().to_string());
    if to_files {
        command.arg(&answers_dir);
    }
    let run = run_bounded(command, None, NODE_BOUND)
        .map_err(|error| format!("The Node run of the compiled bridge: {error}"))?;
    if run.code != Some(0) {
        return Err(format!(
            "The Node run of the compiled bridge failed (exit code {:?}). See scripts/wasm-agreement.mjs.\n{}",
            run.code,
            tail(&run.stderr)
        ));
    }
    let stdout_bytes = run.stdout.len();
    let report = String::from_utf8(run.stdout)
        .map_err(|_| "Node printed text that is not UTF-8".to_owned())?;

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

    let mut inline: Vec<String> = Vec::new();
    let mut lengths: Vec<usize> = Vec::new();
    for (expected_index, line) in lines.enumerate() {
        let (index, rest) = line
            .split_once('\t')
            .ok_or_else(|| format!("bad line from Node: {}", start_of(line)))?;
        let index: usize = index
            .parse()
            .map_err(|_| format!("bad case number in: {}", start_of(line)))?;
        if index != expected_index || index >= cases.len() {
            return Err(format!(
                "Node answered case {index} where {expected_index} was expected"
            ));
        }
        if to_files {
            lengths.push(
                rest.parse()
                    .map_err(|_| format!("bad answer length in: {}", start_of(line)))?,
            );
        } else {
            inline.push(rest.to_owned());
        }
    }
    let answers = if to_files {
        Answers::Files {
            dir: answers_dir,
            lengths,
        }
    } else {
        Answers::Inline(inline)
    };
    let batch = NodeBatch {
        wasm_bytes,
        stdout_bytes,
        answers,
    };
    if batch.len() != cases.len() {
        return Err(format!(
            "Node answered {} of {} cases",
            batch.len(),
            cases.len()
        ));
    }
    Ok(batch)
}
