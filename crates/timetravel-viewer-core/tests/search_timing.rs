//! Native timing of the read-model searches Bolt 6 adds (NFR3.4): `stop_after`,
//! `stop_before`, the `Beyond { wanted_bar }` walk, `spans_between`, and, over
//! a live session, the neighbour search with its plan decision, `status_text`,
//! `load_outstanding` and `failure_covering`.
//!
//! A baseline with no target and no assertion on time. Every test here is
//! `#[ignore]`d, so `cargo test` and the coverage run are unchanged. Run it in
//! release mode (a debug build prints a warning and its figures are not a
//! baseline):
//!
//! ```text
//! cargo test -p timetravel-viewer-core --release --test search_timing -- --ignored --nocapture
//! ```
//!
//! The cache is the heaviest one U5's workload 3 builds: 12 rows (the two
//! lightest, 1/2 and 1/3, and ten fine rows 1/28 to 1/37), eight tiles of the
//! widest windows the row set allows, and one pinned tile. Each operation is
//! timed 1,000 times after 100 warm-ups, one call per timing. The figures print
//! as min, p50, p95 and max in nanoseconds with the commit the binary was built
//! from, read at run time from git. They are a native baseline, never subtracted
//! from a browser figure. The searches' answers are asserted (so the timed call
//! does what its name says); the times are not.

mod common;

use std::hint::black_box;
use std::process::Command;
use std::time::Instant;

use common::rig::Rig;
use common::{Setup, frames, window};
use timetravel_viewer_core::{
    AddOutcome, Ratio, ReadModel, RemoveOutcome, StopRef, StopSearch, TileStore,
};

const WARM_UP: usize = 100;
const RUNS: usize = 1_000;
/// The twelve rows: two light ones and ten of the finest that a two-bar view
/// at a 1,200 px track still shows as ticks.
const ROWS: [u64; 12] = [2, 3, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37];
const BAR: i128 = 96_000;

/// The commit the binary was built from, and whether the checkout had changes
/// when it ran (read from git at run time; no build script, no dependency).
fn commit() -> String {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    };
    let hash = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".to_owned());
    let dirty =
        git(&["status", "--porcelain", "--", ":/crates"]).is_some_and(|text| !text.is_empty());
    if dirty {
        format!("{hash} (the crates folder had uncommitted changes when this ran)")
    } else {
        hash
    }
}

/// Times `call` and prints one row: min, p50, p95, max, in nanoseconds.
fn time<T>(name: &str, mut call: impl FnMut() -> T) {
    for _ in 0..WARM_UP {
        black_box(call());
    }
    let mut samples: Vec<u128> = (0..RUNS)
        .map(|_| {
            let started = Instant::now();
            black_box(call());
            started.elapsed().as_nanos()
        })
        .collect();
    samples.sort_unstable();
    let rank = |percent: usize| samples[(percent * samples.len()).div_ceil(100) - 1];
    println!(
        "  {name:<62} min {:>9}  p50 {:>9}  p95 {:>9}  max {:>9}",
        samples[0],
        rank(50),
        rank(95),
        samples[samples.len() - 1]
    );
}

fn header(title: &str) {
    println!("\n{title}");
    println!(
        "  (nanoseconds per call; {RUNS} timed runs after {WARM_UP} warm-ups; release build: {})",
        !cfg!(debug_assertions)
    );
}

fn position(search: &StopSearch<'_>) -> Option<Ratio> {
    match search {
        StopSearch::Stop(StopRef::Tick(tick)) => Some(tick.time().clone()),
        StopSearch::Stop(StopRef::Span(span)) => Some(span.start.clone()),
        _ => None,
    }
}

/// The tile store over eight adjacent windows of seven bars (bars 101 to 156)
/// and a pinned one-bar tile, every window holding all twelve rows.
fn full_store() -> TileStore {
    let setup = Setup::standard();
    let mut store = TileStore::new();
    for index in 0..8 {
        let first = 101 + 7 * index;
        store.insert(setup.tile(&window(first, 7, &ROWS)), (u64::MAX, u64::MAX));
    }
    store.set_pinned(setup.tile(&window(300, 1, &ROWS)));
    assert_eq!(store.len(), 8, "eight regular tiles");
    store
}

