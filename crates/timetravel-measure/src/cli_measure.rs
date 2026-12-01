//! `cli_measure`: the real `timetravel` executable, measured end to end
//! (NFR3.3, NFR3.4; design PD2 to PD6 of U3).
//!
//! The library and the bridge are timed by the other programs. This one times
//! what a person runs: a fresh process of the **release build** of the tool for
//! every run, the request written to its standard input, the result drained
//! from its standard output and standard error. It builds nothing itself.
//!
//! ```text
//! cargo build --release -p timetravel-cli
//! cargo run --release -p timetravel-measure --bin cli_measure               # cases a, c, e, f, g
//! cargo run --release -p timetravel-measure --bin cli_measure -- --case g   # one case by its letter
//! ```
//!
//! **One measured run.** The clock starts just before the process is spawned.
//! A writer thread writes the request and closes standard input; two reader
//! threads drain standard output and standard error in 64 KiB chunks and keep
//! only a *tally* of each stream (byte count, first byte, last byte, newline
//! count), so the harness never holds a 60 MB result. The clock stops when both
//! readers reached end of file, the process exited and its status was collected.
//!
//! **Every run is checked** before it counts (warm-ups too). A success (cases a,
//! c, e, f) is exit 0, exactly one line on standard output starting with `{`,
//! and an empty standard error. Case g is exit 2, exactly one line on standard
//! error starting with `{` that decodes as `limit-exceeded` with limit name
//! `positions`, and an empty standard output. The byte count must equal that of
//! the first measured run of the case. A run that differs stops the whole
//! measurement, naming the case and the run; nothing is timed from a wrong run.
//! (The tally of standard error also keeps the first 4 KiB of that stream, only
//! so that the one short error line of case g can be decoded; standard output
//! keeps nothing.)
//!
//! **Run counts** are constants of this program, not the ones in
//! `measure/cases.txt` (which are the other programs'): warm-up and measured
//! runs 20 and 200 for the typical request (case a), 3 and 30 for c, e and f,
//! 10 and 100 for g. p50 and p95 are nearest-rank, with the run count printed
//! beside each.
//!
//! **Peak memory** is read in a separate single-run pass per case, never inside
//! the timed runs: `/usr/bin/time -l target/release/timetravel`. Its standard
//! error holds the `time` report and, for case g, the tool's error line, so it
//! is split **by line** (a line starting with `{` is the tool's error line; every
//! other line belongs to the report) and the figure is the integer on the one
//! report line that says `maximum resident set size` (bytes on macOS). The first
//! memory pass is case g: the wrapper must pass the tool's exit status through
//! (2), otherwise this program refuses to continue. The typical request's figure
//! must lie between 1 MiB and 1 GiB, which confirms the unit is bytes.
//!
//! The report is a **baseline**: it prints no met-or-missed verdict and no 50 ms
//! line (the 50 ms target is for the library and the bridge, not the tool). It
//! is not part of `scripts/check.sh` (NFR3.5). Standard library and the
//! workspace's contract crate only.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use timetravel_contract::{ErrorCode, Outcome, decode_outcome};

// The case-list reader and the nearest-rank percentile, shared with the timing program.
#[path = "shared.rs"]
mod shared;
use shared::{CASE_LIST, Case, nearest_rank, parse_cases};

/// The command that builds the program under test (this program builds nothing).
const BUILD_COMMAND: &str = "cargo build --release -p timetravel-cli";
/// The release build of the tool, below the repository root.
const TOOL: &str = "target/release/timetravel";
/// The wrapper that reports the peak resident set size.
const TIME_PROGRAM: &str = "/usr/bin/time";
/// The label of the peak-memory line of `time -l`.
const RSS_LABEL: &str = "maximum resident set size";
/// The size of one read from a stream (NFR3.3).
const CHUNK: usize = 64 * 1024;
/// How much of standard error a timed run keeps, to decode case g's one short line.
const TIMED_STDERR_HEAD: usize = 4 * 1024;
/// How much of standard error a memory pass keeps: the whole `time` report and the error line.
const MEMORY_STDERR_HEAD: usize = 256 * 1024;
const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

/// What a case's outcome must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    /// Exit 0, one result line on standard output, standard error empty.
    Success,
    /// Exit 2, one `limit-exceeded` line on standard error, standard output empty.
    Refusal,
}

impl Expect {
    fn exit_code(self) -> i32 {
        match self {
            Self::Success => 0,
            Self::Refusal => 2,
        }
    }
}

/// One case's description and run counts (NFR3.4), fixed here.
#[derive(Debug, PartialEq, Eq)]
struct Plan {
    letter: &'static str,
    what: &'static str,
    expect: Expect,
    warm_up: usize,
    runs: usize,
}

