//! Scheduling experiment: pre-roll, a tempo and meter change, adjacent lookahead
//! windows and a later edit that keeps what was already handed over, using only
//! the shipped typed API of contract 0.7.
//!
//! The pass/fail checks come first (one line each), then the informational
//! timings and the edit wait, kept apart: a timing is a measurement of the
//! entry points, the wait is a consequence of the caller's next-bar edit rule.

mod engine;
mod model;
mod oracle;
mod scheduler;
mod timing;

use model::{Def, Event, Map};
use oracle::Rat;
use scheduler::Schedule;
use std::process::ExitCode;
use timetravel_contract::{Assign, Position};

const SAMPLE_RATE: u64 = 48_000;
const WINDOW: i128 = 80_000;
/// The commit horizon: W1 to W4 are handed over.
const HORIZON: i128 = 224_000;
/// The whole range the scheduling scenario covers.
const FROM: i128 = -96_000;
const TO: i128 = 544_000;

type Row = (i64, u64, i128);
/// A labelled edit wait, in frames.
type Waits = Vec<(String, Rat)>;
/// Window bounds, adjacent `[first, end)` pairs.
type Bounds = Vec<(i128, i128)>;

/// The expected ticks of each window on the old map, derived independently of
/// the engine (exact fractions, Python, then cross-checked with the shipped CLI).
const OLD_TABLE: [&[Row]; 8] = [
    &[
        (0, 1, -96_000),
        (0, 2, -72_000),
        (0, 3, -48_000),
        (0, 4, -24_000),
    ],
    &[(1, 1, 0), (1, 2, 24_000), (1, 3, 48_000)],
    &[(1, 4, 72_000), (2, 1, 96_000), (2, 2, 120_000)],
    &[(2, 3, 144_000), (2, 4, 168_000), (3, 1, 192_000)],
    &[(3, 2, 224_000), (3, 3, 256_000)],
    &[(4, 1, 304_000), (4, 2, 336_000), (4, 3, 368_000)],
    &[(5, 1, 416_000), (5, 2, 448_000)],
    &[(5, 3, 480_000), (6, 1, 528_000)],
];

/// The same windows on the edited map (bar 4 on at 60 BPM, 7/8 grouped 2+2+3).
const NEW_TABLE: [&[Row]; 8] = [
    OLD_TABLE[0],
    OLD_TABLE[1],
    OLD_TABLE[2],
    OLD_TABLE[3],
    OLD_TABLE[4],
    &[(4, 1, 304_000), (4, 2, 352_000)],
    &[(4, 3, 400_000)],
    &[(5, 1, 472_000), (5, 2, 520_000)],
];

fn map_a() -> Map {
    Map::new(SAMPLE_RATE, Def::new("120", 4, 4, &[1, 1, 1, 1]))
        .with_change(3, Def::new("90", 7, 8, &[2, 2, 3]))
}

fn edit_a() -> Def {
    Def::new("60", 7, 8, &[2, 2, 3])
}

fn bounds_a() -> Vec<(i128, i128)> {
    (0..8)
        .map(|i| (FROM + WINDOW * i, FROM + WINDOW * (i + 1)))
        .collect()
}

struct Report {
    passed: usize,
    failed: usize,
}

impl Report {
    fn check(&mut self, id: &str, what: &str, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.passed += 1;
                println!("PASS {id}: {what}");
            }
            Err(why) => {
                self.failed += 1;
                println!("FAIL {id}: {what}\n       {why}");
            }
        }
    }
}

fn ensure(condition: bool, why: impl FnOnce() -> String) -> Result<(), String> {
    if condition { Ok(()) } else { Err(why()) }
}

fn rows(positions: &[Position]) -> Result<Vec<Row>, String> {
    Ok(engine::events(positions)?
        .iter()
        .map(|e| (e.bar, e.span, e.frame))
        .collect())
}

fn table(window: &[Row]) -> Vec<Row> {
    window.to_vec()
}

fn describe(event: &Event) -> String {
    format!(
        "{}.{} @ {} {}/{}",
        event.bar,
        event.span,
        event.frame,
        event.rem.numer(),
        event.rem.denom()
    )
}

