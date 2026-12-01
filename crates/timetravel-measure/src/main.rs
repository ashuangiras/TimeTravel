//! The native timing program (NFR3.2, NFR3.4, NFR3.5, NFR3.8).
//!
//! Times the whole text-in, text-out path of the public engine entry for the
//! measurement cases a to g of NFR3.4 (`measure/cases.txt` lists them, and the
//! browser measurement page reads the same list): decode the request text, run
//! `EngineApi`, serialize the result text. A fixed number of warm-up calls are
//! discarded, then a fixed number of measured calls are each timed with the
//! standard library's monotonic clock, and the run counts, p50 and p95
//! (nearest-rank on the sorted samples) are printed in the fixed report layout
//! the browser measurement page and the frame-rate script also print, with the
//! encoded response size of the case.
//!
//! Case b is case a with the engine's wide arithmetic path forced; it needs the
//! test-only `force-wide` feature of this program, and in a build with that
//! feature only case b is measured (the engine would otherwise take the wide path
//! in every case).
//!
//! It is not a gate and not part of `scripts/check.sh`: a missed target is
//! reported, never turned into a failure code. It uses only the standard
//! library and the workspace's own crates.
//!
//! ```text
//! cargo run --release -p timetravel-measure                    # case a, the typical request
//! cargo run --release -p timetravel-measure -- --case c        # one case by its letter
//! cargo run --release -p timetravel-measure -- --case c --once # one request only (for peak memory)
//! cargo run --release -p timetravel-measure -- --all           # every case this build can measure
//! cargo run --release -p timetravel-measure --features force-wide --target-dir target/measure-native-wide -- --case b
//! ```
//!
//! Peak process memory is not readable without unsafe code or a system library, so
//! it is read from outside: run one process per case under `/usr/bin/time -l` and
//! take "maximum resident set size" (bytes on macOS).

use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

use timetravel_contract::encode_outcome;
use timetravel_engine::api::answer_encoded;
use timetravel_engine::exact::WIDE_FORCED;

/// The engine's speed target, in milliseconds (NFR3), at the 95th percentile.
const TARGET_P95_MS: f64 = 50.0;
/// The list of cases, shared with the browser measurement page.
const CASE_LIST: &str = "measure/cases.txt";

/// One measurement case, from a line of `measure/cases.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Case {
    letter: String,
    file: String,
    /// `grid-result` or `error`.
    expect: String,
    warm_up: usize,
    runs: usize,
    what: String,
}

/// Parses the case list: `letter|file|expect|warm-up|runs|what`, blank lines and
/// lines starting with `#` ignored.
fn parse_cases(text: &str) -> Result<Vec<Case>, String> {
    let mut cases = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.splitn(6, '|').collect();
        let [letter, file, expect, warm_up, runs, what] = parts[..] else {
            return Err(format!(
                "{CASE_LIST} line {}: expected six fields",
                index + 1
            ));
        };
        let number = |name: &str, value: &str| {
            value
                .parse::<usize>()
                .ok()
                .filter(|count| *count > 0)
                .ok_or_else(|| {
                    format!(
                        "{CASE_LIST} line {}: {name} is not a positive whole number",
                        index + 1
                    )
                })
        };
        cases.push(Case {
            letter: letter.to_owned(),
            file: file.to_owned(),
            expect: expect.to_owned(),
            warm_up: number("warm-up runs", warm_up)?,
            runs: number("measured runs", runs)?,
            what: what.to_owned(),
        });
    }
    Ok(cases)
}

