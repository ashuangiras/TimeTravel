//! The Rust layer of the ramp spike.
//!
//! Three modes, all informational except `--check-only`:
//!
//! * `--check-only`: known-answer self-test of the lattice, of the `Num` accumulation (stable
//!   tier and the hidden `to_split_time` / `seconds` pair the engine uses for positions) and of
//!   the thresholds the engine's own fixtures and tests pin. The exit code is non-zero on any
//!   failure.
//! * `--internal [--out FILE]`: accumulate the bar starts of every case, rate and lattice with
//!   `Num` and no wire bound up to 1,024 steps, and report where the wide path is taken. This is
//!   internal arithmetic only. It is never mixed with the wire results.
//! * `--timings [--requests DIR] [--runs N]`: in-process timings (3,000 calls after 300
//!   warm-ups) of the shipped typed entry points, and of `answer_any_encoded` on request files
//!   written by `tools/run.py --dump-requests`. Informational, not a gate.

use std::hint::black_box;
use std::process::Command;
use std::time::Instant;
use timetravel_contract::{Assign, DurationUnit};
use timetravel_engine::api::{
    TypedChange, TypedCoordinate, TypedCountRequest, TypedCycleLength, TypedFraction, TypedInstant,
    TypedMeter, TypedPulseCountRequest, TypedPulsesRequest, TypedResolveRequest, TypedTempo,
    TypedWindow, TypedWindowRequest, answer_any_encoded, answer_count_typed,
    answer_pulse_count_typed, answer_pulses_typed, answer_resolve_typed, answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;
use timetravel_exact::{ExactError, ExactFraction, Num};

const N_STEPS: usize = 64;
const BARS: usize = 72;
const WARMUP: usize = 300;
const CALLS: usize = 3000;
const SAMPLE_RATES: [i128; 3] = [44_100, 48_000, 96_000];
const QS: [i128; 7] = [1, 2, 4, 8, 16, 32, 64];
const CASES: [(&str, i128, i128); 4] = [
    ("R1", 90, 150),
    ("R2", 150, 90),
    ("R3", 60, 180),
    ("R4", 180, 60),
];
const METERS: [(u64, u64, &[u64]); 6] = [
    (4, 4, &[1, 1, 1, 1]),
    (7, 8, &[2, 2, 3]),
    (3, 4, &[1, 1, 1]),
    (5, 8, &[3, 2]),
    (6, 8, &[3, 3]),
    (12, 8, &[3, 3, 3, 3]),
];

/// One bar-aligned step: a constant tempo `tn/td` (quarter-note BPM) and a meter.
#[derive(Clone)]
struct Step {
    tn: i128,
    td: i128,
    num: u64,
    den: u64,
    grouping: Vec<u64>,
}

fn step(tn: i128, td: i128, meter_index: usize) -> Step {
    let (num, den, grouping) = METERS[meter_index % METERS.len()];
    Step {
        tn,
        td,
        num,
        den,
        grouping: grouping.to_vec(),
    }
}

/// a = round(240 * sr * q / T_i) with T_i = ts + (te - ts) * i / (N - 1), a half going up,
/// in integers: x = 240 sr q (N-1) / (ts (N-1) + (te - ts) i), floor(x + 1/2) = (2 num + den) / (2 den).
fn lattice_a(sr: i128, q: i128, ts: i128, te: i128, i: i128) -> i128 {
    let last = N_STEPS as i128 - 1;
    let num = 240 * sr * q * last;
    let den = ts * last + (te - ts) * i;
    (2 * num + den) / (2 * den)
}

/// `total` steps of a ramp on the lattice; beyond the 64 ramp steps the 64 tempos repeat (a
/// sawtooth), and the meters keep cycling by step.
fn ramp_steps(case: &str, sr: i128, q: i128, total: usize) -> Vec<Step> {
    let (_, ts, te) = *CASES.iter().find(|c| c.0 == case).expect("case");
    (0..total)
        .map(|i| {
            let a = lattice_a(sr, q, ts, te, (i % N_STEPS) as i128);
            step(240 * sr * q, a, i)
        })
        .collect()
}

fn a_sum(sr: i128, q: i128, ts: i128, te: i128) -> i128 {
    (0..N_STEPS as i128)
        .map(|i| lattice_a(sr, q, ts, te, i))
        .sum()
}

/// Controls: distinct integers, distinct one-decimal tempos, two alternating tempos (4/4).
fn control_steps(kind: &str, total: usize) -> Vec<Step> {
    (0..total as i128)
        .map(|i| match kind {
            "integers" => step(100 + i, 1, 0),
            "decimals" => step(1000 + i, 10, 0),
            _ => step(100 + (i % 2), 1, 0),
        })
        .collect()
}

fn bar_length(sr: i128, s: &Step) -> Result<Num, ExactError> {
    // whole note = 240 sr / T = 240 sr td / tn frames; a bar is that times num/den.
    let whole = ExactFraction::new(240 * sr * s.td, s.tn)?;
    let meter = ExactFraction::new(i128::from(s.num), i128::from(s.den))?;
    Num::from_fraction(whole).times(&Num::from_fraction(meter))
}

/// The state after `bars` bars: the start of bar `bars + 1` as an unbounded `Num`.
struct Row {
    bars: usize,
    /// The start taken as ONE reduced fraction is above 2^127 - 1 (the stable `to_fraction`).
    wide: bool,
    /// The engine's own form of a position still fits: a whole frame, a remainder and the
    /// elapsed seconds, each reduced (the hidden `to_split_time` and `seconds`).
    position_fits: bool,
    digits: (usize, usize),
}

fn accumulate(sr: i128, steps: &[Step]) -> Result<Vec<Row>, ExactError> {
    let mut sum = Num::from_integer(0);
    let mut rows = Vec::with_capacity(steps.len());
    for (i, s) in steps.iter().enumerate() {
        sum = sum.plus(&bar_length(sr, s)?)?;
        let text = format!("{sum}");
        let (n, d) = text.split_once('/').unwrap_or((&text, "1"));
        let position_fits = sum
            .to_split_time()
            .and_then(|t| t.seconds(sr as u64))
            .is_ok();
        rows.push(Row {
            bars: i + 1,
            wide: sum.to_fraction().is_err(),
            position_fits,
            digits: (n.trim_start_matches('-').len(), d.len()),
        });
    }
    Ok(rows)
}

struct Summary {
    first_wide: Option<usize>,
    first_position_refused: Option<usize>,
    wide_steps: usize,
    digits_at_72: (usize, usize),
    digits_at_end: (usize, usize),
}

fn summarize(rows: &[Row]) -> Summary {
    let first_wide = rows.iter().find(|r| r.wide).map(|r| r.bars);
    let first_position_refused = rows.iter().find(|r| !r.position_fits).map(|r| r.bars);
    Summary {
        first_wide,
        first_position_refused,
        wide_steps: rows.iter().filter(|r| r.wide).count(),
        digits_at_72: rows.get(BARS - 1).map_or((0, 0), |r| r.digits),
        digits_at_end: rows.last().map_or((0, 0), |r| r.digits),
    }
}

// ---------------------------------------------------------------------------- self-test

struct Report {
    failed: usize,
}

impl Report {
    fn check(&mut self, name: &str, ok: bool) {
        if ok {
            println!("PASS {name}");
        } else {
            self.failed += 1;
            println!("FAIL {name}");
        }
    }
}

fn plain(tn: i128, td: i128, num: u64, den: u64, grouping: &[u64]) -> Step {
    Step {
        tn,
        td,
        num,
        den,
        grouping: grouping.to_vec(),
    }
}

fn frac(n: i128, d: i128) -> Num {
    Num::from_fraction(ExactFraction::new(n, d).expect("fraction"))
}

fn check_only() -> i32 {
    let mut r = Report { failed: 0 };

    // The lattice, with the values derived by hand for the Python tests.
    r.check(
        "lattice R1 44.1k q8 step 1 = 930,949",
        lattice_a(44_100, 8, 90, 150, 1) == 930_949,
    );
    r.check(
        "lattice R1 48k q8 step 0 = 1,024,000",
        lattice_a(48_000, 8, 90, 150, 0) == 1_024_000,
    );
    r.check(
        "lattice R1 48k q8 step 63 = 614,400",
        lattice_a(48_000, 8, 90, 150, 63) == 614_400,
    );
    r.check(
        "lattice R4 48k q8 step 0 = 512,000",
        lattice_a(48_000, 8, 180, 60, 0) == 512_000,
    );
    r.check("lattice tie rounds up (sr 1, q 1, 96 BPM)", {
        // x = 240 * 1 * 1 * 63 / (96 * 63) = 2.5, built with ts = te = 96
        lattice_a(1, 1, 96, 96, 5) == 3
    });

    // Scenario A of the scheduling experiment: 120 4/4 for two bars, then 90 7/8.
    let a = [
        plain(120, 1, 4, 4, &[1, 1, 1, 1]),
        plain(120, 1, 4, 4, &[1, 1, 1, 1]),
        plain(90, 1, 7, 8, &[2, 2, 3]),
        plain(90, 1, 7, 8, &[2, 2, 3]),
        plain(90, 1, 7, 8, &[2, 2, 3]),
    ];
    let mut sum = Num::from_integer(0);
    let mut starts = Vec::new();
    for s in &a {
        sum = sum
            .plus(&bar_length(48_000, s).expect("bar"))
            .expect("plus");
        starts.push(sum.clone());
    }
    let want = [96_000, 192_000, 304_000, 416_000, 528_000];
    r.check(
        "scenario A bar starts 2..6 = 96,000 192,000 304,000 416,000 528,000",
        starts
            .iter()
            .zip(want)
            .all(|(got, w)| got.compare(&Num::from_integer(w)).is_eq()),
    );

    // Scenario B: 140 4/4 twice, then 90 7/8: bar 3 starts at 1,152,000/7.
    let b = [plain(140, 1, 4, 4, &[2, 2]), plain(140, 1, 4, 4, &[2, 2])];
    let rows = accumulate(48_000, &b).expect("rows");
    let mut s3 = Num::from_integer(0);
    for s in &b {
        s3 = s3.plus(&bar_length(48_000, s).expect("bar")).expect("plus");
    }
    r.check(
        "scenario B bar 3 start = 1,152,000/7",
        s3.compare(&frac(1_152_000, 7)).is_eq(),
    );
    r.check(
        "scenario B positions fit",
        rows.iter().all(|x| x.position_fits),
    );

    // Refusal reach, pinned by the engine's fixtures and tests (see the wire reference).
    let coprime: Vec<Step> = [
        999_999_999_989_i128,
        999_999_999_961,
        999_999_999_959,
        999_999_999_937,
    ]
    .iter()
    .map(|t| plain(*t, 1, 4, 4, &[1, 1, 1, 1]))
    .collect();
    let rows = accumulate(48_000, &coprime).expect("rows");
    r.check(
        "four coprime 12-digit tempos: bar 4 start fits, bar 5 start does not",
        rows[2].position_fits && !rows[3].position_fits,
    );
    let decimals = control_steps("decimals", 30);
    let rows = accumulate(48_000, &decimals).expect("rows");
    r.check(
        "one-decimal tempos: a start that sums 17 answers, 18 is refused",
        rows[16].position_fits && !rows[17].position_fits,
    );
    let integers = control_steps("integers", 40);
    let rows = accumulate(48_000, &integers).expect("rows");
    r.check(
        "integer tempos: a start that sums 29 answers, 30 is refused",
        rows[28].position_fits && !rows[29].position_fits,
    );

    // Wide arithmetic is taken over and never refuses an intermediate.
    let big = Num::from_integer(i128::MAX)
        .times(&Num::from_integer(2))
        .expect("times");
    r.check(
        "2 (2^127 - 1) is wide as one fraction",
        big.to_fraction().is_err(),
    );
    r.check(
        "halved, the reduced value fits again",
        big.divided_by(&Num::from_integer(2))
            .expect("div")
            .to_fraction()
            .is_ok(),
    );

    // The ramp on the primary lattice stays inside, internally, for 1,024 steps.
    let rows = accumulate(48_000, &ramp_steps("R1", 48_000, 8, 1024)).expect("rows");
    r.check(
        "R1 48k q8: every start of 1,024 steps fits as one fraction",
        rows.iter().all(|x| !x.wide),
    );

    if r.failed == 0 {
        println!("all self-tests passed");
        0
    } else {
        println!("{} self-test(s) FAILED", r.failed);
        1
    }
}

// ---------------------------------------------------------------------------- internal

fn json_opt(v: Option<usize>) -> String {
    v.map_or_else(|| "null".to_string(), |n| n.to_string())
}

fn describe(label: &str, sr: i128, steps: &[Step]) -> (String, Summary) {
    let rows = accumulate(sr, steps).expect("accumulate");
    let s = summarize(&rows);
    let json = format!(
        "{{\"map\":\"{label}\",\"steps\":{},\"first_wide_bar\":{},\"first_position_refused_bar\":{},\"wide_steps\":{},\"digits_at_72\":[{},{}],\"digits_at_end\":[{},{}]}}",
        steps.len(),
        json_opt(s.first_wide),
        json_opt(s.first_position_refused),
        s.wide_steps,
        s.digits_at_72.0,
        s.digits_at_72.1,
        s.digits_at_end.0,
        s.digits_at_end.1
    );
    (json, s)
}

fn internal(out: Option<&str>) -> i32 {
    println!(
        "Internal arithmetic only (no wire bound): Num accumulation of bar starts to 1,024 steps."
    );
    println!(
        "'wide' = the start taken as one reduced fraction is above 2^127 - 1 (the wide path holds it)."
    );
    println!(
        "'position refused' = the whole frame, remainder or elapsed seconds, each reduced, is above 2^127 - 1."
    );
    let mut lines = Vec::new();
    let mut a_sums = Vec::new();
    for (case, ts, te) in CASES {
        for sr in SAMPLE_RATES {
            for q in QS {
                let steps = ramp_steps(case, sr, q, 1024);
                let label = format!("{case}-{sr}-q{q}");
                let (json, s) = describe(&label, sr, &steps);
                if q == 8 {
                    println!(
                        "{label:<14} 1024 steps: first wide bar {:>5}, first position refused {:>5}, digits at bar 72 {:?}, at 1024 {:?}",
                        json_opt(s.first_wide),
                        json_opt(s.first_position_refused),
                        s.digits_at_72,
                        s.digits_at_end
                    );
                }
                lines.push(json);
                a_sums.push(format!(
                    "{{\"map\":\"{label}\",\"a_sum\":{}}}",
                    a_sum(sr, q, ts, te)
                ));
            }
        }
    }
    for kind in ["integers", "decimals", "repeated"] {
        let steps = control_steps(kind, 1024);
        let label = format!("control-{kind}-48000");
        let (json, s) = describe(&label, 48_000, &steps);
        println!(
            "{label:<24} 1024 steps: first wide bar {:>5}, first position refused {:>5}, wide steps {}, digits at bar 72 {:?}, at 1024 {:?}",
            json_opt(s.first_wide),
            json_opt(s.first_position_refused),
            s.wide_steps,
            s.digits_at_72,
            s.digits_at_end
        );
        lines.push(json);
    }
    if let Some(path) = out {
        let body = format!(
            "{{\"maps\":[{}],\"lattice\":[{}]}}\n",
            lines.join(",\n"),
            a_sums.join(",\n")
        );
        if let Err(e) = std::fs::write(path, body) {
            eprintln!("cannot write {path}: {e}");
            return 1;
        }
        println!("wrote {path}");
    }
    0
}

// ---------------------------------------------------------------------------- timings

struct Stats {
    p50: f64,
    p95: f64,
    max: f64,
}

fn measure(mut f: impl FnMut(usize)) -> Stats {
    for i in 0..WARMUP {
        f(i);
    }
    let mut times = Vec::with_capacity(CALLS);
    for i in 0..CALLS {
        let started = Instant::now();
        f(i);
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    let at = |p: f64| times[((times.len() - 1) as f64 * p).round() as usize];
    Stats {
        p50: at(0.50),
        p95: at(0.95),
        max: times[times.len() - 1],
    }
}

fn row(label: &str, s: &Stats) {
    println!("  {label:<40} {:>9.4} {:>9.4} {:>9.4}", s.p50, s.p95, s.max);
}

/// The tempo text of the rule under test: reduced first; an integer below 10^6 as an integer,
/// else `n/d`.
fn tempo_text(s: &Step) -> String {
    let f = ExactFraction::new(s.tn, s.td).expect("tempo");
    if f.denominator() == 1 && f.numerator() < 1_000_000 {
        f.numerator().to_string()
    } else {
        format!("{}/{}", f.numerator(), f.denominator())
    }
}

fn typed_tempo(s: &Step) -> TypedTempo {
    TypedTempo {
        value: tempo_text(s),
        note: CountedNote::Quarter,
        dotted: false,
    }
}

fn typed_meter(s: &Step) -> TypedMeter {
    TypedMeter {
        numerator: s.num,
        denominator: s.den,
    }
}

struct Typed {
    tempo: TypedTempo,
    meter: TypedMeter,
    grouping: Vec<u64>,
    changes: Vec<TypedChange>,
    starts: Vec<i128>,
}

fn typed_map(sr: i128, steps: &[Step]) -> Typed {
    let changes = steps
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, s)| TypedChange {
            bar: i as i64 + 1,
            tempo: typed_tempo(s),
            meter: typed_meter(s),
            beat_grouping: s.grouping.clone(),
        })
        .collect();
    // bar starts (whole frames) of bars 1..=BARS+1, the last step holding for the extra bars
    let mut sum = Num::from_integer(0);
    let mut starts = vec![0];
    for b in 0..BARS {
        let s = &steps[b.min(steps.len() - 1)];
        sum = sum.plus(&bar_length(sr, s).expect("bar")).expect("plus");
        starts.push(
            sum.floor()
                .expect("floor")
                .to_fraction()
                .expect("fits")
                .numerator(),
        );
    }
    Typed {
        tempo: typed_tempo(&steps[0]),
        meter: typed_meter(&steps[0]),
        grouping: steps[0].grouping.clone(),
        changes,
        starts,
    }
}