/// A schedule's cached windows against a literal table, the oracle and `count`.
fn check_windows(
    schedule: &Schedule,
    expected: &[&[Row]],
    divisions: &[u64],
) -> Result<(), String> {
    for (i, window) in schedule.windows.iter().enumerate() {
        let got = rows(&window.positions)?;
        ensure(got == table(expected[i]), || {
            format!("W{} holds {got:?}, expected {:?}", i + 1, expected[i])
        })?;
        let oracle: Vec<Row> =
            oracle::window(&schedule.map, window.first, window.end, schedule.assign)
                .iter()
                .map(|e| (e.bar, e.span, e.frame))
                .collect();
        ensure(oracle == got, || {
            format!(
                "W{} differs from the oracle: {got:?} against {oracle:?}",
                i + 1
            )
        })?;
        let counted = engine::count(
            &schedule.map,
            window.first,
            window.end,
            divisions,
            schedule.assign,
        )?;
        ensure(counted == got.len() as u128, || {
            format!("W{}: count {counted}, positions {}", i + 1, got.len())
        })?;
    }
    Ok(())
}

fn scenario_a(report: &mut Report, waits: &mut Waits) -> Result<(), String> {
    let old_map = map_a();
    println!("\n== Scenario A: 48 kHz, 120 BPM 4/4 from bar 0, 90 BPM 7/8 [2,2,3] from bar 3 ==");

    let mut schedule = Schedule::build(old_map.clone(), &bounds_a(), &[1], Assign::Time)?;
    report.check(
        "C1",
        "old schedule: W1-W8 equal the independent table, the oracle and count (22 ticks)",
        check_windows(&schedule, &OLD_TABLE, &[1]).and_then(|()| {
            let total: usize = schedule.windows.iter().map(|w| w.positions.len()).sum();
            ensure(total == 22, || format!("{total} ticks, expected 22"))
        }),
    );
    report.check(
        "C2",
        "pre-roll: W1 holds exactly the four count-in ticks (bar 0); bar 1 starts at frame 0 in W2",
        (|| {
            let w1 = rows(&schedule.windows[0].positions)?;
            ensure(w1.len() == 4 && w1.iter().all(|r| r.0 == 0), || {
                format!("W1 = {w1:?}")
            })?;
            let w2 = rows(&schedule.windows[1].positions)?;
            ensure(w2.first() == Some(&(1, 1, 0)), || format!("W2 = {w2:?}"))
        })(),
    );
    report.check(
        "C3",
        "change at the join: W4 ends with 3.1 at 192,000; 3.2 at 224,000 is in W5, not W4",
        (|| {
            let w4 = rows(&schedule.windows[3].positions)?;
            let w5 = rows(&schedule.windows[4].positions)?;
            ensure(w4.last() == Some(&(3, 1, 192_000)), || {
                format!("W4 = {w4:?}")
            })?;
            ensure(!w4.iter().any(|r| r.2 == 224_000), || {
                "224,000 in W4".to_string()
            })?;
            ensure(w5.first() == Some(&(3, 2, 224_000)), || {
                format!("W5 = {w5:?}")
            })
        })(),
    );

    schedule.commit(HORIZON)?;
    let committed_before: Vec<Vec<Position>> = schedule.windows[..4]
        .iter()
        .map(|w| w.positions.clone())
        .collect();
    let old_w5 = schedule.windows[4].positions.clone();
    let point = schedule.edit_point(HORIZON)?;
    let wait = point.at.time().sub(Rat::int(HORIZON));
    report.check(
        "C4",
        "commit W1-W4 at 224,000; the next-bar rule picks bar 4 at 304,000 (wait 80,000 frames)",
        (|| {
            ensure(schedule.horizon() == Some(HORIZON), || {
                "horizon not set".to_string()
            })?;
            ensure(point.bar == 4 && point.at.frame == 304_000, || {
                describe(&point.at)
            })?;
            ensure(wait == Rat::int(80_000), || {
                "wait is not 80,000 frames".to_string()
            })
        })(),
    );

    let calls_before = schedule.calls;
    let outcome = schedule.apply_edit(4, edit_a())?;
    report.check(
        "C5",
        "edit at bar 4: W5 retained from the cache, W6-W8 replaced (3 window calls)",
        (|| {
            ensure(outcome.committed == [0, 1, 2, 3], || {
                format!("{:?}", outcome.committed)
            })?;
            ensure(outcome.retained == [4], || {
                format!("retained {:?}", outcome.retained)
            })?;
            ensure(outcome.replaced == [5, 6, 7], || {
                format!("replaced {:?}", outcome.replaced)
            })?;
            let made = schedule.calls.window - calls_before.window;
            ensure(made == 3, || format!("{made} window calls, expected 3"))?;
            ensure(schedule.windows[4].positions == old_w5, || {
                "W5 changed".to_string()
            })
        })(),
    );
    report.check(
        "C6",
        "committed W1-W4 are identical to before the edit; the 256,000 event (3.3) is uncommitted and unaffected",
        (|| {
            for (i, before) in committed_before.iter().enumerate() {
                ensure(&schedule.windows[i].positions == before, || format!("W{} changed", i + 1))?;
            }
            let w5 = &schedule.windows[4];
            ensure(!w5.committed && w5.first >= HORIZON, || "W5 is committed".to_string())?;
            let event = engine::events(&w5.positions)?
                .into_iter()
                .find(|e| e.frame == 256_000)
                .ok_or("256,000 not in W5")?;
            ensure(event.bar == 3 && event.span == 3, || describe(&event))?;
            let old = engine::resolve(&old_map, &[(3, 3, 0, 1)])?;
            let new = engine::resolve(&schedule.map, &[(3, 3, 0, 1)])?;
            ensure(old == new, || "3.3 resolves differently after the edit".to_string())
        })(),
    );

    let fresh = engine::window(&schedule.map, FROM, TO, &[1], Assign::Time)?.positions;
    report.check(
        "C7",
        "assembled schedule = one fresh new-map query, in order (20 ticks), each boundary event once",
        (|| {
            let assembled = schedule.positions();
            ensure(assembled == fresh, || "assembled differs from the fresh query".to_string())?;
            ensure(assembled.len() == 20, || format!("{} ticks", assembled.len()))?;
            check_windows(&schedule, &NEW_TABLE, &[1])?;
            let events = engine::events(&assembled)?;
            let oracle_all = oracle::window(&schedule.map, FROM, TO, Assign::Time);
            ensure(events == oracle_all, || "assembled differs from the oracle".to_string())?;
            for pair in events.windows(2) {
                ensure(pair[0].time() < pair[1].time(), || {
                    format!("not strictly ascending at {}", describe(&pair[1]))
                })?;
            }
            for w in &schedule.windows {
                let at_start = events.iter().filter(|e| e.frame == w.first).count();
                let expected = oracle_all.iter().filter(|e| e.frame == w.first).count();
                ensure(at_start == expected && at_start <= 1, || {
                    format!("{at_start} events at the boundary {}", w.first)
                })?;
            }
            for boundary in [144_000, 224_000, 304_000] {
                let n = events.iter().filter(|e| e.frame == boundary).count();
                ensure(n == 1, || format!("boundary event {boundary} appears {n} times"))?;
            }
            // A retained or replaced window equals a fresh query of its own range.
            for (i, w) in schedule.windows.iter().enumerate() {
                let again = engine::window(&schedule.map, w.first, w.end, &[1], Assign::Time)?;
                ensure(again.positions == w.positions, || format!("W{} is stale", i + 1))?;
            }
            Ok(())
        })(),
    );

    report.check(
        "C8",
        "coordinates before the edit are identical on any edit at bar 3, 4 or 5 (API property)",
        (|| {
            let old_all = engine::window(&old_map, FROM, TO, &[1], Assign::Time)?.positions;
            for bar in [3, 4, 5] {
                let start = oracle::bar_start(&old_map, bar);
                let edited = old_map.with_change(bar, edit_a());
                let new_all = engine::window(&edited, FROM, TO, &[1], Assign::Time)?.positions;
                let before = |p: &Position| engine::event(p).map(|e| e.time() < start);
                let mut changed_after = false;
                for (old, new) in old_all.iter().zip(&new_all) {
                    if before(old)? {
                        ensure(old == new, || {
                            format!("edit at bar {bar} moved an earlier tick")
                        })?;
                    } else if old != new {
                        changed_after = true;
                    }
                }
                ensure(changed_after, || {
                    format!("edit at bar {bar} changed nothing")
                })?;
            }
            Ok(())
        })(),
    );

    report.check(
        "C9",
        "an edit at bar 3 (start 192,000, before the horizon): the scheduler refuses it; the API alone allows it and moves 3.2 from 224,000 to 240,000",
        (|| {
            let mut other = Schedule::build(old_map.clone(), &bounds_a(), &[1], Assign::Time)?;
            other.commit(HORIZON)?;
            let refused = other.apply_edit(3, edit_a());
            ensure(
                matches!(&refused, Err(why) if why.contains("before the committed horizon")),
                || "the scheduler did not refuse the edit".to_string(),
            )?;
            let old = engine::resolve(&old_map, &[(3, 2, 0, 1)])?;
            let new = engine::resolve(&old_map.with_change(3, edit_a()), &[(3, 2, 0, 1)])?;
            let (old, new) = (engine::event(&old[0])?, engine::event(&new[0])?);
            ensure(old.frame == 224_000 && new.frame == 240_000, || {
                format!("{} then {}", describe(&old), describe(&new))
            })
        })(),
    );

    report.check(
        "C10",
        "resolve by coordinate on both maps: 0.4, 3.3 unchanged; 4.2 + 1/2 span 376,000; 5.1 472,000",
        (|| {
            let points = [(0, 4, 0, 1), (3, 3, 0, 1), (4, 2, 1, 2), (5, 1, 0, 1)];
            let old = engine::frames(&engine::resolve(&old_map, &points)?)?;
            let new = engine::frames(&engine::resolve(&schedule.map, &points)?)?;
            ensure(old == [-24_000, 256_000, 352_000, 416_000], || format!("old {old:?}"))?;
            ensure(new == [-24_000, 256_000, 376_000, 472_000], || format!("new {new:?}"))
        })(),
    );
    waits.push((
        "A: horizon 224,000, edit at bar 4 (start 304,000)".to_string(),
        wait,
    ));
    Ok(())
}