/// The cases this program measures, in report order.
const PLANS: [Plan; 5] = [
    Plan {
        letter: "a",
        what: "typical request: two bars, 120 BPM, 4/4 grouped 1+1+1+1, 48 kHz, divisions 2 to 6",
        expect: Expect::Success,
        warm_up: 20,
        runs: 200,
    },
    Plan {
        letter: "c",
        what: "200,000 positions alone: one bar, 192 kHz, division 50,000",
        expect: Expect::Success,
        warm_up: 3,
        runs: 30,
    },
    Plan {
        letter: "e",
        what: "largest ruler: 10,000 bars of 32/4 as 32 single beats, no divisions (320,000 entries)",
        expect: Expect::Success,
        warm_up: 3,
        runs: 30,
    },
    Plan {
        letter: "f",
        what: "combined maximum: 10,000 bars of 4/4, 48 kHz, division 5 (200,000 positions)",
        expect: Expect::Success,
        warm_up: 3,
        runs: 30,
    },
    Plan {
        letter: "g",
        what: "refused for size: case f with division 6 (240,000 positions, nothing expanded)",
        expect: Expect::Refusal,
        warm_up: 10,
        runs: 100,
    },
];

/// A plan with the request file that `measure/cases.txt` names for its letter.
#[derive(Debug)]
struct Job {
    plan: &'static Plan,
    file: String,
}

/// Pairs every plan with its case in the list: only the letter and the file name
/// are taken from the list, never its warm-up or run counts (PD2).
fn plan_jobs(cases: &[Case]) -> Result<Vec<Job>, String> {
    PLANS
        .iter()
        .map(|plan| {
            cases
                .iter()
                .find(|case| case.letter == plan.letter)
                .map(|case| Job {
                    plan,
                    file: case.file.clone(),
                })
                .ok_or_else(|| format!("no case {} in {CASE_LIST}", plan.letter))
        })
        .collect()
}

/// The order of the memory passes: case g first (it alone shows whether the
/// wrapper passes the tool's exit status through), then the typical request (it
/// confirms the unit), then the other chosen cases. Cases g and a are always
/// included, because those two checks guard every figure.
fn memory_order(chosen: &[&str]) -> Vec<&'static str> {
    let mut order = vec!["g", "a"];
    for letter in ["c", "e", "f"] {
        if chosen.contains(&letter) {
            order.push(letter);
        }
    }
    order
}

// ---- the stream tally ----------------------------------------------------------------

/// What is kept of one stream: counts only, plus a short head for decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Tally {
    count: u64,
    first: Option<u8>,
    last: Option<u8>,
    newlines: u64,
    head: Vec<u8>,
    head_cap: usize,
}

impl Tally {
    fn new(head_cap: usize) -> Self {
        Self {
            count: 0,
            first: None,
            last: None,
            newlines: 0,
            head: Vec::new(),
            head_cap,
        }
    }

    fn add(&mut self, chunk: &[u8]) {
        let (Some(first), Some(last)) = (chunk.first(), chunk.last()) else {
            return;
        };
        self.first.get_or_insert(*first);
        self.last = Some(*last);
        self.count += chunk.len() as u64;
        self.newlines += chunk.iter().filter(|byte| **byte == b'\n').count() as u64;
        let room = self.head_cap.saturating_sub(self.head.len());
        self.head.extend_from_slice(&chunk[..room.min(chunk.len())]);
    }
}

