//! `schedule_measure`: native scheduling-preparation measurement of the contract
//! 0.4 `window` and `count` operations (contract 0.4, 5.4 A; plan Step 12 A).
//!
//! It calls the **typed** Rust entries `answer_window_typed` and
//! `answer_count_typed` in-process: no JSON, no process start, no Wasm. Nothing
//! here is a gate and nothing is part of `scripts/check.sh`; a missed budget is
//! reported, never turned into a failure code. Standard library and the
//! workspace's own crates only; it writes no file (redirect standard output).
//!
//! ```text
//! cargo build -p timetravel-measure --release --locked
//! cargo run -p timetravel-measure --release --locked --bin schedule_measure -- --max-minutes 20
//! cargo run -p timetravel-measure --release --locked --bin schedule_measure -- --quick --max-minutes 3
//! ```
//!
//! Options: `--max-minutes <n>` (the hang guard, default 20), `--quick` (a smoke
//! run with tiny sample counts: its figures are not measurements),
//! `--case-seconds <n>` (the most time one case spends sampling, default 30; a
//! case that stops early reports how many samples it took), `--b1-ms <list>`
//! (the budgets B1 for the first replacement window after an edit, default
//! `1,2,5`) and `--window-budget-ms <list>` (the budgets for the short lookahead
//! windows, default `1,2,5`; see the report footer).
//!
//! **The timer** is `std::time::Instant` (monotonic) around one query. The typed
//! request building, the engine call and the drop of the result are inside it.
//!
//! **Exit codes:** 0 finished; 1 a check of the program missed (a count that is
//! not the one the contract computes, an unexpected refusal); 2 usage; 3 the hang
//! guard stopped the run (never a pass, the report above it is partial).

