//! The native timing program (NFR3.2, NFR3.5, NFR3.8).
//!
//! Times the whole text-in, text-out path of the public engine entry for the
//! typical request, the two-bar fixture: decode the request text, run
//! `EngineApi`, serialize the result text. A fixed number of warm-up calls are
//! discarded, then a fixed number of measured calls are each timed with the
//! standard library's monotonic clock, and the run counts, p50 and p95
//! (nearest-rank on the sorted samples) are printed in the fixed report layout
//! the browser measurement page and the frame-rate script also print.
//!
//! It is not a gate and not part of `scripts/check.sh`: a missed target is
//! reported, never turned into a failure code. It uses only the standard
//! library and the workspace's own crates.
//!
//! ```text
//! cargo run --release -p timetravel-measure
//! ```

use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{Outcome, decode_outcome, encode_outcome};
use timetravel_engine::api::answer_encoded;

/// Warm-up calls, timed by nobody and discarded.
const WARM_UP_RUNS: usize = 100;
/// Measured calls, each timed on its own.
const MEASURED_RUNS: usize = 500;
/// The engine's speed target, in milliseconds (NFR3), at the 95th percentile.
const TARGET_P95_MS: f64 = 50.0;
/// The typical request: the default two-bar request (NFR3.1).
const FIXTURE: &str = "fixtures/grid/two-bar-divisions-2-6.json";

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
    machine: String,
    warm_up: usize,
    runs: usize,
    p50: Duration,
    p95: Duration,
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
        let rows = [
            "TimeTravel measurement report (NFR3.8)".to_owned(),
            format!("Measured:      {}", self.measured),
            format!("Request:       {}", self.request),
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
            "Frame rate:    not measured by this tool".to_owned(),
            format!(
                "Target 50 ms (engine speed, p95): {verdict} ({p95_ms:.3} ms against {TARGET_P95_MS:.0} ms; a target, not a gate)"
            ),
            "Target 60 FPS (zoom frame rate): not measured by this tool".to_owned(),
            "Note: the native path has no copy across a WebAssembly boundary and no conversion of the result; the browser page measures both.".to_owned(),
        ];
        rows.join("\n")
    }
}

fn run() -> Result<String, String> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", FIXTURE]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let fixture = parse_grid_fixture(&text).map_err(|error| format!("{FIXTURE}: {}", error.0))?;
    let request = fixture.request;

    // The first answer must be the grid result: a timing of an error is worthless.
    match decode_outcome(&one_call(&request)) {
        Ok(Outcome::GridResult(_)) => {}
        _ => return Err(format!("{FIXTURE} did not produce a grid result")),
    }

    for _ in 0..WARM_UP_RUNS {
        black_box(one_call(black_box(&request)));
    }
    let mut samples = Vec::with_capacity(MEASURED_RUNS);
    for _ in 0..MEASURED_RUNS {
        let started = Instant::now();
        let answer = one_call(black_box(&request));
        let elapsed = started.elapsed();
        black_box(answer);
        samples.push(elapsed);
    }
    samples.sort_unstable();

    let p50 = nearest_rank(&samples, 50).ok_or("no samples")?;
    let p95 = nearest_rank(&samples, 95).ok_or("no samples")?;
    let report = Report {
        measured: "native library: decode the request text, run EngineApi, serialize the result text",
        request: format!("{FIXTURE} ({} bytes of request text)", request.len()),
        machine: machine(),
        warm_up: WARM_UP_RUNS,
        runs: MEASURED_RUNS,
        p50,
        p95,
    };
    Ok(report.render())
}

fn main() -> ExitCode {
    match run() {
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
            machine: "x".to_owned(),
            warm_up: 1,
            runs: 2,
            p50: Duration::from_millis(1),
            p95: Duration::from_millis(60),
        }
        .render();
        assert!(report.contains("Target 50 ms (engine speed, p95): missed"));
        assert!(report.contains("Target 60 FPS (zoom frame rate): not measured by this tool"));
        assert!(report.contains("warm-up 1 (discarded), measured 2"));
    }
}