/// Reads a stream to its end in 64 KiB chunks, keeping only the tally.
fn drain(mut stream: impl Read, head_cap: usize) -> io::Result<Tally> {
    let mut tally = Tally::new(head_cap);
    let mut buffer = vec![0u8; CHUNK];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => return Ok(tally),
            Ok(read) => tally.add(&buffer[..read]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

// ---- running a process --------------------------------------------------------------

/// What a finished process left: its exit code and the tally of each stream.
#[derive(Debug, Clone)]
struct RunOutput {
    code: Option<i32>,
    stdout: Tally,
    stderr: Tally,
}

/// Starts `command` with all three streams piped, writes `request` to standard
/// input from one thread and drains both outputs from two others, then collects
/// the exit status. Returns the output and the elapsed time from just before the
/// spawn to the collected status.
fn execute(
    mut command: Command,
    request: &[u8],
    stderr_head: usize,
) -> Result<(RunOutput, Duration), String> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let started = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot start {:?}: {error}", command.get_program()))?;
    let (Some(stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("the process has no piped stream".to_owned());
    };
    let (written, out, err) = thread::scope(|scope| {
        let writer = scope.spawn(move || {
            let mut stdin = stdin;
            stdin.write_all(request)
            // `stdin` is dropped here, which closes it.
        });
        let out = scope.spawn(move || drain(stdout, 0));
        let err = scope.spawn(move || drain(stderr, stderr_head));
        (writer.join(), out.join(), err.join())
    });
    let status = child.wait();
    let elapsed = started.elapsed();
    let status = status.map_err(|error| format!("cannot collect the exit status: {error}"))?;
    written
        .map_err(|_| "the writer thread panicked".to_owned())?
        .map_err(|error| format!("cannot write the request: {error}"))?;
    let stdout = out
        .map_err(|_| "a reader thread panicked".to_owned())?
        .map_err(|error| format!("cannot read standard output: {error}"))?;
    let stderr = err
        .map_err(|_| "a reader thread panicked".to_owned())?
        .map_err(|error| format!("cannot read standard error: {error}"))?;
    Ok((
        RunOutput {
            code: status.code(),
            stdout,
            stderr,
        },
        elapsed,
    ))
}

// ---- checking a run -----------------------------------------------------------------

/// Requires the tally to be exactly one line: one newline, the last byte, and
/// the first byte `{`.
fn check_one_line(stream: &str, tally: &Tally) -> Result<(), String> {
    if tally.count == 0 {
        return Err(format!("{stream} is empty, expected one line"));
    }
    if tally.newlines != 1 || tally.last != Some(b'\n') {
        return Err(format!(
            "{stream} is not exactly one line ({} newlines, last byte {:?})",
            tally.newlines, tally.last
        ));
    }
    if tally.first != Some(b'{') {
        return Err(format!(
            "{stream} does not start with `{{` (first byte {:?})",
            tally.first
        ));
    }
    Ok(())
}

/// Requires `line` (with or without its newline) to decode as the size refusal:
/// `limit-exceeded` with limit name `positions`.
fn check_error_line(line: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(line).map_err(|_| "the error line is not UTF-8".to_owned())?;
    let text = text.strip_suffix('\n').unwrap_or(text);
    match decode_outcome(text) {
        Ok(Outcome::Error(error)) => {
            if error.code != ErrorCode::LimitExceeded {
                return Err(format!("the error line has code {:?}", error.code));
            }
            match &error.limit {
                Some(limit) if limit.name == "positions" => Ok(()),
                other => Err(format!(
                    "the refusal names limit {:?}, expected \"positions\"",
                    other.as_ref().map(|limit| limit.name.as_str())
                )),
            }
        }
        Ok(Outcome::GridResult(_)) => Err("the line is a result, expected an error".to_owned()),
        Err(error) => Err(format!("the line does not decode: {error:?}")),
    }
}

/// The per-run check of PD4. `baseline` is the byte count of the first measured
/// run of the case (none while that run is being checked, and for warm-ups).
/// Returns the byte count of the stream that holds the output.
fn check_run(expect: Expect, run: &RunOutput, baseline: Option<u64>) -> Result<u64, String> {
    let (name, stream, other_name, other) = match expect {
        Expect::Success => (
            "standard output",
            &run.stdout,
            "standard error",
            &run.stderr,
        ),
        Expect::Refusal => (
            "standard error",
            &run.stderr,
            "standard output",
            &run.stdout,
        ),
    };
    if run.code != Some(expect.exit_code()) {
        return Err(format!(
            "exit status {:?}, expected {}",
            run.code,
            expect.exit_code()
        ));
    }
    if other.count != 0 {
        return Err(format!(
            "{other_name} holds {} bytes, expected none",
            other.count
        ));
    }
    check_one_line(name, stream)?;
    if expect == Expect::Refusal {
        if stream.count as usize != stream.head.len() {
            return Err(format!(
                "the error line is {} bytes, too long to be the refusal",
                stream.count
            ));
        }
        check_error_line(&stream.head)?;
    }
    if let Some(expected) = baseline
        && stream.count != expected
    {
        return Err(format!(
            "{name} holds {} bytes, the first measured run had {expected}",
            stream.count
        ));
    }
    Ok(stream.count)
}

// ---- the peak-memory pass -----------------------------------------------------------

/// The lines of the wrapper's standard error, split by line (never at the first newline).
#[derive(Debug, PartialEq, Eq)]
struct StderrSplit<'a> {
    /// Lines starting with `{`: the tool's own error line.
    tool: Vec<&'a str>,
    /// Every other line: the `time` report.
    report: Vec<&'a str>,
}

fn split_stderr(text: &str) -> StderrSplit<'_> {
    let (tool, report) = text.lines().partition(|line| line.starts_with('{'));
    StderrSplit { tool, report }
}

/// The figure on the one report line that says `maximum resident set size`.
fn parse_peak(report: &[&str]) -> Result<u64, String> {
    let mut lines = report.iter().filter(|line| line.contains(RSS_LABEL));
    let line = lines
        .next()
        .ok_or_else(|| format!("the time report has no `{RSS_LABEL}` line"))?;
    if lines.next().is_some() {
        return Err(format!(
            "the time report has more than one `{RSS_LABEL}` line"
        ));
    }
    line.split_whitespace()
        .next()
        .and_then(|figure| figure.parse::<u64>().ok())
        .ok_or_else(|| format!("no whole number on the `{RSS_LABEL}` line: {line:?}"))
}

/// The unit check: the typical request's peak must be at least 1 MiB and below
/// 1 GiB, which a figure in kilobytes or pages for a process of this size is not.
fn check_byte_unit(peak: u64) -> Result<(), String> {
    if (MIB..GIB).contains(&peak) {
        Ok(())
    } else {
        Err(format!(
            "the typical request's peak is {peak}, outside 1 MiB to 1 GiB; the unit is probably not bytes"
        ))
    }
}