/// The nearest-rank percentile of samples already sorted ascending: the value
/// at rank `ceil(percent / 100 * n)`, counting from 1.
fn nearest_rank(sorted: &[Duration], percent: usize) -> Option<Duration> {
    if sorted.is_empty() || percent == 0 || percent > 100 {
        return None;
    }
    let rank = (percent * sorted.len()).div_ceil(100);
    sorted.get(rank - 1).copied()
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// One call of the path being timed: decode, answer, serialize.
fn one_call(request: &str) -> String {
    encode_outcome(&answer_encoded(request.as_bytes()))
}

/// The machine, as far as the standard library and one system query tell.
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

/// The fixed report layout of NFR3.8, shared with the browser measurement page
/// and the frame-rate script (`measure/report.js`). Rows that a tool does not
/// measure say so in the same place.
struct Report {
    measured: &'static str,
    request: String,
    case: String,
    response: String,
    machine: String,
    warm_up: usize,
    runs: usize,
    p50: Duration,
    p95: Duration,
    /// Whether the 50 ms target applies to this case (the typical request only).
    target_applies: bool,
}

impl Report {
    fn render(&self) -> String {
        let p95_ms = milliseconds(self.p95);
        let verdict = if p95_ms < TARGET_P95_MS {
            "met"
        } else {
            "missed"
        };
        let build = if cfg!(debug_assertions) {
            "debug (not a valid measurement; run with --release)"
        } else {
            "release"
        };
        let target = if self.target_applies {
            format!(
                "Target 50 ms (engine speed, p95): {verdict} ({p95_ms:.3} ms against {TARGET_P95_MS:.0} ms; a target, not a gate)"
            )
        } else {
            "Target 50 ms (engine speed, p95): applies to the typical request only; this case is a recorded baseline".to_owned()
        };
        let wide = if WIDE_FORCED {
            "forced (test-only force-wide build; every operation tries the wide path first)"
        } else {
            "only on overflow (ordinary build)"
        };
        let rows = [
            "TimeTravel measurement report (NFR3.8)".to_owned(),
            format!("Measured:      {}", self.measured),
            format!("Request:       {}", self.request),
            format!("Case:          {}", self.case),
            format!("Wide path:     {wide}"),
            format!("Response:      {}", self.response),
            format!("Machine:       {}", self.machine),
            "Browser:       not applicable (native program)".to_owned(),
            format!("Build:         {build}"),
            "Clock:         std::time::Instant (monotonic)".to_owned(),
            format!(
                "Runs:          warm-up {} (discarded), measured {}",
                self.warm_up, self.runs
            ),
            "Start-up:      not applicable (no module to load)".to_owned(),
            format!("p50:           {:.3} ms", milliseconds(self.p50)),
            format!("p95:           {p95_ms:.3} ms"),
            "Memory:        not read in-process; peak resident set size is read from /usr/bin/time -l around this process".to_owned(),
            "Frame rate:    not measured by this tool".to_owned(),
            target,
            "Target 60 FPS (zoom frame rate): not measured by this tool".to_owned(),
            "Note: the native path has no copy across a WebAssembly boundary and no conversion of the result; the browser page measures both.".to_owned(),
        ];
        rows.join("\n")
    }
}

/// Times one case and renders its report.
fn measure_case(case: &Case) -> Result<String, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../measure")
        .join(&case.file);
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let request = text.trim();

    // The first answer must be the expected kind: a timing of the wrong outcome
    // is worthless. The refused case must be the size refusal, not another error.
    // The kind is read from the start of the text (it is the first member); the
    // answer is deliberately not decoded here, because decoding a 60 MB result
    // would add gigabytes to the process's peak memory, which is a measured figure.
    let first = one_call(request);
    let kind = if first.starts_with("{\"kind\":\"grid-result\"") {
        "grid-result"
    } else if first.starts_with("{\"kind\":\"error\"") {
        "error"
    } else {
        return Err(format!(
            "case {}: the answer starts with neither kind",
            case.letter
        ));
    };
    if kind != case.expect {
        return Err(format!(
            "case {} ({}) gave {kind}, expected {}",
            case.letter, case.file, case.expect
        ));
    }
    if kind == "error" && !(first.contains("limit-exceeded") && first.contains("\"positions\"")) {
        return Err(format!(
            "case {} was refused, but not as limit-exceeded on positions",
            case.letter
        ));
    }
    let response_bytes = first.len();
    // Not kept alive through the timing loop: the peak memory is the engine's own.
    drop(first);

    for _ in 0..case.warm_up {
        black_box(one_call(black_box(request)));
    }
    let mut samples = Vec::with_capacity(case.runs);
    for _ in 0..case.runs {
        let started = Instant::now();
        let answer = one_call(black_box(request));
        let elapsed = started.elapsed();
        black_box(answer);
        samples.push(elapsed);
    }
    samples.sort_unstable();

    let p50 = nearest_rank(&samples, 50).ok_or("no samples")?;
    let p95 = nearest_rank(&samples, 95).ok_or("no samples")?;
    let report = Report {
        measured: "native library: decode the request text, run EngineApi, serialize the result text",
        request: format!(
            "measure/{} ({} bytes of request text)",
            case.file,
            request.len()
        ),
        case: format!("{} - {}", case.letter, case.what),
        response: format!("{response_bytes} bytes of encoded response ({kind})"),
        machine: machine(),
        warm_up: case.warm_up,
        runs: case.runs,
        p50,
        p95,
        target_applies: matches!(case.letter.as_str(), "a" | "b"),
    };
    Ok(report.render())
}