#[test]
#[ignore = "native timing baseline: run with `cargo test -p timetravel-viewer-core --release --test search_timing -- --ignored --nocapture`"]
fn timing_of_the_new_searches_over_a_full_cache() {
    // One test, so the two parts never run side by side (parallel tests would
    // time each other).
    println!("\nsearch_timing, commit {}", commit());
    if cfg!(debug_assertions) {
        println!("WARNING: a debug build; these figures are not a baseline (use --release)");
    }
    store_searches();
    session_searches();
}

fn store_searches() {
    let store = full_store();
    let range = (1, 1_000);
    let row = 37;

    header("Store searches over 8 tiles of 7 bars and one pinned tile, 12 rows (1/37 row)");
    // Mid-tile: the next tick is in the same tile, bar 120 of 101 to 107, 108 to 114, 115 to 121.
    let mid = frames(119 * BAR + 1);
    let found = store.stop_after(row, &mid, false, range);
    assert!(
        position(&found).is_some(),
        "a stop after a mid-tile origin: {found:?}"
    );
    time("stop_after, strict, a stop in the same tile", || {
        store.stop_after(row, &mid, false, range)
    });
    let found = store.stop_before(row, &mid, false, range);
    assert!(position(&found).is_some(), "a stop before: {found:?}");
    time("stop_before, strict, a stop in the same tile", || {
        store.stop_before(row, &mid, false, range)
    });
    let found = store.stop_after(row, &mid, true, range);
    assert!(position(&found).is_some());
    time("stop_after, inclusive (a status stop's anchor)", || {
        store.stop_after(row, &mid, true, range)
    });

    // Across a tile boundary: from the last tick of bar 107 (the tile of bars 101 to 107)
    // to the first tick of bar 108 (the next tile).
    let before_boundary = store.stop_before(row, &frames(107 * BAR), false, range);
    let last_tick = position(&before_boundary).expect("a tick before bar 108");
    let across = store.stop_after(row, &last_tick, false, range);
    let landed = position(&across).expect("a stop across the boundary");
    assert!(
        landed >= frames(107 * BAR),
        "it lies in bar 108: {landed:?}"
    );
    time(
        "stop_after, strict, across a tile boundary (both tiles held)",
        || store.stop_after(row, &last_tick, false, range),
    );

    // The Beyond walk: the last tick of the last tile (bar 156), nothing loaded after it.
    let end_tick = position(&store.stop_before(row, &frames(156 * BAR - 1), false, range))
        .expect("the last tick of bar 156");
    assert_eq!(
        store.stop_after(row, &end_tick, false, range),
        StopSearch::Beyond { wanted_bar: 157 },
        "the walk from the origin's own bar names bar 157"
    );
    time(
        "stop_after, the Beyond { wanted_bar } walk (bar 157 not held)",
        || store.stop_after(row, &end_tick, false, range),
    );
    let start_tick = position(&store.stop_after(row, &frames(100 * BAR), true, range))
        .expect("the first tick of bar 101");
    assert_eq!(
        store.stop_before(row, &start_tick, false, range),
        StopSearch::Beyond { wanted_bar: 100 }
    );
    time(
        "stop_before, the Beyond { wanted_bar } walk (bar 100 not held)",
        || store.stop_before(row, &start_tick, false, range),
    );

    // spans_between: this cache has no unavailable span (every step is over a frame) ...
    let from = frames(119 * BAR);
    let to = frames(121 * BAR);
    assert!(store.unavailable_spans(row, &from, &to).is_empty());
    time(
        "spans_between, two bars of the full cache (no span in it)",
        || store.unavailable_spans(row, &from, &to),
    );
    // ... so the second figure is a cache that has two: 7/8 grouped 2+2+3 at 1,500 Hz, 1/1000.
    let spans = Setup::seven_eight().store(&[window(1, 1, &[1_000])]);
    let found = spans.unavailable_spans(1_000, &frames(0), &frames(2_625));
    assert_eq!(found.len(), 2, "groups 1 and 2 are unavailable");
    time(
        "spans_between, one bar of 7/8 at 1,500 Hz, 1/1000 (two spans)",
        || spans.unavailable_spans(1_000, &frames(0), &frames(2_625)),
    );
    let seven = spans;
    let tick_after_spans = frames(0);
    let found = seven.stop_after(1_000, &tick_after_spans, false, (1, 1));
    assert!(
        position(&found).is_some(),
        "the span after the origin is the stop"
    );
    time(
        "stop_after, merging a span with the ticks (7/8 at 1,500 Hz)",
        || seven.stop_after(1_000, &tick_after_spans, false, (1, 1)),
    );
}