/// What a memory pass found.
#[derive(Debug, PartialEq, Eq)]
struct MemoryReading {
    peak_bytes: u64,
    /// The bytes of the one result or error line, newline included.
    output_bytes: u64,
}

/// Reads one `time -l` pass. The exit code and the tool's own output are
/// checked apart from the report (PD6).
fn interpret_memory_run(expect: Expect, run: &RunOutput) -> Result<MemoryReading, String> {
    if run.code != Some(expect.exit_code()) {
        return Err(format!(
            "the wrapper exited with {:?}, expected the tool's own {}; refusing to continue, because a wrapper that does not pass the tool's exit status through cannot be trusted",
            run.code,
            expect.exit_code()
        ));
    }
    match expect {
        Expect::Success => check_one_line("standard output", &run.stdout)?,
        Expect::Refusal => {
            if run.stdout.count != 0 {
                return Err(format!(
                    "standard output holds {} bytes, expected none",
                    run.stdout.count
                ));
            }
        }
    }
    if run.stderr.count as usize != run.stderr.head.len() {
        return Err("standard error is longer than the time report can be".to_owned());
    }
    let text = std::str::from_utf8(&run.stderr.head)
        .map_err(|_| "standard error is not UTF-8".to_owned())?;
    let split = split_stderr(text);
    let output_bytes = match (expect, split.tool.as_slice()) {
        (Expect::Success, []) => run.stdout.count,
        (Expect::Success, lines) => {
            return Err(format!(
                "a success wrote {} line(s) of its own to standard error",
                lines.len()
            ));
        }
        (Expect::Refusal, [line]) => {
            check_error_line(line.as_bytes())?;
            line.len() as u64 + 1
        }
        (Expect::Refusal, lines) => {
            return Err(format!(
                "the refusal wrote {} error line(s) to standard error, expected exactly one",
                lines.len()
            ));
        }
    };
    Ok(MemoryReading {
        peak_bytes: parse_peak(&split.report)?,
        output_bytes,
    })
}

fn memory_pass(tool: &Path, plan: &Plan, request: &[u8]) -> Result<MemoryReading, String> {
    let mut command = Command::new(TIME_PROGRAM);
    command.arg("-l").arg(tool);
    let (run, _) = execute(command, request, MEMORY_STDERR_HEAD)?;
    interpret_memory_run(plan.expect, &run)
        .map_err(|message| format!("case {} peak memory: {message}", plan.letter))
}

// ---- the timed runs -----------------------------------------------------------------

/// The percentiles of the samples, nearest rank.
fn percentiles(mut samples: Vec<Duration>) -> Result<(Duration, Duration), String> {
    samples.sort_unstable();
    let p50 = nearest_rank(&samples, 50).ok_or("no samples")?;
    let p95 = nearest_rank(&samples, 95).ok_or("no samples")?;
    Ok((p50, p95))
}

/// What the timed runs of one case found.
struct Timed {
    response_bytes: u64,
    p50: Duration,
    p95: Duration,
}

fn time_case(tool: &Path, plan: &Plan, request: &[u8]) -> Result<Timed, String> {
    let one = || -> Result<(RunOutput, Duration), String> {
        execute(Command::new(tool), request, TIMED_STDERR_HEAD)
    };
    for number in 1..=plan.warm_up {
        let (run, _) =
            one().map_err(|m| format!("case {} warm-up run {number}: {m}", plan.letter))?;
        check_run(plan.expect, &run, None)
            .map_err(|m| format!("case {} warm-up run {number}: {m}", plan.letter))?;
    }
    let mut baseline = None;
    let mut samples = Vec::with_capacity(plan.runs);
    for number in 1..=plan.runs {
        let (run, elapsed) =
            one().map_err(|m| format!("case {} run {number}: {m}", plan.letter))?;
        let bytes = check_run(plan.expect, &run, baseline)
            .map_err(|m| format!("case {} run {number}: {m}", plan.letter))?;
        baseline.get_or_insert(bytes);
        samples.push(elapsed);
    }
    let (p50, p95) = percentiles(samples)?;
    Ok(Timed {
        response_bytes: baseline.ok_or("no measured run")?,
        p50,
        p95,
    })
}

// ---- the report ---------------------------------------------------------------------

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// The first line of a command's standard output, or a note that it is not reported.
fn command_line(program: &str, arguments: &[&str]) -> String {
    Command::new(program)
        .args(arguments)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "not reported".to_owned())
}