fn map_b() -> Map {
    Map::new(SAMPLE_RATE, Def::new("140", 4, 4, &[2, 2]))
        .with_change(3, Def::new("90", 7, 8, &[3, 2, 2]))
}

fn edit_b() -> Def {
    Def::new("60", 7, 8, &[3, 2, 2])
}

/// Window bounds for the fractional variant. 2.1 sits at 82,285 5/7, so its
/// exact-time window is [0, 82,286) and its nearest-frame (82,286) window is the next.
const BOUNDS_B: [(i128, i128); 4] = [
    (0, 82_286),
    (82_286, 164_572),
    (164_572, 276_572),
    (276_572, 400_000),
];

fn scenario_b(report: &mut Report, waits: &mut Waits) -> Result<(), String> {
    println!(
        "\n== Scenario B (fractional frames): 140 BPM 4/4 [2,2], 90 BPM 7/8 [3,2,2] from bar 3 =="
    );
    for (assign, label, id, owner_of_2_1) in [
        (Assign::Time, "time", "C11", 0),
        (Assign::NearestFrame, "nearest-frame", "C12", 1),
    ] {
        let old_map = map_b();
        let mut schedule = Schedule::build(old_map.clone(), &BOUNDS_B, &[1], assign)?;
        report.check(
            &format!("{id}a"),
            &format!(
                "assign {label}: windows tile, each tick in exactly one window, 2.1 in W{}",
                owner_of_2_1 + 1
            ),
            (|| {
                let single = engine::window(&old_map, 0, 400_000, &[1], assign)?.positions;
                ensure(schedule.positions() == single, || {
                    "concatenation differs from one query".to_string()
                })?;
                let mut seen = 0;
                for (i, w) in schedule.windows.iter().enumerate() {
                    let events = engine::events(&w.positions)?;
                    let expected = oracle::window(&old_map, w.first, w.end, assign);
                    ensure(events == expected, || {
                        format!("W{} differs from the oracle", i + 1)
                    })?;
                    let counted = engine::count(&old_map, w.first, w.end, &[1], assign)?;
                    ensure(counted == events.len() as u128, || {
                        format!("W{} count {counted}", i + 1)
                    })?;
                    seen += events.len();
                    for (bar, span, frame, rem) in [
                        (2, 1, 82_285, Rat::new(5, 7)),
                        (3, 1, 164_571, Rat::new(3, 7)),
                        (4, 1, 276_571, Rat::new(3, 7)),
                    ] {
                        let here = events
                            .iter()
                            .any(|e| (e.bar, e.span, e.frame, e.rem) == (bar, span, frame, rem));
                        let wanted = match (bar, i) {
                            (2, i) => i == owner_of_2_1,
                            (3, i) => i == 1,
                            (_, i) => i == 2,
                        };
                        ensure(here == wanted, || {
                            format!("{bar}.{span} at {frame} {rem:?}: in W{} is {here}", i + 1)
                        })?;
                    }
                }
                ensure(seen == single.len(), || {
                    format!("{seen} ticks in windows, {} in one query", single.len())
                })
            })(),
        );

        schedule.commit(164_572)?;
        let committed_before: Vec<Vec<Position>> = schedule.windows[..2]
            .iter()
            .map(|w| w.positions.clone())
            .collect();
        let point = schedule.edit_point(164_572)?;
        let wait = point.at.time().sub(Rat::int(164_572));
        let outcome = schedule.apply_edit(4, edit_b())?;
        report.check(
            &format!("{id}b"),
            &format!("assign {label}: commit W1-W2 at 164,572, edit at bar 4 (276,571 3/7); W3-W4 replaced, result = fresh query"),
            (|| {
                ensure(point.bar == 4 && (point.at.frame, point.at.rem) == (276_571, Rat::new(3, 7)), || describe(&point.at))?;
                ensure(wait == Rat::new(783_996, 7), || "wait is not 111,999 3/7 frames".to_string())?;
                ensure(outcome.committed == [0, 1], || format!("{:?}", outcome.committed))?;
                // W3 ends at 276,572, after the edit bar's whole-frame start: it is queried again.
                ensure(outcome.retained.is_empty() && outcome.replaced == [2, 3], || {
                    format!("retained {:?}, replaced {:?}", outcome.retained, outcome.replaced)
                })?;
                for (i, before) in committed_before.iter().enumerate() {
                    ensure(&schedule.windows[i].positions == before, || format!("W{} changed", i + 1))?;
                }
                let fresh = engine::window(&schedule.map, 0, 400_000, &[1], assign)?.positions;
                ensure(schedule.positions() == fresh, || "assembled differs from the fresh query".to_string())?;
                let oracle_all = oracle::window(&schedule.map, 0, 400_000, assign);
                ensure(engine::events(&fresh)? == oracle_all, || "fresh query differs from the oracle".to_string())
            })(),
        );
        waits.push((
            format!("B ({label}): horizon 164,572, edit at bar 4 (start 276,571 3/7)"),
            wait,
        ));
    }
    Ok(())
}