fn coordinate(bar: i64) -> TypedCoordinate {
    TypedCoordinate {
        bar,
        span: 1,
        fraction: TypedFraction {
            numerator: 0,
            denominator: 1,
        },
    }
}

fn build_commit() -> String {
    let run = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let head = run(&["rev-parse", "HEAD"]);
    let dirty = run(&["status", "--porcelain", "--", "../../crates"]);
    format!(
        "{head}{}",
        if dirty.is_empty() {
            ""
        } else {
            " (shipped crates dirty)"
        }
    )
}

fn timings(requests: Option<&str>, runs: usize) -> i32 {
    let sr = 48_000;
    let steps = ramp_steps("R1", sr, 8, N_STEPS);
    let m = typed_map(sr, &steps);
    println!(
        "In-process timings, release build, {CALLS} calls after {WARMUP} warm-ups, ms. Informational, not a gate."
    );
    println!(
        "map: R1, 48 kHz, q 8, {BARS} bars, {} changes",
        m.changes.len()
    );
    println!("commit the binary was built from: {}", build_commit());
    let mid = BARS / 2;
    let window = TypedWindow {
        first_frame: m.starts[mid - 1],
        end_frame_exclusive: m.starts[mid],
    };
    let whole = TypedWindow {
        first_frame: 0,
        end_frame_exclusive: m.starts[BARS],
    };
    let version = "0.8".to_string();
    let resolve = TypedResolveRequest {
        version: version.clone(),
        tempo: m.tempo.clone(),
        meter: m.meter,
        beat_grouping: m.grouping.clone(),
        sample_rate: sr as u64,
        changes: m.changes.clone(),
        points: (1..=BARS as i64).map(coordinate).collect(),
        divisions: Vec::new(),
        frame_rounding: FrameRounding::Off,
    };
    let win = TypedWindowRequest {
        version: version.clone(),
        tempo: m.tempo.clone(),
        meter: m.meter,
        beat_grouping: m.grouping.clone(),
        sample_rate: sr as u64,
        changes: m.changes.clone(),
        window,
        divisions: vec![2, 3],
        assign: Assign::Time,
        frame_rounding: FrameRounding::Off,
    };
    let count = TypedCountRequest {
        version: version.clone(),
        tempo: m.tempo.clone(),
        meter: m.meter,
        beat_grouping: m.grouping.clone(),
        sample_rate: sr as u64,
        changes: m.changes.clone(),
        window: whole,
        divisions: vec![2, 3],
        assign: Assign::Time,
    };
    let cycle = TypedCycleLength {
        amount: TypedFraction {
            numerator: 3,
            denominator: 8,
        },
        unit: DurationUnit::WholeNotes,
    };
    let pulses = TypedPulsesRequest {
        version: version.clone(),
        tempo: m.tempo.clone(),
        meter: m.meter,
        beat_grouping: m.grouping.clone(),
        sample_rate: sr as u64,
        changes: m.changes.clone(),
        cycle_length: cycle,
        anchor: TypedInstant::Coordinate(coordinate(1)),
        window,
        assign: Assign::Time,
        frame_rounding: FrameRounding::Off,
    };
    let pulse_count = TypedPulseCountRequest {
        version,
        tempo: m.tempo.clone(),
        meter: m.meter,
        beat_grouping: m.grouping.clone(),
        sample_rate: sr as u64,
        changes: m.changes.clone(),
        cycle_length: cycle,
        anchor: TypedInstant::Coordinate(coordinate(1)),
        window: whole,
        assign: Assign::Time,
    };
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    if let Some(dir) = requests {
        for op in [
            "grid",
            "resolve",
            "locate",
            "offset",
            "window",
            "count",
            "phase",
            "unphase",
            "coincidence",
            "pulses",
            "pulse-count",
            "reexpress",
        ] {
            match std::fs::read(format!("{dir}/{op}.json")) {
                Ok(bytes) => files.push((op.to_string(), bytes)),
                Err(e) => eprintln!("skipping {op}: {e}"),
            }
        }
    }
    for run in 1..=runs {
        println!("\nrun {run} of {runs}");
        println!(
            "  {:<40} {:>9} {:>9} {:>9}",
            "case (typed entry points)", "p50 ms", "p95 ms", "max ms"
        );
        row(
            "resolve, 72 bar starts",
            &measure(|_| {
                black_box(answer_resolve_typed(black_box(&resolve)).expect("resolve"));
            }),
        );
        row(
            "window, one bar, divisions [2,3]",
            &measure(|_| {
                black_box(answer_window_typed(black_box(&win)).expect("window"));
            }),
        );
        row(
            "count, whole map, divisions [2,3]",
            &measure(|_| {
                black_box(answer_count_typed(black_box(&count)).expect("count"));
            }),
        );
        row(
            "pulses, one bar, 3/8 whole note",
            &measure(|_| {
                black_box(answer_pulses_typed(black_box(&pulses)).expect("pulses"));
            }),
        );
        row(
            "pulse-count, whole map",
            &measure(|_| {
                black_box(answer_pulse_count_typed(black_box(&pulse_count)).expect("pulse-count"));
            }),
        );
        if !files.is_empty() {
            println!(
                "  {:<40} {:>9} {:>9} {:>9}",
                "case (answer_any_encoded, one bar)", "p50 ms", "p95 ms", "max ms"
            );
            for (op, bytes) in &files {
                row(
                    op,
                    &measure(|_| {
                        black_box(answer_any_encoded(black_box(bytes)).expect("request is valid"));
                    }),
                );
            }
        }
    }
    0
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let code = if args.iter().any(|a| a == "--check-only") {
        check_only()
    } else if args.iter().any(|a| a == "--internal") {
        internal(value("--out").as_deref())
    } else if args.iter().any(|a| a == "--timings") {
        let runs = value("--runs").and_then(|v| v.parse().ok()).unwrap_or(3);
        timings(value("--requests").as_deref(), runs)
    } else {
        eprintln!(
            "usage: ramp-spike --check-only | --internal [--out FILE] | --timings [--requests DIR] [--runs N]"
        );
        2
    };
    std::process::exit(code);
}