use std::hint::black_box;
use std::process::{Command, ExitCode};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use timetravel_contract::{Assign, ContractError};
use timetravel_engine::api::{
    TypedCountRequest, TypedMeter, TypedTempo, TypedWindow, TypedWindowRequest, answer_count_typed,
    answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

const DEFAULT_MAX_MINUTES: f64 = 20.0;
const DEFAULT_CASE_SECONDS: f64 = 30.0;
const DEFAULT_BUDGETS_MS: [f64; 3] = [1.0, 2.0, 5.0];
/// How long after the limit the watchdog thread waits before it ends a run whose
/// current call does not return.
const WATCHDOG_GRACE: Duration = Duration::from_secs(10);

/// 32 bars of TA, the region the short windows slide across (3,072,000 frames).
const REGION_FRAMES: u128 = 3_072_000;
/// One bar of TA, in frames.
const TA_BAR_FRAMES: u128 = 96_000;
/// The end of bar 1,010,000 of TA, `L` (a whole number of frames).
const TA_TIMELINE_END: u128 = 96_960_000_000;
/// A lookahead window of 100 ms at 48 kHz, the repeated-edit window.
const EDIT_WINDOW_FRAMES: u128 = 4_800;
/// One window every 100 ms: playback reaches the windows at this spacing.
const EDIT_WINDOW_SPACING: Duration = Duration::from_millis(100);

const SPARSE: &[u64] = &[5, 6];
const MEDIUM: &[u64] = &[5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64];
const DENSE: &[u64] = &[1_000, 1_500, 2_000, 2_400, 3_000, 4_000, 4_800, 6_000];
const CT3_DIVISIONS: &[u64] = &[1_000_000, 250_000, 3];

/// The 64 values up to 1,000,000 with the most divisors (ties by value), exactly
/// as contract 0.4, 5.4, lists them. Timeline TW, 64 distinct divisions.
const HIGH_DIVISORS: [u64; 64] = [
    332_640, 360_360, 393_120, 415_800, 443_520, 471_240, 480_480, 491_400, 498_960, 514_080,
    524_160, 526_680, 540_540, 554_400, 556_920, 574_560, 582_120, 589_680, 600_600, 604_800,
    617_760, 622_440, 628_320, 637_560, 642_600, 655_200, 665_280, 685_440, 687_960, 693_000,
    695_520, 702_240, 706_860, 718_200, 720_720, 739_200, 742_560, 748_440, 753_480, 756_000,
    766_080, 771_120, 772_200, 776_160, 785_400, 786_240, 790_020, 803_880, 807_840, 813_960,
    831_600, 856_800, 861_840, 887_040, 900_900, 907_200, 917_280, 926_640, 942_480, 957_600,
    960_960, 970_200, 982_800, 997_920,
];

/// A timeline: 4/4 as 1+1+1+1, a quarter-note tempo and a sample rate.
#[derive(Debug, Clone, Copy)]
struct Line {
    tempo: &'static str,
    sample_rate: u64,
}

/// TA: 120 quarter-note BPM, 4/4, 48 kHz (B = 96,000 frames).
const TA: Line = Line {
    tempo: "120",
    sample_rate: 48_000,
};
/// TW: 60 quarter-note BPM, 4/4, 1,000,000 Hz (B = 4,000,000 frames).
const TW: Line = Line {
    tempo: "60",
    sample_rate: 1_000_000,
};

// ---------------------------------------------------------------------------
// Options and the run context
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Options {
    max_minutes: f64,
    quick: bool,
    case_seconds: f64,
    b1_ms: Vec<f64>,
    window_budget_ms: Vec<f64>,
}

fn parse_list(name: &str, text: &str) -> Result<Vec<f64>, String> {
    let list: Result<Vec<f64>, _> = text
        .split(',')
        .map(|part| part.trim().parse::<f64>())
        .collect();
    match list {
        Ok(values) if !values.is_empty() && values.iter().all(|v| v.is_finite() && *v > 0.0) => {
            Ok(values)
        }
        _ => Err(format!(
            "{name} must be a comma-separated list of positive numbers"
        )),
    }
}

fn parse_positive(name: &str, text: Option<&String>) -> Result<f64, String> {
    text.and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .ok_or_else(|| format!("{name} must be a positive number"))
}

fn parse_options(arguments: &[String]) -> Result<Options, String> {
    let mut options = Options {
        max_minutes: DEFAULT_MAX_MINUTES,
        quick: false,
        case_seconds: DEFAULT_CASE_SECONDS,
        b1_ms: DEFAULT_BUDGETS_MS.to_vec(),
        window_budget_ms: DEFAULT_BUDGETS_MS.to_vec(),
    };
    let mut index = 0;
    while index < arguments.len() {
        let name = arguments[index].as_str();
        let value = arguments.get(index + 1);
        match name {
            "--quick" => {
                options.quick = true;
                index += 1;
                continue;
            }
            "--max-minutes" => options.max_minutes = parse_positive(name, value)?,
            "--case-seconds" => options.case_seconds = parse_positive(name, value)?,
            "--b1-ms" => {
                options.b1_ms = parse_list(name, value.map_or("", String::as_str))?;
            }
            "--window-budget-ms" => {
                options.window_budget_ms = parse_list(name, value.map_or("", String::as_str))?;
            }
            _ => return Err(format!("unknown argument {name}")),
        }
        index += 2;
    }
    Ok(options)
}

const USAGE: &str = "usage: schedule_measure [--quick] [--max-minutes <n>] [--case-seconds <n>] [--b1-ms <list>] [--window-budget-ms <list>]";

/// How many queries a case warms up and measures, and the time it may spend.
#[derive(Debug, Clone, Copy)]
struct Plan {
    warm_up: usize,
    samples: usize,
    warm_up_limit: Duration,
    case_limit: Duration,
}

struct Context {
    options: Options,
    deadline: Instant,
    plan: Plan,
    /// Misses of a program check, which decide exit code 1.
    check_failures: usize,
}

impl Context {
    fn expired(&self) -> bool {
        Instant::now() >= self.deadline
    }
}

// ---------------------------------------------------------------------------
// The typed requests and the units of work that are timed
// ---------------------------------------------------------------------------

fn typed_tempo(line: Line) -> TypedTempo {
    TypedTempo {
        value: line.tempo.to_owned(),
        note: CountedNote::Quarter,
        dotted: false,
    }
}

fn window_request(
    line: Line,
    divisions: &[u64],
    range: (u128, u128),
    assign: Assign,
) -> TypedWindowRequest {
    TypedWindowRequest {
        version: "0.4".to_owned(),
        changes: Vec::new(),
        tempo: typed_tempo(line),
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: line.sample_rate,
        window: TypedWindow {
            first_frame: i128::try_from(range.0).expect("a frame"),
            end_frame_exclusive: i128::try_from(range.1).expect("a frame"),
        },
        divisions: divisions.to_vec(),
        assign,
        frame_rounding: FrameRounding::Off,
    }
}

fn count_request(
    line: Line,
    divisions: &[u64],
    range: (u128, u128),
    assign: Assign,
) -> TypedCountRequest {
    TypedCountRequest {
        version: "0.4".to_owned(),
        changes: Vec::new(),
        tempo: typed_tempo(line),
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: line.sample_rate,
        window: TypedWindow {
            first_frame: i128::try_from(range.0).expect("a frame"),
            end_frame_exclusive: i128::try_from(range.1).expect("a frame"),
        },
        divisions: divisions.to_vec(),
        assign,
    }
}

fn describe(error: &ContractError) -> String {
    format!("{} ({})", error.code.as_str(), error.message)
}

/// One timed unit: build a `window` request, answer it, drop the result.
/// Returns the number of positions.
fn prepare_window(
    line: Line,
    divisions: &[u64],
    range: (u128, u128),
    assign: Assign,
) -> Result<u128, String> {
    let request = window_request(line, divisions, range, assign);
    let result = answer_window_typed(&request).map_err(|error| describe(&error))?;
    let events = result.positions.len() as u128;
    drop(black_box(result));
    Ok(events)
}

/// One timed unit: build a `count` request, answer it, drop the result. Returns
/// the count.
fn prepare_count(
    line: Line,
    divisions: &[u64],
    range: (u128, u128),
    assign: Assign,
) -> Result<u128, String> {
    let request = count_request(line, divisions, range, assign);
    let result = answer_count_typed(&request).map_err(|error| describe(&error))?;
    let count = result
        .count
        .parse::<u128>()
        .map_err(|_| format!("the count {:?} is not a whole number", result.count))?;
    drop(black_box(result));
    Ok(count)
}

/// One timed unit: a `window` request that the contract refuses with
/// `limit-exceeded`, limit `positions`. Anything else is a failed check.
fn refused_window(
    line: Line,
    divisions: &[u64],
    range: (u128, u128),
    assign: Assign,
) -> Result<u128, String> {
    let request = window_request(line, divisions, range, assign);
    match answer_window_typed(&request) {
        Ok(result) => Err(format!(
            "expected a positions refusal, got a result of {} positions",
            result.positions.len()
        )),
        Err(error) => {
            let limit_name = error.limit.as_ref().map(|limit| limit.name.as_str());
            if error.code.as_str() == "limit-exceeded" && limit_name == Some("positions") {
                drop(black_box(error));
                Ok(0)
            } else {
                Err(format!(
                    "expected a positions refusal, got {}",
                    describe(&error)
                ))
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Statistics
// ---------------------------------------------------------------------------

/// The nearest-rank percentile of samples sorted ascending: the value at rank
/// `ceil(percent / 100 * n)`, counting from 1.
fn nearest_rank(sorted: &[Duration], percent: usize) -> Option<Duration> {
    if sorted.is_empty() || percent == 0 || percent > 100 {
        return None;
    }
    let rank = (percent * sorted.len()).div_ceil(100);
    sorted.get(rank - 1).copied()
}

#[derive(Debug, Clone, Copy)]
struct Stats {
    p50: Duration,
    p95: Duration,
    p99: Duration,
    worst: Duration,
}

fn stats(samples: &[Duration]) -> Option<Stats> {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    Some(Stats {
        p50: nearest_rank(&sorted, 50)?,
        p95: nearest_rank(&sorted, 95)?,
        p99: nearest_rank(&sorted, 99)?,
        worst: *sorted.last()?,
    })
}

fn micros(duration: Duration) -> String {
    format!("{:.1}", duration.as_secs_f64() * 1_000_000.0)
}

fn stats_cells(samples: &[Duration]) -> String {
    stats(samples).map_or_else(
        || "- | - | - | -".to_owned(),
        |s| {
            format!(
                "{} | {} | {} | {}",
                micros(s.p50),
                micros(s.p95),
                micros(s.p99),
                micros(s.worst)
            )
        },
    )
}

/// Minimum, median (the value at index `len / 2` of the sorted values), maximum
/// and total.
fn spread(values: &[u128]) -> Option<(u128, u128, u128, u128)> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    Some((
        *sorted.first()?,
        sorted[sorted.len() / 2],
        *sorted.last()?,
        sorted.iter().sum(),
    ))
}

fn spread_cells(values: &[u128]) -> String {
    spread(values).map_or_else(
        || "- | -".to_owned(),
        |(min, median, max, total)| format!("{min} / {median} / {max} | {total}"),
    )
}

/// How many samples took longer than `budget_ms`.
fn misses(samples: &[Duration], budget_ms: f64) -> usize {
    samples
        .iter()
        .filter(|sample| sample.as_secs_f64() * 1000.0 > budget_ms)
        .count()
}

/// `misses/samples`, and when there are none the 95% upper bound `3/n` of the
/// true miss rate.
fn miss_text(count: usize, samples: usize) -> String {
    if samples == 0 {
        "-".to_owned()
    } else if count == 0 {
        format!(
            "0/{samples} (95% upper bound {:.3}%)",
            300.0 / samples as f64
        )
    } else {
        format!("{count}/{samples}")
    }
}

fn budget_cells(samples: &[Duration], budgets: &[f64]) -> String {
    if budgets.is_empty() {
        return "none stated for this case".to_owned();
    }
    budgets
        .iter()
        .map(|budget| {
            format!(
                "{budget} ms: {}",
                miss_text(misses(samples, *budget), samples.len())
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

// ---------------------------------------------------------------------------
// One case: a unit of work sampled many times
// ---------------------------------------------------------------------------

type Query = Box<dyn FnMut(usize) -> Result<u128, String>>;

/// A window checked against `count` once, before sampling (not timed).
struct PreCheck {
    line: Line,
    divisions: Vec<u64>,
    range: (u128, u128),
    assign: Assign,
}

struct CaseDef {
    id: String,
    description: String,
    budgets: Vec<f64>,
    /// The number of events every query must return, when the contract computes it.
    expect: Option<u128>,
    pre_check: Option<PreCheck>,
    query: Query,
}

#[derive(Debug, Default)]
struct Sampled {
    warm_up_done: usize,
    samples: Vec<Duration>,
    events: Vec<u128>,
    stopped: Option<&'static str>,
    failure: Option<String>,
}

fn run_pre_check(check: &PreCheck) -> Result<String, String> {
    let positions = prepare_window(check.line, &check.divisions, check.range, check.assign)?;
    let count = prepare_count(check.line, &check.divisions, check.range, check.assign)?;
    if positions == count {
        Ok(format!("window equals count ({count})"))
    } else {
        Err(format!(
            "window has {positions} positions but count says {count}"
        ))
    }
}

fn sample_case(context: &Context, def: &mut CaseDef) -> Sampled {
    let plan = context.plan;
    let mut sampled = Sampled::default();
    let warm_start = Instant::now();
    for index in 0..plan.warm_up {
        if context.expired() || warm_start.elapsed() > plan.warm_up_limit {
            break;
        }
        if let Err(message) = (def.query)(index) {
            sampled.failure = Some(message);
            return sampled;
        }
        sampled.warm_up_done += 1;
    }
    let sample_start = Instant::now();
    for k in 0..plan.samples {
        if context.expired() {
            sampled.stopped = Some("run limit (--max-minutes)");
            break;
        }
        if k > 0 && sample_start.elapsed() > plan.case_limit {
            sampled.stopped = Some("case time limit (--case-seconds)");
            break;
        }
        let started = Instant::now();
        let outcome = (def.query)(sampled.warm_up_done + k);
        let elapsed = started.elapsed();
        match outcome {
            Ok(events) if def.expect.is_none_or(|expected| expected == events) => {
                sampled.samples.push(elapsed);
                sampled.events.push(events);
            }
            Ok(events) => {
                sampled.failure = Some(format!(
                    "sample {k} returned {events}, the contract computes {}",
                    def.expect.unwrap_or_default()
                ));
                break;
            }
            Err(message) => {
                sampled.failure = Some(message);
                break;
            }
        }
    }
    sampled
}

fn print_case_header() {
    println!(
        "| Case | Warm-up | Samples | Events per query (min / median / max) | Events built (measured samples) | p50 µs | p95 µs | p99 µs | worst µs | Budget misses (misses/samples) | Checks |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
}

fn run_case(context: &mut Context, mut def: CaseDef) {
    let pre = def.pre_check.as_ref().map(run_pre_check);
    let mut checks = Vec::new();
    let mut failed = false;
    let sampled = match &pre {
        Some(Err(message)) => {
            failed = true;
            checks.push(format!("FAILED: {message}"));
            Sampled::default()
        }
        _ => {
            if let Some(Ok(text)) = &pre {
                checks.push(text.clone());
            }
            sample_case(context, &mut def)
        }
    };
    if let Some(message) = &sampled.failure {
        failed = true;
        checks.push(format!("FAILED: {message}"));
    } else if let Some(expected) = def.expect {
        checks.push(format!("every sample returned {expected}"));
    }
    let target = context.plan.samples;
    let count = match sampled.stopped {
        Some(reason) => format!("{} of {target} (stopped: {reason})", sampled.samples.len()),
        None => sampled.samples.len().to_string(),
    };
    if failed {
        context.check_failures += 1;
    }
    println!(
        "| {} | {} | {} | {} | {} | {} | {} |",
        def.id,
        sampled.warm_up_done,
        count,
        spread_cells(&sampled.events),
        stats_cells(&sampled.samples),
        budget_cells(&sampled.samples, &def.budgets),
        if checks.is_empty() {
            "-".to_owned()
        } else {
            checks.join("; ")
        },
    );
}

fn print_group(context: &mut Context, title: &str, intro: &[String], defs: Vec<CaseDef>) {
    println!("\n## {title}\n");
    for line in intro {
        println!("{line}");
    }
    if !intro.is_empty() {
        println!();
    }
    for def in &defs {
        println!("- **{}**: {}", def.id, def.description);
    }
    println!();
    print_case_header();
    for def in defs {
        if context.expired() {
            break;
        }
        run_case(context, def);
    }
}

// ---------------------------------------------------------------------------
// The workloads of contract 5.4
// ---------------------------------------------------------------------------

fn density_name(divisions: &[u64]) -> &'static str {
    if divisions == SPARSE {
        "sparse"
    } else if divisions == MEDIUM {
        "medium"
    } else {
        "dense"
    }
}

fn division_text(divisions: &[u64]) -> String {
    let list = divisions
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{list}]")
}

fn short_window_cases(context: &Context) -> Vec<CaseDef> {
    let mut defs = Vec::new();
    for divisions in [SPARSE, MEDIUM, DENSE] {
        for frames in [480_u128, 4_800, 48_000] {
            let windows = REGION_FRAMES / frames;
            let label = density_name(divisions);
            defs.push(CaseDef {
                id: format!("SW-{frames}-{label}"),
                description: format!(
                    "TA, `time`, divisions {}: consecutive windows of {frames} frames ({} ms) sliding across the 32-bar region [0, {REGION_FRAMES}) ({windows} windows, wrapping), one window per query.",
                    division_text(divisions),
                    frames * 1000 / 48_000
                ),
                budgets: context.options.window_budget_ms.clone(),
                expect: None,
                pre_check: Some(PreCheck {
                    line: TA,
                    divisions: divisions.to_vec(),
                    range: (0, frames),
                    assign: Assign::Time,
                }),
                query: Box::new(move |index| {
                    let first = (index as u128 % windows) * frames;
                    prepare_window(TA, divisions, (first, first + frames), Assign::Time)
                }),
            });
        }
    }
    defs
}

/// What a section query does.
#[derive(Debug, Clone, Copy)]
enum Section {
    Window,
    Count,
    Tiled,
}

fn section_case(
    divisions: &'static [u64],
    bars: u128,
    kind: Section,
    expected_events: u128,
) -> CaseDef {
    let end = bars * TA_BAR_FRAMES;
    let label = density_name(divisions);
    let (suffix, what) = match kind {
        Section::Window => ("window", format!("one `window` of [0, {end}) under `time`")),
        Section::Count => ("count", format!("one `count` of [0, {end}) under `time`")),
        Section::Tiled => (
            "tiled",
            format!(
                "[0, {end}) as {bars} adjacent half-open `window` tiles of one bar (96,000 frames), all built in one query"
            ),
        ),
    };
    let query: Query = match kind {
        Section::Window => Box::new(move |_| prepare_window(TA, divisions, (0, end), Assign::Time)),
        Section::Count => Box::new(move |_| prepare_count(TA, divisions, (0, end), Assign::Time)),
        Section::Tiled => Box::new(move |_| {
            let mut total = 0;
            for tile in 0..bars {
                let first = tile * TA_BAR_FRAMES;
                total +=
                    prepare_window(TA, divisions, (first, first + TA_BAR_FRAMES), Assign::Time)?;
            }
            Ok(total)
        }),
    };
    CaseDef {
        id: format!("SEC-{bars}B-{label}-{suffix}"),
        description: format!(
            "TA, divisions {}: {what}. Contract-computed events: {expected_events}.",
            division_text(divisions)
        ),
        budgets: Vec::new(),
        expect: Some(expected_events),
        pre_check: None,
        query,
    }
}

fn section_cases() -> Vec<CaseDef> {
    let mut defs = Vec::new();
    // Events a bar, computed in contract 3.1 and 5.4: sparse 40, medium 624, dense 44,800.
    for (divisions, per_bar) in [(SPARSE, 40_u128), (MEDIUM, 624)] {
        for bars in [8_u128, 32] {
            for kind in [Section::Window, Section::Count, Section::Tiled] {
                defs.push(section_case(divisions, bars, kind, bars * per_bar));
            }
        }
    }
    // Dense: the largest section within the 200,000-position cap is 4 bars; the
    // 8- and 32-bar ranges are counted and tiled.
    defs.push(section_case(DENSE, 4, Section::Window, 4 * 44_800));
    for bars in [8_u128, 32] {
        defs.push(section_case(DENSE, bars, Section::Count, bars * 44_800));
        defs.push(section_case(DENSE, bars, Section::Tiled, bars * 44_800));
    }
    defs
}

fn terminal_and_cap_cases() -> Vec<CaseDef> {
    let last = TA_TIMELINE_END;
    let mut defs = Vec::new();
    for divisions in [SPARSE, MEDIUM, DENSE] {
        let label = density_name(divisions);
        let range = (last - EDIT_WINDOW_FRAMES, last);
        defs.push(CaseDef {
            id: format!("TERM-LAST-4800-{label}"),
            description: format!(
                "TA, `time`, divisions {}: the last 4,800 frames of the timeline [{}, {last}), the end of bar 1,010,000 (L, a whole number).",
                division_text(divisions),
                range.0
            ),
            budgets: Vec::new(),
            expect: None,
            pre_check: Some(PreCheck {
                line: TA,
                divisions: divisions.to_vec(),
                range,
                assign: Assign::Time,
            }),
            query: Box::new(move |_| prepare_window(TA, divisions, range, Assign::Time)),
        });
    }
    let endpoint = (last - EDIT_WINDOW_FRAMES + 1, last + 1);
    defs.push(CaseDef {
        id: "TERM-ENDPOINT-nearest-frame-medium".to_owned(),
        description: format!(
            "TA, `nearest-frame`, divisions {}: the window [{}, {}) that ends at the endpoint ceil(L + 1/2) = {} of that assignment.",
            division_text(MEDIUM),
            endpoint.0,
            endpoint.1,
            endpoint.1
        ),
        budgets: Vec::new(),
        expect: None,
        pre_check: Some(PreCheck {
            line: TA,
            divisions: MEDIUM.to_vec(),
            range: endpoint,
            assign: Assign::NearestFrame,
        }),
        query: Box::new(move |_| prepare_window(TA, MEDIUM, endpoint, Assign::NearestFrame)),
    });
    let at_cap = (0, 800_000_000);
    defs.push(CaseDef {
        id: "CAP-WINDOW-200000".to_owned(),
        description: "TA, `time`, divisions [6]: the window [0, 800,000,000) at the positions limit (WI5b); contract-computed 200,000 positions (about 51 MB encoded; this program builds the typed result and never encodes it).".to_owned(),
        budgets: Vec::new(),
        expect: Some(200_000),
        pre_check: None,
        query: Box::new(move |_| prepare_window(TA, &[6], at_cap, Assign::Time)),
    });
    let over_cap = (0, 5_001 * TA_BAR_FRAMES);
    defs.push(CaseDef {
        id: "CAP-WINDOW-REFUSED".to_owned(),
        description: format!(
            "TA, `time`, divisions {}: the window [0, {}) of 5,001 bars, 200,040 positions, refused with `limit-exceeded` (`positions`) before any position is built; the time is the refusal.",
            division_text(SPARSE),
            over_cap.1
        ),
        budgets: Vec::new(),
        expect: Some(0),
        pre_check: None,
        query: Box::new(move |_| refused_window(TA, SPARSE, over_cap, Assign::Time)),
    });
    defs.push(CaseDef {
        id: "CAP-COUNT-5001-BARS".to_owned(),
        description: format!(
            "TA, `time`, divisions {}: `count` of the same 5,001 bars [0, {}); contract-computed 200,040.",
            division_text(SPARSE),
            over_cap.1
        ),
        budgets: Vec::new(),
        expect: Some(200_040),
        pre_check: None,
        query: Box::new(move |_| prepare_count(TA, SPARSE, over_cap, Assign::Time)),
    });
    let million_bars = (0, 1_000_000 * TA_BAR_FRAMES);
    defs.push(CaseDef {
        id: "CAP-COUNT-MILLION-BARS-sparse".to_owned(),
        description: format!(
            "TA, `time`, divisions {}: `count` of a million bars [0, {}); 40 events a bar, computed 40,000,000.",
            division_text(SPARSE),
            million_bars.1
        ),
        budgets: Vec::new(),
        expect: Some(40_000_000),
        pre_check: None,
        query: Box::new(move |_| prepare_count(TA, SPARSE, million_bars, Assign::Time)),
    });
    let ct3 = (0, 4_000_000_000_000);
    defs.push(CaseDef {
        id: "CT3-COUNT-MILLION-BARS".to_owned(),
        description: format!(
            "TW, `time`, divisions {}: `count` of a million bars [0, 4,000,000,000,000) (CT3); contract-computed 4,000,008,000,000.",
            division_text(CT3_DIVISIONS)
        ),
        budgets: Vec::new(),
        expect: Some(4_000_008_000_000),
        pre_check: None,
        query: Box::new(move |_| prepare_count(TW, CT3_DIVISIONS, ct3, Assign::Time)),
    });
    defs
}

fn high_divisor_cases() -> Vec<CaseDef> {
    let one_bar = (0, 4_000_000);
    let million_bars = (0, 4_000_000_000_000);
    vec![
        CaseDef {
            id: "HD-COUNT-1-BAR".to_owned(),
            description: "TW, `time`, the 64 high divisors above: `count` of one bar [0, 4,000,000); contract-computed 113,712,960 (not measured; 2,039 distinct reduced denominators, 36,693 Möbius terms a span).".to_owned(),
            budgets: Vec::new(),
            expect: Some(113_712_960),
            pre_check: None,
            query: Box::new(move |_| prepare_count(TW, &HIGH_DIVISORS, one_bar, Assign::Time)),
        },
        CaseDef {
            id: "HD-COUNT-1M-BARS".to_owned(),
            description: "TW, `time`, the 64 high divisors above: `count` of a million bars [0, 4,000,000,000,000); contract-computed 113,712,960,000,000.".to_owned(),
            budgets: Vec::new(),
            expect: Some(113_712_960_000_000),
            pre_check: None,
            query: Box::new(move |_| prepare_count(TW, &HIGH_DIVISORS, million_bars, Assign::Time)),
        },
    ]
}

// ---------------------------------------------------------------------------
// Repeated edits: T1 and T2 apart
// ---------------------------------------------------------------------------

/// SplitMix64, seeded with a constant so a run draws the same edits again.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `0..bound` (the modulo bias is below one part in 10^12 here).
    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

#[derive(Debug)]
struct EditSample {
    windows: u128,
    events: u128,
    t1: Duration,
    /// `None` when the edit invalidated only the last window.
    t2: Option<Duration>,
    /// The time from the edit to the finish of each remaining window, in order.
    ready: Vec<Duration>,
}

/// One simulated edit: the divisions change, every window from the edit to the
/// horizon is invalidated, and they are rebuilt in order on this thread. The
/// first replacement window (T1) and the remaining ones (T2) are timed apart;
/// the clock starts at the edit, and the request for each window is built inside.
fn one_edit(rng: &mut Rng, horizon_windows: u64, parity: usize) -> Result<EditSample, String> {
    let divisions = if parity.is_multiple_of(2) {
        SPARSE
    } else {
        MEDIUM
    };
    let window = EDIT_WINDOW_FRAMES;
    let span = u128::from(horizon_windows) * window;
    let base = u128::from(rng.below((REGION_FRAMES - span) as u64 + 1));
    let edit_at = rng.below(horizon_windows);
    let started = Instant::now();
    let first = base + u128::from(edit_at) * window;
    let mut events = prepare_window(TA, divisions, (first, first + window), Assign::Time)?;
    let t1 = started.elapsed();
    let mut ready = Vec::new();
    for index in (edit_at + 1)..horizon_windows {
        let begin = base + u128::from(index) * window;
        events += prepare_window(TA, divisions, (begin, begin + window), Assign::Time)?;
        ready.push(started.elapsed());
    }
    let t2 = ready.last().map(|last| last.saturating_sub(t1));
    Ok(EditSample {
        windows: u128::from(horizon_windows - edit_at),
        events,
        t1,
        t2,
        ready,
    })
}

/// Whether every remaining window was ready before playback reached it, when
/// playback reaches the first replacement window `b1_ms` after the edit and then
/// one window every 100 ms (a derived figure, not a measurement).
fn remaining_ready_in_time(edit: &EditSample, b1_ms: f64) -> bool {
    let b1 = Duration::from_secs_f64(b1_ms / 1000.0);
    edit.ready.iter().enumerate().all(|(index, ready)| {
        let reached = b1 + EDIT_WINDOW_SPACING * u32::try_from(index + 1).unwrap_or(u32::MAX);
        *ready <= reached
    })
}

fn run_edits(context: &mut Context, horizon_seconds: u64) {
    let horizon_windows = horizon_seconds * 10;
    let id = format!("ED-{horizon_seconds}s");
    println!(
        "- **{id}**: TA, `time`: a scheduler holding {horizon_seconds} s of prepared windows of 100 ms (4,800 frames) = {horizon_windows} windows, placed at a random whole frame of the 32-bar region; a random edit (window chosen uniformly) changes the divisions (alternating {} and {}) and invalidates every window from the edit to the horizon; they are rebuilt in order on one thread. T1 = the edit through the first replacement window; T2 = the other invalidated windows (the clock reads at the end of each window and the reads are inside T2).",
        division_text(SPARSE),
        division_text(MEDIUM)
    );
    let mut rng = Rng(0x7157_5EED_0000_0000 ^ horizon_seconds);
    let plan = context.plan;
    let warm_start = Instant::now();
    let mut warm_up_done = 0;
    for parity in 0..plan.warm_up {
        if context.expired() || warm_start.elapsed() > plan.warm_up_limit {
            break;
        }
        if let Err(message) = one_edit(&mut rng, horizon_windows, parity) {
            println!("  - {id}: FAILED in warm-up: {message}");
            context.check_failures += 1;
            return;
        }
        warm_up_done += 1;
    }
    let mut edits = Vec::new();
    let mut failure = None;
    let mut stopped = None;
    let start = Instant::now();
    for k in 0..plan.samples {
        if context.expired() {
            stopped = Some("run limit (--max-minutes)");
            break;
        }
        if k > 0 && start.elapsed() > plan.case_limit {
            stopped = Some("case time limit (--case-seconds)");
            break;
        }
        match one_edit(&mut rng, horizon_windows, warm_up_done + k) {
            Ok(edit) => edits.push(edit),
            Err(message) => {
                failure = Some(message);
                break;
            }
        }
    }
    print_edit_tables(context, &id, warm_up_done, &edits, stopped, failure);
}

fn print_edit_tables(
    context: &mut Context,
    id: &str,
    warm_up_done: usize,
    edits: &[EditSample],
    stopped: Option<&str>,
    failure: Option<String>,
) {
    println!(
        "\n**{id}**: warm-up edits {warm_up_done} (discarded), measured edits {}{}",
        edits.len(),
        stopped.map_or(String::new(), |reason| format!(" (stopped: {reason})"))
    );
    if let Some(message) = failure {
        println!("\n**{id}** FAILED: {message}");
        context.check_failures += 1;
    }
    let windows: Vec<u128> = edits.iter().map(|edit| edit.windows).collect();
    let events: Vec<u128> = edits.iter().map(|edit| edit.events).collect();
    let t1: Vec<Duration> = edits.iter().map(|edit| edit.t1).collect();
    let t2: Vec<Duration> = edits.iter().filter_map(|edit| edit.t2).collect();
    let sum: Vec<Duration> = edits
        .iter()
        .map(|edit| edit.t1 + edit.t2.unwrap_or_default())
        .collect();
    println!("\n| {id} per edit | min / median / max | total over the measured edits |");
    println!("|---|---|---|");
    println!("| Windows rebuilt | {} |", spread_cells(&windows));
    println!("| Events rebuilt | {} |", spread_cells(&events));
    println!(
        "\n| {id} time (apart, never merged) | Samples | p50 µs | p95 µs | p99 µs | worst µs |"
    );
    println!("|---|---|---|---|---|---|");
    println!(
        "| T1: first replacement window | {} | {} |",
        t1.len(),
        stats_cells(&t1)
    );
    println!(
        "| T2: the remaining windows (edits that have any: {} of {}) | {} | {} |",
        t2.len(),
        edits.len(),
        t2.len(),
        stats_cells(&t2)
    );
    println!(
        "| T1 + T2 (a third figure; replaces neither) | {} | {} |",
        sum.len(),
        stats_cells(&sum)
    );
    println!(
        "\n| {id} first-window budget B1 | T1 misses (T1 above B1) | Derived: edits whose every remaining window was ready before playback reached it |"
    );
    println!("|---|---|---|");
    let with_rest: Vec<&EditSample> = edits.iter().filter(|edit| !edit.ready.is_empty()).collect();
    for b1 in &context.options.b1_ms {
        let in_time = with_rest
            .iter()
            .filter(|edit| remaining_ready_in_time(edit, *b1))
            .count();
        println!(
            "| {b1} ms | {} | {in_time} of {} (derived: playback reaches the first window {b1} ms after the edit, then one every 100 ms) |",
            miss_text(misses(&t1, *b1), t1.len()),
            with_rest.len()
        );
    }
    println!();
}

// ---------------------------------------------------------------------------
// Machine, build and commit
// ---------------------------------------------------------------------------

fn command_text(program: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new(program).args(arguments).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Whether the working tree has uncommitted changes, from `git status --porcelain`
/// (an empty report is a clean tree; a failed command is "not known").
fn working_tree_state() -> String {
    match Command::new("git").args(["status", "--porcelain"]).output() {
        Ok(output) if output.status.success() && output.stdout.is_empty() => "no".to_owned(),
        Ok(output) if output.status.success() => {
            "yes (the binary is built from the working tree, not necessarily from the commit)"
                .to_owned()
        }
        _ => "not known".to_owned(),
    }
}

fn machine_lines() -> Vec<String> {
    let unknown = || "not reported".to_owned();
    let memory = command_text("sysctl", &["-n", "hw.memsize"])
        .and_then(|text| text.parse::<u64>().ok())
        .map_or_else(unknown, |bytes| format!("{} GiB", bytes / (1 << 30)));
    vec![
        format!(
            "- Model: {}",
            command_text("sysctl", &["-n", "hw.model"]).unwrap_or_else(unknown)
        ),
        format!(
            "- Chip: {}",
            command_text("sysctl", &["-n", "machdep.cpu.brand_string"]).unwrap_or_else(unknown)
        ),
        format!(
            "- Cores (logical): {}",
            command_text("sysctl", &["-n", "hw.ncpu"]).unwrap_or_else(unknown)
        ),
        format!("- Memory: {memory}"),
        format!(
            "- OS: {} {} (macOS {})",
            std::env::consts::OS,
            std::env::consts::ARCH,
            command_text("sw_vers", &["-productVersion"]).unwrap_or_else(unknown)
        ),
        "- These figures are for this machine only.".to_owned(),
    ]
}

fn profile_manifest_note() -> String {
    match std::fs::read_to_string("Cargo.toml") {
        Ok(text) if text.contains("[profile") => {
            "the workspace Cargo.toml has a [profile] section: read it for opt-level and LTO".to_owned()
        }
        Ok(_) => "no [profile] section in the workspace Cargo.toml: the release defaults (opt-level 3, no LTO)".to_owned(),
        Err(_) => "the workspace Cargo.toml was not readable from this directory: opt-level and LTO not read".to_owned(),
    }
}

fn print_header(context: &Context) {
    let build = if cfg!(debug_assertions) {
        "debug (NOT A VALID MEASUREMENT; build with --release)"
    } else {
        "release"
    };
    let commit =
        command_text("git", &["rev-parse", "HEAD"]).unwrap_or_else(|| "unknown".to_owned());
    let dirty = working_tree_state();
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    println!("# TimeTravel scheduling-preparation measurement, contract 0.4, native Rust\n");
    if context.options.quick {
        println!("**QUICK SMOKE RUN: tiny sample counts; these figures are not measurements.**\n");
    }
    println!(
        "This is report A (native, typed entries, in-process). It contains no Node, WebAssembly or browser figure; those are in the separate Node/Wasm report.\n"
    );
    println!("## Run\n");
    println!("- Program: `schedule_measure` (timetravel-measure)");
    println!("- Commit: {commit}; working tree has uncommitted changes: {dirty}");
    println!("- Build profile: {build}; {}", profile_manifest_note());
    println!(
        "- Compiler: {}",
        command_text("rustc", &["--version"])
            .unwrap_or_else(|| "rustc --version not reported".to_owned())
    );
    println!(
        "- Clock: std::time::Instant (monotonic), around one query; the typed request building, the engine call and the drop of the result are inside the timer"
    );
    println!("- Run started (Unix time, s): {started}");
    println!(
        "- Sampling: warm-up up to {} queries (at most {:.1} s), measured up to {} queries (at most {:.1} s a case); warm-up runs are reported apart from the samples and never counted in them; every case prints the counts it actually took",
        context.plan.warm_up,
        context.plan.warm_up_limit.as_secs_f64(),
        context.plan.samples,
        context.plan.case_limit.as_secs_f64()
    );
    println!(
        "- Limit: --max-minutes {} (the run stops cleanly at it, exit status 3, and is not a pass)",
        context.options.max_minutes
    );
    println!(
        "- First-window budgets B1 (ms, informational thresholds): {:?}",
        context.options.b1_ms
    );
    println!(
        "- Short-window budgets (ms, taken as input): {:?}",
        context.options.window_budget_ms
    );
    println!("- Unit of every time in the tables: microseconds (µs)");
    println!("\n### Machine\n");
    for line in machine_lines() {
        println!("{line}");
    }
    println!("\nThe machine is idle only if you left it idle: nothing here controls other load.");
}

fn print_footer(context: &Context, stopped: bool) {
    println!("\n## Which conclusions this evidence supports, and which it does not\n");
    println!(
        "**Supports.** It is scheduling-preparation evidence: the distribution of the time one thread of this machine needed to prepare a window, a section or a rebuild with the native typed API, in the build and at the commit stated above, and how often that time missed the budgets stated. It supports statements of the form \"on this machine and build, preparing a 100 ms window of this density took p99 X µs in n samples\", \"the first replacement window after an edit took p99 X µs and missed a 2 ms budget in m of n edits\" and \"rebuilding the rest of a 4 s lookahead took p95 X µs\".\n"
    );
    println!(
        "**Does not support.** It does not support a hard real-time guarantee, any statement about audio dropouts or the audio callback (which is not measured and, by the execution model, does not call TimeTravel), any statement about another machine or build, about worst-case operating-system scheduling or about load (the program is single-threaded, uncontended, the engine allocates, and the worst observed time is a sample maximum, not a bound), and nothing about the browser or WebAssembly. A consumer that needs a guarantee sets its own margin over the worst observed time and prepares further ahead.\n"
    );
    println!(
        "**Choices made by this program where the contract leaves a value open.** The budgets for the short lookahead windows default to the same 1, 2 and 5 ms as B1 (the contract says the program takes a budget per window length as an input and prints it); the section tiles are one bar; the repeated-edit horizon placement and the edit position are drawn with a fixed-seed SplitMix64; a case stops sampling at --case-seconds and says so beside its sample count, so a heavy case may report fewer than 1,000 samples.\n"
    );
    println!(
        "**Computed, not measured.** Event counts named \"contract-computed\" come from contract 0.4 and are only checked here (a sample that returns another number fails the case); no time in this report is computed or estimated.\n"
    );
    if stopped {
        println!(
            "**THE RUN WAS STOPPED by --max-minutes; the report above is partial and not a pass.**"
        );
    }
    if context.check_failures > 0 {
        println!(
            "**{} case(s) FAILED a check of this program; see the Checks columns.**",
            context.check_failures
        );
    }
}

fn high_divisor_intro() -> Vec<String> {
    let lines = HIGH_DIVISORS
        .chunks(13)
        .map(|chunk| {
            chunk
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    vec![
        "The 64 divisions (the 64 values up to 1,000,000 with the most divisors, ties by value; timeline TW, 60 quarter-note BPM, 4/4, 1,000,000 Hz):".to_owned(),
        format!("```\n{lines}\n```"),
    ]
}

// ---------------------------------------------------------------------------
// The run
// ---------------------------------------------------------------------------

fn full_plan(options: &Options) -> Plan {
    if options.quick {
        Plan {
            warm_up: 3,
            samples: 20,
            warm_up_limit: Duration::from_millis(500),
            case_limit: Duration::from_secs_f64(options.case_seconds.min(2.0)),
        }
    } else {
        Plan {
            warm_up: 100,
            samples: 1_000,
            warm_up_limit: Duration::from_secs(10),
            case_limit: Duration::from_secs_f64(options.case_seconds),
        }
    }
}

fn run(options: Options) -> ExitCode {
    let limit = Duration::from_secs_f64(options.max_minutes * 60.0);
    let minutes = options.max_minutes;
    // The hang guard: a call that does not return is ended from outside.
    thread::spawn(move || {
        thread::sleep(limit + WATCHDOG_GRACE);
        eprintln!(
            "schedule_measure: stopped after {minutes} minutes without finishing (the hang guard, --max-minutes). The report above is partial; the run is not a pass."
        );
        std::process::exit(3);
    });
    let mut context = Context {
        deadline: Instant::now() + limit,
        plan: full_plan(&options),
        options,
        check_failures: 0,
    };
    if HIGH_DIVISORS
        .iter()
        .any(|value| *value == 0 || *value > 1_000_000)
    {
        eprintln!("schedule_measure: a high divisor is outside 1 to 1,000,000");
        return ExitCode::from(1);
    }
    print_header(&context);
    let short = short_window_cases(&context);
    print_group(&mut context, "A1. Short lookahead windows", &[], short);
    print_group(&mut context, "A2. Section queries", &[], section_cases());
    println!("\n## A3. Repeated edits (T1 and T2 apart)\n");
    for horizon in [1_u64, 4, 16] {
        if context.expired() {
            break;
        }
        run_edits(&mut context, horizon);
    }
    print_group(
        &mut context,
        "A4. Terminal and cap cases",
        &[],
        terminal_and_cap_cases(),
    );
    print_group(
        &mut context,
        "A5. `count` over the high-divisor workload",
        &high_divisor_intro(),
        high_divisor_cases(),
    );
    let stopped = context.expired();
    print_footer(&context, stopped);
    if stopped {
        ExitCode::from(3)
    } else if context.check_failures > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match parse_options(&arguments) {
        Ok(options) => run(options),
        Err(message) => {
            eprintln!("schedule_measure: {message}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