/// A session with the heaviest 12-row cache the planner builds: the 1,000-bar
/// grid, rows 2, 3 and 28 to 37, eight windows loaded by moving the view, and
/// a selected tick whose pinned tile is loaded.
fn full_session() -> (Rig, u64) {
    let mut rig = Rig::with_grid("1000");
    for division in [4, 5, 6] {
        assert!(matches!(
            rig.session.remove_row(division),
            RemoveOutcome::Removed { .. }
        ));
    }
    for division in &ROWS[2..] {
        let added = rig.session.add_row(&division.to_string());
        assert!(matches!(added, AddOutcome::Added { .. }), "{added:?}");
        settle(&mut rig);
    }
    let mut first_bar = 0;
    for index in 0..8_u64 {
        first_bar = 101 + 7 * index;
        rig.show_bars(first_bar, 2);
        settle(&mut rig);
    }
    // A selected tick in the last view: its pinned tile is loaded too.
    rig.select(37, (i128::from(first_bar) - 1) * BAR);
    settle(&mut rig);
    rig.show_bars(first_bar, 2);
    settle(&mut rig);
    (rig, first_bar)
}

/// Delivers the real engine's answer to every request the gate hands out.
fn settle(rig: &mut Rig) {
    loop {
        let sent = rig.pump();
        if sent.is_empty() {
            return;
        }
        for outgoing in sent {
            rig.answer(outgoing.id);
        }
    }
}

fn session_searches() {
    let (rig, view_bar) = full_session();
    let session = &rig.session;
    let tiles = session.tiles().len();
    println!(
        "The session's cache: {tiles} regular tiles (the budget is eight) and a pinned tile, rows {ROWS:?}, view on bars {view_bar} and {}",
        view_bar + 1
    );
    let row = 37;
    let inside = frames((i128::from(view_bar) - 1) * BAR + 1);

    header("Session searches over the live plan (12 rows, a full cache)");
    let found = session.stop_after(row, &inside, false);
    assert!(
        position(&found).is_some(),
        "a stop inside the view: {found:?}"
    );
    time(
        "stop_after, with the plan's Blocked decision, a stop in view",
        || session.stop_after(row, &inside, false),
    );
    let found = session.stop_before(row, &inside, false);
    assert!(position(&found).is_some(), "{found:?}");
    time(
        "stop_before, with the plan's Blocked decision, a stop in view",
        || session.stop_before(row, &inside, false),
    );
    // The right end of the cache: the walk names the first unheld bar.
    let last_loaded = session
        .tiles()
        .keys()
        .iter()
        .map(|window| window.first_bar + window.bar_count - 1)
        .max()
        .expect("a loaded window");
    let edge =
        position(&session.stop_before(row, &frames(i128::from(last_loaded) * BAR - 1), true))
            .expect("the last tick of the last loaded bar");
    let beyond = session.stop_after(row, &edge, false);
    assert_eq!(
        beyond,
        StopSearch::Beyond {
            wanted_bar: last_loaded + 1
        },
        "the walk names the first bar after the cache"
    );
    time(
        "stop_after at the right end of the cache (the Beyond walk)",
        || session.stop_after(row, &edge, false),
    );
    time("status_text, the row-level words", || {
        session.status_text(row, None)
    });
    time("status_text, the words of one bar's segment", || {
        session.status_text(row, Some(view_bar))
    });
    time("load_outstanding, a held bar (false at once)", || {
        session.load_outstanding(row, view_bar)
    });
    time(
        "load_outstanding, an unheld bar (the stages and the live plan)",
        || session.load_outstanding(row, 600),
    );
    time("failure_covering, an empty failure map", || {
        session.failure_covering(row, view_bar)
    });
}