/// What the command line asked for.
#[derive(Debug, PartialEq, Eq)]
enum Selection {
    One(String),
    /// One request in a fresh process and nothing else, so that the peak memory
    /// read from outside is the cost of a single request.
    Once(String),
    All,
}

fn parse_arguments(arguments: &[String]) -> Result<Selection, String> {
    match arguments {
        [] => Ok(Selection::One("a".to_owned())),
        [flag] if flag == "--all" => Ok(Selection::All),
        [flag, letter] if flag == "--case" => Ok(Selection::One(letter.clone())),
        [flag, letter, once] if flag == "--case" && once == "--once" => {
            Ok(Selection::Once(letter.clone()))
        }
        _ => Err("usage: timetravel-measure [--case <letter a to g> [--once] | --all]".to_owned()),
    }
}

/// One request, one call, in this process: the cost of a single cold request,
/// for reading the process's peak memory from outside.
fn measure_once(case: &Case) -> Result<String, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../measure")
        .join(&case.file);
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let started = Instant::now();
    let answer = one_call(black_box(text.trim()));
    let elapsed = started.elapsed();
    let bytes = answer.len();
    Ok(format!(
        "Case:          {} - {}\nSingle request in a fresh process: {bytes} bytes of encoded response, one call took {:.3} ms (cold, not a timing figure); peak memory is read from /usr/bin/time -l around this process",
        case.letter,
        case.what,
        milliseconds(elapsed)
    ))
}

/// Whether this build can measure the case: only case b in a force-wide build,
/// every other case in an ordinary build.
fn runnable(case: &Case) -> Result<(), String> {
    match (case.letter.as_str(), WIDE_FORCED) {
        ("b", true) => Ok(()),
        ("b", false) => {
            Err("case b needs the force-wide build (see the header of this program)".to_owned())
        }
        (_, true) => Err(format!(
            "this is the force-wide build, which measures case b only; case {} needs an ordinary build",
            case.letter
        )),
        (_, false) => Ok(()),
    }
}