const TEMPOS_16: [&str; 16] = [
    "120", "96", "132", "90", "108", "144", "100", "84", "126", "110", "92", "138", "104", "116",
    "88", "150",
];

/// A representative 16-change map: a change at every bar from 2 to 17, cycling
/// 4/4, 7/8, 3/4 and 6/8 with 16 different integer tempos.
fn map_16() -> Map {
    let mut map = Map::new(SAMPLE_RATE, Def::new("120", 4, 4, &[1, 1, 1, 1]));
    for (i, tempo) in TEMPOS_16.iter().enumerate() {
        let def = match i % 4 {
            0 => Def::new(tempo, 4, 4, &[1, 1, 1, 1]),
            1 => Def::new(tempo, 7, 8, &[2, 2, 3]),
            2 => Def::new(tempo, 3, 4, &[1, 1, 1]),
            _ => Def::new(tempo, 6, 8, &[3, 3]),
        };
        map = map.with_change(i as i64 + 2, def);
    }
    map
}

fn bounds_16(map: &Map) -> Vec<(i128, i128)> {
    let end = oracle::bar_start(map, 18).floor() + 1;
    let mut bounds = Vec::new();
    let mut first = FROM;
    while first < end {
        bounds.push((first, first + WINDOW));
        first += WINDOW;
    }
    bounds
}