/// The machine, as far as the standard library and one system query tell (the
/// same read as the timing program).
fn machine() -> String {
    let cpu = Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    format!(
        "{} ({} {})",
        cpu.unwrap_or_else(|| "CPU not reported".to_owned()),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

/// The fixed report layout of NFR3.8 (the rows of the timing program's report),
/// with the macOS and Rust version rows added, labelled baseline, with no verdict.
struct Report {
    request: String,
    case: String,
    expect: Expect,
    response_bytes: u64,
    machine: String,
    macos: String,
    rust: String,
    warm_up: usize,
    runs: usize,
    p50: Duration,
    p95: Duration,
    peak_bytes: u64,
}

impl Report {
    fn render(&self) -> String {
        let build = if cfg!(debug_assertions) {
            "tool: release; this measuring program is a debug build (not a valid measurement; run with --release)"
        } else {
            "release (the tool is target/release/timetravel, built with cargo build --release -p timetravel-cli)"
        };
        let response = match self.expect {
            Expect::Success => format!(
                "{} bytes on standard output, including the final newline (grid-result)",
                self.response_bytes
            ),
            Expect::Refusal => format!(
                "{} bytes on standard error, including the final newline (error: limit-exceeded, positions)",
                self.response_bytes
            ),
        };
        let rows = [
            "TimeTravel measurement report (NFR3.8)".to_owned(),
            "Measured:      the real timetravel executable, end to end: a fresh process per run, the request on standard input, both output streams drained".to_owned(),
            format!("Request:       {}", self.request),
            format!("Case:          {}", self.case),
            "Status:        baseline (NFR3.3): no target and no verdict for the command line tool".to_owned(),
            "Wide path:     not applicable (the executable is the ordinary build)".to_owned(),
            format!("Response:      {response}"),
            format!("Machine:       {}", self.machine),
            format!("macOS:         {}", self.macos),
            format!("Rust:          {}", self.rust),
            "Browser:       not applicable (native program)".to_owned(),
            format!("Build:         {build}"),
            "Clock:         std::time::Instant (monotonic), from just before the spawn to the exit status and the end of both streams".to_owned(),
            format!(
                "Runs:          warm-up {} (discarded), measured {}",
                self.warm_up, self.runs
            ),
            "Start-up:      included in every run (each run is a new process)".to_owned(),
            format!(
                "p50:           {:.3} ms (nearest rank, {} measured runs)",
                milliseconds(self.p50),
                self.runs
            ),
            format!(
                "p95:           {:.3} ms (nearest rank, {} measured runs)",
                milliseconds(self.p95),
                self.runs
            ),
            format!(
                "Memory:        peak resident set size of the timetravel process {} bytes ({:.1} MiB), one separate run under /usr/bin/time -l",
                self.peak_bytes,
                self.peak_bytes as f64 / MIB as f64
            ),
            "Frame rate:    not measured by this tool".to_owned(),
            "Target 60 FPS (zoom frame rate): not measured by this tool".to_owned(),
            "Note: the tool builds the whole result before it writes; the figures are a baseline for later work (NFR3.6).".to_owned(),
        ];
        rows.join("\n")
    }
}

// ---- the command line and the main flow ------------------------------------------------

/// `Ok(None)` measures every case; `Ok(Some(letter))` one.
fn parse_arguments(arguments: &[String]) -> Result<Option<String>, String> {
    let usage = || {
        let letters: Vec<&str> = PLANS.iter().map(|plan| plan.letter).collect();
        format!(
            "usage: cli_measure [--case <letter: {}>]",
            letters.join(", ")
        )
    };
    match arguments {
        [] => Ok(None),
        [flag, letter] if flag == "--case" => {
            if PLANS.iter().any(|plan| plan.letter == letter) {
                Ok(Some(letter.clone()))
            } else {
                Err(format!(
                    "case {letter} is not measured by this program. {}",
                    usage()
                ))
            }
        }
        _ => Err(usage()),
    }
}

fn read_request(root: &Path, job: &Job) -> Result<String, String> {
    let path = root.join("measure").join(&job.file);
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text.trim().to_owned())
}

fn run(arguments: &[String]) -> Result<String, String> {
    let only = parse_arguments(arguments)?;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tool = root.join(TOOL);
    if !tool.is_file() {
        return Err(format!(
            "{} does not exist. This program builds nothing; build the tool first from the repository root: {BUILD_COMMAND}",
            tool.display()
        ));
    }
    if !Path::new(TIME_PROGRAM).is_file() {
        return Err(format!("{TIME_PROGRAM} is needed for the peak memory"));
    }
    let list_path = root.join(CASE_LIST);
    let list = fs::read_to_string(&list_path)
        .map_err(|error| format!("{}: {error}", list_path.display()))?;
    let jobs = plan_jobs(&parse_cases(&list)?)?;
    let chosen: Vec<&Job> = jobs
        .iter()
        .filter(|job| {
            only.as_deref()
                .is_none_or(|letter| letter == job.plan.letter)
        })
        .collect();
    let letters: Vec<&str> = chosen.iter().map(|job| job.plan.letter).collect();
    let job_of = |letter: &str| {
        jobs.iter()
            .find(|job| job.plan.letter == letter)
            .ok_or_else(|| format!("no case {letter}"))
    };

    // Peak memory first: case g (the exit status must come through the wrapper),
    // then the typical request (the unit), then the other chosen cases.
    let mut memory = BTreeMap::new();
    for letter in memory_order(&letters) {
        let job = job_of(letter)?;
        let request = read_request(&root, job)?;
        eprintln!("cli_measure: peak memory, case {letter}");
        let reading = memory_pass(&tool, job.plan, request.as_bytes())?;
        if letter == "a" {
            check_byte_unit(reading.peak_bytes)?;
        }
        memory.insert(letter, reading);
    }

    let machine = machine();
    let macos = command_line("sw_vers", &["-productVersion"]);
    let rust = command_line("rustc", &["--version"]);
    let mut reports = Vec::new();
    for job in chosen {
        let plan = job.plan;
        let request = read_request(&root, job)?;
        eprintln!(
            "cli_measure: case {}, warm-up {}, measured {}",
            plan.letter, plan.warm_up, plan.runs
        );
        let timed = time_case(&tool, plan, request.as_bytes())?;
        let reading = memory
            .get(plan.letter)
            .ok_or_else(|| format!("case {} has no memory pass", plan.letter))?;
        if reading.output_bytes != timed.response_bytes {
            return Err(format!(
                "case {}: the memory pass saw {} bytes of output, the timed runs {}",
                plan.letter, reading.output_bytes, timed.response_bytes
            ));
        }
        reports.push(
            Report {
                request: format!(
                    "measure/{} ({} bytes of request text)",
                    job.file,
                    request.len()
                ),
                case: format!("{} - {}", plan.letter, plan.what),
                expect: plan.expect,
                response_bytes: timed.response_bytes,
                machine: machine.clone(),
                macos: macos.clone(),
                rust: rust.clone(),
                warm_up: plan.warm_up,
                runs: plan.runs,
                p50: timed.p50,
                p95: timed.p95,
                peak_bytes: reading.peak_bytes,
            }
            .render(),
        );
    }
    Ok(reports.join("\n\n"))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(report) => {
            println!("{report}");
            // A baseline, never a failure code (NFR3.5).
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("cli_measure: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timetravel_contract::{ContractError, encode_error};

    fn tally_of(bytes: &[u8]) -> Tally {
        let mut tally = Tally::new(TIMED_STDERR_HEAD);
        tally.add(bytes);
        tally
    }

    fn empty() -> Tally {
        Tally::new(TIMED_STDERR_HEAD)
    }

    fn refusal_line() -> String {
        format!("{}\n", encode_error(&ContractError::positions_limit()))
    }

    fn success_run() -> RunOutput {
        RunOutput {
            code: Some(0),
            stdout: tally_of(b"{\"kind\":\"grid-result\"}\n"),
            stderr: empty(),
        }
    }

    fn refusal_run() -> RunOutput {
        RunOutput {
            code: Some(2),
            stdout: empty(),
            stderr: tally_of(refusal_line().as_bytes()),
        }
    }

    const REPORT: &str = "        0.01 real         0.00 user         0.00 sys\n  49430528  maximum resident set size\n         0  average shared memory size\n      3000  page reclaims\n";

    fn memory_run(code: i32, stdout: Tally, stderr_text: &str) -> RunOutput {
        RunOutput {
            code: Some(code),
            stdout,
            stderr: tally_of(stderr_text.as_bytes()),
        }
    }

    #[test]
    fn stderr_is_split_by_line_and_a_success_has_only_report_lines() {
        let split = split_stderr(REPORT);
        assert!(split.tool.is_empty());
        assert_eq!(split.report.len(), 4);
        assert_eq!(
            split.report[0].trim(),
            "0.01 real         0.00 user         0.00 sys"
        );
    }

    #[test]
    fn stderr_of_case_g_has_one_error_line_before_the_report() {
        let text = format!("{}{REPORT}", refusal_line());
        let split = split_stderr(&text);
        assert_eq!(split.tool.len(), 1);
        assert!(split.tool[0].starts_with('{'));
        assert_eq!(split.report.len(), 4);
        // The first report line survives: nothing was split at the first newline.
        assert!(split.report[0].contains("real"));
    }

    #[test]
    fn the_peak_is_read_from_the_label_exactly_once() {
        let split = split_stderr(REPORT);
        assert_eq!(parse_peak(&split.report), Ok(49_430_528));
    }

    #[test]
    fn a_missing_or_repeated_label_or_a_non_number_is_refused() {
        assert!(parse_peak(&["  1  average shared memory size"]).is_err());
        let twice = [
            "  49430528  maximum resident set size",
            "  49430528  maximum resident set size",
        ];
        assert!(parse_peak(&twice).is_err());
        assert!(parse_peak(&["  lots  maximum resident set size"]).is_err());
    }

    #[test]
    fn the_byte_unit_check_rejects_kilobyte_like_and_huge_figures() {
        assert!(check_byte_unit(49_430_528).is_ok());
        assert!(check_byte_unit(MIB).is_ok());
        assert!(check_byte_unit(4096).is_err());
        assert!(check_byte_unit(MIB - 1).is_err());
        assert!(check_byte_unit(GIB).is_err());
    }

    #[test]
    fn the_tally_counts_across_chunk_boundaries() {
        let mut tally = Tally::new(8);
        tally.add(b"{ab");
        tally.add(b"");
        tally.add(b"\ncd");
        tally.add(b"\n");
        assert_eq!(tally.count, 7);
        assert_eq!(tally.first, Some(b'{'));
        assert_eq!(tally.last, Some(b'\n'));
        assert_eq!(tally.newlines, 2);
        assert_eq!(tally.head, b"{ab\ncd\n");
        // The head keeps no more than its cap.
        tally.add(b"0123456789");
        assert_eq!(tally.head.len(), 8);
        assert_eq!(tally.count, 17);
    }

    /// A reader that returns at most `step` bytes per read.
    struct Dribble<'a> {
        data: &'a [u8],
        step: usize,
    }

    impl Read for Dribble<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let take = self.step.min(self.data.len()).min(buffer.len());
            buffer[..take].copy_from_slice(&self.data[..take]);
            self.data = &self.data[take..];
            Ok(take)
        }
    }

    #[test]
    fn draining_in_small_reads_gives_the_same_tally_as_one_chunk() {
        let data = b"{\"a\":1}\n";
        let whole = drain(Dribble { data, step: 1000 }, 16).expect("drained");
        let bits = drain(Dribble { data, step: 3 }, 16).expect("drained");
        assert_eq!(whole, bits);
        assert_eq!(whole.count, 8);
        assert_eq!(whole.newlines, 1);
        let nothing = drain(Dribble { data: b"", step: 3 }, 16).expect("drained");
        assert_eq!(
            (nothing.count, nothing.first, nothing.last),
            (0, None, None)
        );
    }

    #[test]
    fn a_right_success_and_a_right_refusal_pass_and_give_their_byte_counts() {
        let success = success_run();
        assert_eq!(check_run(Expect::Success, &success, None), Ok(23));
        assert_eq!(check_run(Expect::Success, &success, Some(23)), Ok(23));
        let refusal = refusal_run();
        let length = refusal_line().len() as u64;
        assert_eq!(check_run(Expect::Refusal, &refusal, None), Ok(length));
    }

    #[test]
    fn a_wrong_run_is_refused() {
        // Wrong exit code.
        let mut run = success_run();
        run.code = Some(1);
        assert!(check_run(Expect::Success, &run, None).is_err());
        let mut run = refusal_run();
        run.code = Some(0);
        assert!(check_run(Expect::Refusal, &run, None).is_err());
        // Output on the wrong stream.
        let mut run = success_run();
        run.stderr = tally_of(b"{}\n");
        assert!(check_run(Expect::Success, &run, None).is_err());
        let mut run = refusal_run();
        run.stdout = tally_of(b"{}\n");
        assert!(check_run(Expect::Refusal, &run, None).is_err());
        // Two lines, or a line that does not start with `{`.
        let mut run = success_run();
        run.stdout = tally_of(b"{}\n{}\n");
        assert!(check_run(Expect::Success, &run, None).is_err());
        let mut run = success_run();
        run.stdout = tally_of(b"x{}\n");
        assert!(check_run(Expect::Success, &run, None).is_err());
        let mut run = success_run();
        run.stdout = tally_of(b"{}");
        assert!(check_run(Expect::Success, &run, None).is_err());
        // A different byte count from the first measured run.
        assert!(check_run(Expect::Success, &success_run(), Some(24)).is_err());
    }

    #[test]
    fn the_refusal_line_must_be_limit_exceeded_on_positions() {
        assert!(check_error_line(refusal_line().as_bytes()).is_ok());
        let other = encode_error(&ContractError::sample_rate_limit());
        assert!(check_error_line(other.as_bytes()).is_err());
        let not_a_limit = encode_error(&ContractError::not_json());
        assert!(check_error_line(not_a_limit.as_bytes()).is_err());
        assert!(check_error_line(b"{\"kind\":\"grid-result\"}").is_err());
        assert!(check_error_line(b"not json").is_err());
        // A run on standard error that is another limit is refused as case g.
        let mut run = refusal_run();
        run.stderr = tally_of(format!("{other}\n").as_bytes());
        assert!(check_run(Expect::Refusal, &run, None).is_err());
    }

    #[test]
    fn a_memory_pass_of_case_g_needs_the_exit_status_two_and_one_error_line() {
        let text = format!("{}{REPORT}", refusal_line());
        let good = memory_run(2, empty(), &text);
        let reading = interpret_memory_run(Expect::Refusal, &good).expect("a good pass");
        assert_eq!(reading.peak_bytes, 49_430_528);
        assert_eq!(reading.output_bytes, refusal_line().len() as u64);
        // A wrapper that returns 0 is refused.
        let zero = memory_run(0, empty(), &text);
        assert!(
            interpret_memory_run(Expect::Refusal, &zero)
                .expect_err("refused")
                .contains("exit status")
        );
        // No error line, two error lines, or output on standard output.
        assert!(interpret_memory_run(Expect::Refusal, &memory_run(2, empty(), REPORT)).is_err());
        let twice = format!("{}{}{REPORT}", refusal_line(), refusal_line());
        assert!(interpret_memory_run(Expect::Refusal, &memory_run(2, empty(), &twice)).is_err());
        assert!(
            interpret_memory_run(Expect::Refusal, &memory_run(2, tally_of(b"{}\n"), &text))
                .is_err()
        );
    }

    #[test]
    fn a_memory_pass_of_a_success_has_no_error_line_of_its_own() {
        let stdout = tally_of(b"{\"kind\":\"grid-result\"}\n");
        let good = memory_run(0, stdout.clone(), REPORT);
        let reading = interpret_memory_run(Expect::Success, &good).expect("a good pass");
        assert_eq!(reading.output_bytes, 23);
        let with_error = format!("{}{REPORT}", refusal_line());
        assert!(
            interpret_memory_run(Expect::Success, &memory_run(0, stdout.clone(), &with_error))
                .is_err()
        );
        assert!(interpret_memory_run(Expect::Success, &memory_run(2, stdout, REPORT)).is_err());
    }

    #[test]
    fn the_run_counts_are_the_constants_whatever_the_case_file_says() {
        let list = "a|a.json|grid-result|1|2|x\nb|b.json|grid-result|1|2|x\nc|c.json|grid-result|1|2|x\nd|d.json|grid-result|1|2|x\ne|e.json|grid-result|1|2|x\nf|f.json|grid-result|1|2|x\ng|g.json|error|1|2|x";
        let jobs = plan_jobs(&parse_cases(list).expect("parses")).expect("planned");
        let counts: Vec<(&str, &str, usize, usize)> = jobs
            .iter()
            .map(|job| {
                (
                    job.plan.letter,
                    job.file.as_str(),
                    job.plan.warm_up,
                    job.plan.runs,
                )
            })
            .collect();
        assert_eq!(
            counts,
            [
                ("a", "a.json", 20, 200),
                ("c", "c.json", 3, 30),
                ("e", "e.json", 3, 30),
                ("f", "f.json", 3, 30),
                ("g", "g.json", 10, 100),
            ]
        );
        // A case missing from the list is an error, not a skipped case.
        assert!(plan_jobs(&parse_cases("a|a.json|grid-result|1|2|x").expect("parses")).is_err());
    }

    #[test]
    fn the_repository_case_list_has_every_measured_letter() {
        let list = fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(CASE_LIST),
        )
        .expect("measure/cases.txt is readable");
        let jobs = plan_jobs(&parse_cases(&list).expect("parses")).expect("planned");
        assert_eq!(jobs.len(), 5);
        for job in &jobs {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../measure")
                .join(&job.file);
            assert!(path.is_file(), "{} is missing", path.display());
        }
    }

    #[test]
    fn the_first_memory_pass_is_case_g_then_the_typical_request() {
        assert_eq!(memory_order(&["f"]), ["g", "a", "f"]);
        assert_eq!(
            memory_order(&["a", "c", "e", "f", "g"]),
            ["g", "a", "c", "e", "f"]
        );
        assert_eq!(memory_order(&["g"]), ["g", "a"]);
    }

    #[test]
    fn percentiles_are_nearest_rank_over_the_sorted_samples() {
        let samples: Vec<Duration> = (1..=20u64).rev().map(Duration::from_micros).collect();
        assert_eq!(
            percentiles(samples),
            Ok((Duration::from_micros(10), Duration::from_micros(19)))
        );
        assert!(percentiles(Vec::new()).is_err());
    }

    #[test]
    fn the_report_is_a_baseline_with_no_verdict_and_both_versions() {
        let report = Report {
            request: "measure/x.json (1 bytes of request text)".to_owned(),
            case: "a - typical".to_owned(),
            expect: Expect::Success,
            response_bytes: 23,
            machine: "m".to_owned(),
            macos: "26.0".to_owned(),
            rust: "rustc 1.93.1".to_owned(),
            warm_up: 20,
            runs: 200,
            p50: Duration::from_millis(3),
            p95: Duration::from_millis(60),
            peak_bytes: 49_430_528,
        }
        .render();
        assert!(report.contains("baseline"));
        assert!(report.contains("macOS:         26.0"));
        assert!(report.contains("Rust:          rustc 1.93.1"));
        assert!(report.contains("warm-up 20 (discarded), measured 200"));
        assert!(report.contains("p95:           60.000 ms (nearest rank, 200 measured runs)"));
        assert!(report.contains("49430528 bytes (47.1 MiB)"));
        assert!(!report.contains("Target 50 ms"));
        assert!(!report.contains("missed"));
        assert!(!report.contains(" met"));
    }

    #[test]
    fn the_command_line_picks_one_measured_case_or_all() {
        assert_eq!(parse_arguments(&[]), Ok(None));
        assert_eq!(
            parse_arguments(&["--case".to_owned(), "g".to_owned()]),
            Ok(Some("g".to_owned()))
        );
        // Cases b and d are measured by the other programs.
        assert!(parse_arguments(&["--case".to_owned(), "b".to_owned()]).is_err());
        assert!(parse_arguments(&["--case".to_owned(), "d".to_owned()]).is_err());
        assert!(parse_arguments(&["--all".to_owned()]).is_err());
    }
}