fn run(arguments: &[String]) -> Result<String, String> {
    let selection = parse_arguments(arguments)?;
    let list_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(CASE_LIST);
    let list = fs::read_to_string(&list_path)
        .map_err(|error| format!("{}: {error}", list_path.display()))?;
    let cases = parse_cases(&list)?;
    let once = matches!(selection, Selection::Once(_));
    let chosen: Vec<&Case> = match &selection {
        Selection::All => cases.iter().filter(|case| runnable(case).is_ok()).collect(),
        Selection::One(letter) | Selection::Once(letter) => {
            let case = cases
                .iter()
                .find(|case| &case.letter == letter)
                .ok_or_else(|| format!("no case {letter} in {CASE_LIST}"))?;
            runnable(case)?;
            vec![case]
        }
    };
    let mut reports = Vec::new();
    for case in chosen {
        reports.push(if once {
            measure_once(case)?
        } else {
            measure_case(case)?
        });
    }
    Ok(reports.join("\n\n"))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(report) => {
            println!("{report}");
            // A missed target is information, never a failure code (NFR3.5).
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("timetravel-measure: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn micros(values: &[u64]) -> Vec<Duration> {
        values.iter().map(|v| Duration::from_micros(*v)).collect()
    }

    #[test]
    fn nearest_rank_takes_the_value_at_the_ceiling_rank() {
        let samples = micros(&(1..=20).collect::<Vec<_>>());
        assert_eq!(nearest_rank(&samples, 50), Some(Duration::from_micros(10)));
        assert_eq!(nearest_rank(&samples, 95), Some(Duration::from_micros(19)));
        assert_eq!(nearest_rank(&samples, 100), Some(Duration::from_micros(20)));
    }

    #[test]
    fn nearest_rank_has_no_answer_for_nothing_or_a_bad_percent() {
        assert_eq!(nearest_rank(&[], 50), None);
        assert_eq!(nearest_rank(&micros(&[1]), 0), None);
        assert_eq!(nearest_rank(&micros(&[1]), 101), None);
        assert_eq!(
            nearest_rank(&micros(&[7]), 95),
            Some(Duration::from_micros(7))
        );
    }

    #[test]
    fn the_report_names_both_targets_on_separate_rows() {
        let report = Report {
            measured: "m",
            request: "r".to_owned(),
            case: "a - typical".to_owned(),
            response: "10 bytes of encoded response (grid-result)".to_owned(),
            machine: "x".to_owned(),
            warm_up: 1,
            runs: 2,
            p50: Duration::from_millis(1),
            p95: Duration::from_millis(60),
            target_applies: true,
        }
        .render();
        assert!(report.contains("Target 50 ms (engine speed, p95): missed"));
        assert!(report.contains("Target 60 FPS (zoom frame rate): not measured by this tool"));
        assert!(report.contains("warm-up 1 (discarded), measured 2"));
        assert!(report.contains("Response:      10 bytes of encoded response (grid-result)"));
    }

    #[test]
    fn a_baseline_case_carries_no_fifty_millisecond_verdict() {
        let report = Report {
            measured: "m",
            request: "r".to_owned(),
            case: "f - heavy".to_owned(),
            response: "1 bytes of encoded response (grid-result)".to_owned(),
            machine: "x".to_owned(),
            warm_up: 1,
            runs: 2,
            p50: Duration::from_millis(1),
            p95: Duration::from_millis(60),
            target_applies: false,
        }
        .render();
        assert!(report.contains("applies to the typical request only"));
        assert!(!report.contains("missed"));
    }

    #[test]
    fn the_case_list_in_the_repository_names_cases_a_to_g_with_files_that_exist() {
        let list = fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(CASE_LIST),
        )
        .expect("measure/cases.txt is readable");
        let cases = parse_cases(&list).expect("the case list parses");
        let letters: Vec<&str> = cases.iter().map(|case| case.letter.as_str()).collect();
        assert_eq!(letters, ["a", "b", "c", "d", "e", "f", "g"]);
        for case in &cases {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../measure")
                .join(&case.file);
            assert!(path.is_file(), "{} is missing", path.display());
        }
    }

    #[test]
    fn a_case_line_with_a_missing_field_or_a_zero_count_is_refused() {
        assert!(parse_cases("a|f.json|grid-result|1|2").is_err());
        assert!(parse_cases("a|f.json|grid-result|0|2|what").is_err());
        assert!(parse_cases("# a comment\n\na|f.json|error|1|2|what").is_ok());
    }

    #[test]
    fn the_command_line_picks_one_case_or_all() {
        assert_eq!(parse_arguments(&[]), Ok(Selection::One("a".to_owned())));
        assert_eq!(parse_arguments(&["--all".to_owned()]), Ok(Selection::All));
        assert_eq!(
            parse_arguments(&["--case".to_owned(), "g".to_owned()]),
            Ok(Selection::One("g".to_owned()))
        );
        assert!(parse_arguments(&["--nope".to_owned()]).is_err());
        assert_eq!(
            parse_arguments(&["--case".to_owned(), "f".to_owned(), "--once".to_owned()]),
            Ok(Selection::Once("f".to_owned()))
        );
    }
}