fn scenario_c(report: &mut Report) -> Result<(), String> {
    println!("\n== Scenario C: a representative 16-change map (bars 2-17, 4/4, 7/8, 3/4, 6/8) ==");
    let map = map_16();
    let bounds = bounds_16(&map);
    report.check(
        "C13",
        &format!(
            "{} adjacent windows tile the 16-change map and equal the oracle and one query",
            bounds.len()
        ),
        (|| {
            let schedule = Schedule::build(map.clone(), &bounds, &[1], Assign::Time)?;
            let last = bounds[bounds.len() - 1].1;
            let single = engine::window(&map, FROM, last, &[1], Assign::Time)?.positions;
            ensure(schedule.positions() == single, || {
                "concatenation differs from one query".to_string()
            })?;
            ensure(
                engine::events(&single)? == oracle::window(&map, FROM, last, Assign::Time),
                || "differs from the oracle".to_string(),
            )?;
            ensure(!single.is_empty(), || "no ticks".to_string())
        })(),
    );
    Ok(())
}

fn print_waits(waits: &[(String, Rat)]) {
    println!("\n== Edit wait: a consequence of the next-bar rule, not a call time ==");
    for (label, wait) in waits {
        println!(
            "  {label}: {}/{} frames = {:.4} s",
            wait.numer(),
            wait.denom(),
            wait.seconds(SAMPLE_RATE)
        );
    }
}

fn run_timings() {
    use timetravel_engine::api::{answer_count_typed, answer_window_typed};
    println!("\n== Native call timings (informational; reference 0.5 ms) ==");
    if cfg!(debug_assertions) {
        println!("  WARNING: a debug build; run with --release for representative numbers");
    }
    let none = Map::new(SAMPLE_RATE, Def::new("120", 4, 4, &[1, 1, 1, 1]));
    let two = map_a();
    let sixteen = map_16();
    let cases: [(&str, &Map, Bounds); 3] = [
        ("no change", &none, bounds_a()),
        ("1 change", &two, bounds_a()),
        ("16 changes", &sixteen, bounds_16(&sixteen)),
    ];
    timing::print_header();
    let (warmup, calls) = (300, 3_000);
    for (name, map, bounds) in &cases {
        for divisions in [&[1][..], &[1, 2, 4][..]] {
            let requests: Vec<_> = bounds
                .iter()
                .map(|(a, b)| engine::window_request(map, *a, *b, divisions, Assign::Time))
                .collect();
            let stats = timing::measure(warmup, calls, |i| {
                let result = answer_window_typed(&requests[i % requests.len()]);
                std::hint::black_box(&result);
            });
            timing::print_row(&format!("window {name}, divisions {divisions:?}"), &stats);
        }
    }
    let requests: Vec<_> = cases[2]
        .2
        .iter()
        .map(|(a, b)| engine::count_request(&sixteen, *a, *b, &[1, 2, 4], Assign::Time))
        .collect();
    let stats = timing::measure(warmup, calls, |i| {
        let result = answer_count_typed(&requests[i % requests.len()]);
        std::hint::black_box(&result);
    });
    timing::print_row("count 16 changes, divisions [1, 2, 4]", &stats);
    let bars: Vec<i64> = (2..=100).collect();
    let stats = timing::measure(warmup, calls, |_| {
        std::hint::black_box(engine::resolve_bar_starts(&sixteen, &bars)).ok();
    });
    timing::print_row("resolve 99 bar starts (edit-point search), 16 ch.", &stats);
    let one_bar = [6_i64];
    let stats = timing::measure(warmup, calls, |_| {
        std::hint::black_box(engine::resolve_bar_starts(&sixteen, &one_bar)).ok();
    });
    timing::print_row("resolve 1 bar start (edit check), 16 changes", &stats);
    let stats = timing::measure(warmup, calls, |i| {
        let (a, b) = cases[2].2[i % cases[2].2.len()];
        std::hint::black_box(engine::window_request(&sixteen, a, b, &[1], Assign::Time));
    });
    timing::print_row("build one window request (16 changes), no call", &stats);
}

fn main() -> ExitCode {
    let timings = !std::env::args().any(|a| a == "--check-only");
    let mut report = Report {
        passed: 0,
        failed: 0,
    };
    let mut waits = Vec::new();
    for outcome in [
        scenario_a(&mut report, &mut waits),
        scenario_b(&mut report, &mut waits),
        scenario_c(&mut report),
    ] {
        if let Err(why) = outcome {
            println!("FAIL setup: {why}");
            report.failed += 1;
        }
    }
    print_waits(&waits);
    if timings {
        run_timings();
    }
    println!("\n{} passed, {} failed", report.passed, report.failed);
    if report.failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
