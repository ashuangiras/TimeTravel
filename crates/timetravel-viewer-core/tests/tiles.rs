//! Tiles and the tile store: parsing, the eight plus one tiles, logical-counter
//! eviction, visible queries (FD "Tile", W4, W7; PD6, PD7; NFR10.7; scenarios 12
//! and 21). Written before the behaviour: against the stub these fail.

mod common;

use common::{Setup, frac, frames, window};
use timetravel_viewer_core::{MAX_TILES, Neighbour, Ratio, TileStore, WindowRequest};

const FIVE: [u64; 5] = [2, 3, 4, 5, 6];

fn one_bar(bar: u64) -> WindowRequest {
    window(bar, 1, &[2])
}

fn store_of(bars: &[u64], visible: (u64, u64)) -> TileStore {
    let setup = Setup::standard();
    let mut store = TileStore::new();
    for &bar in bars {
        assert_eq!(store.insert(setup.tile(&one_bar(bar)), visible), None);
    }
    store
}

#[test]
fn a_tile_keeps_the_engines_exact_ordered_ticks_for_each_row() {
    let tile = Setup::standard().tile(&window(1, 2, &FIVE));
    assert_eq!(tile.key(), &window(1, 2, &FIVE));
    assert_eq!(
        tile.ticks().len(),
        96,
        "the two-bar fixture holds 96 positions"
    );
    let times: Vec<&Ratio> = tile.ticks().iter().map(|tick| tick.time()).collect();
    assert!(times.windows(2).all(|pair| pair[0] < pair[1]), "ascending");
    assert_eq!(
        tile.row_ticks(5).len(),
        40,
        "five ticks a beat, eight beats"
    );
    assert_eq!(tile.row_ticks(6).len(), 48);
    assert!(tile.row_ticks(7).is_empty(), "a row the tile does not hold");
    let at_12000 = tile
        .ticks()
        .iter()
        .find(|tick| *tick.time() == frames(12_000))
        .expect("the shared tick");
    assert_eq!(at_12000.divisions(), [2, 4, 6]);
    let row_6: Vec<_> = tile
        .row_ticks(6)
        .iter()
        .map(|&index| tile.ticks()[index].time().clone())
        .collect();
    assert_eq!(&row_6[..3], &[frames(0), frames(4_000), frames(8_000)]);
}

#[test]
fn a_tile_keeps_times_between_frames_exactly() {
    // 7/8 grouped 2+2+3 at 1,500 Hz: group 3's ticks are 1.125 frames apart.
    let tile = Setup::seven_eight().tile(&window(1, 1, &[1_000]));
    assert_eq!(tile.ticks().len(), 1_000);
    assert_eq!(*tile.ticks()[0].time(), frames(1_500));
    assert_eq!(*tile.ticks()[1].time(), frac(12_009, 8), "1,501 + 1/8");
    assert_eq!(*tile.ticks()[999].time(), frac(20_991, 8), "2,623.875");
}

#[test]
fn a_tile_covers_its_bars_and_holds_its_rows() {
    let tile = Setup::standard().tile(&window(5, 2, &[3, 5]));
    assert!(tile.covers(5) && tile.covers(6));
    assert!(!tile.covers(4) && !tile.covers(7));
    assert!(tile.holds(5, 3) && tile.holds(6, 5));
    assert!(!tile.holds(5, 2), "a row the tile does not hold");
    assert!(!tile.holds(7, 3), "a bar the tile does not cover");
}

#[test]
fn a_tile_reads_the_bar_length_the_shortest_beat_span_and_the_unavailable_groups() {
    let standard = Setup::standard().tile(&window(1, 2, &FIVE));
    assert_eq!(standard.bar_length(), Some(frames(96_000)));
    assert_eq!(standard.shortest_beat_span(), Some(frames(24_000)));
    assert!(standard.unavailable().is_empty());
    let irregular = Setup::seven_eight().tile(&window(1, 1, &[1_000]));
    assert_eq!(irregular.bar_length(), Some(frames(2_625)));
    assert_eq!(irregular.shortest_beat_span(), Some(frames(750)));
    let groups: Vec<_> = irregular
        .unavailable()
        .iter()
        .map(|span| (span.division, span.group, span.frames_per_step.clone()))
        .collect();
    assert_eq!(groups, [(1_000, 1, frac(3, 4)), (1_000, 2, frac(3, 4))]);
}

#[test]
fn the_store_holds_eight_tiles_and_drops_the_one_unused_for_longest_when_a_ninth_arrives() {
    let setup = Setup::standard();
    let mut store = store_of(&[1, 2, 3, 4, 5, 6, 7, 8], (50, 50));
    assert_eq!(store.len(), MAX_TILES);
    assert_eq!(store.keys().len(), 8);
    // Tile 1 is used again, so tile 2 is now the least recently used.
    store.touch_visible(1, 1);
    let evicted = store
        .insert(setup.tile(&one_bar(9)), (50, 50))
        .expect("a ninth tile");
    assert_eq!(evicted.key, one_bar(2));
    assert!(!evicted.was_in_view);
    assert_eq!(store.len(), MAX_TILES);
    assert!(store.keys().contains(&one_bar(1)));
    assert!(!store.keys().contains(&one_bar(2)));
    assert!(store.keys().contains(&one_bar(9)));
}

#[test]
fn a_tile_not_under_the_visible_bars_goes_first_even_if_it_was_used_more_recently() {
    let setup = Setup::standard();
    // Tile 1 is the oldest and is under the view: tile 2 is dropped instead.
    let mut store = store_of(&[1, 2, 3, 4, 5, 6, 7, 8], (1, 1));
    let evicted = store
        .insert(setup.tile(&one_bar(9)), (1, 1))
        .expect("a ninth tile");
    assert_eq!(evicted.key, one_bar(2));
    assert!(!evicted.was_in_view);
}

#[test]
fn scenario_21_when_every_tile_is_in_view_the_least_recently_used_goes_and_is_reported() {
    let setup = Setup::standard();
    let mut store = store_of(&[1, 2, 3, 4, 5, 6, 7, 8], (1, 9));
    let evicted = store
        .insert(setup.tile(&one_bar(9)), (1, 9))
        .expect("a ninth tile");
    assert_eq!(evicted.key, one_bar(1), "the oldest of the visible tiles");
    assert!(evicted.was_in_view, "its key goes into `suppressed`");
    assert_eq!(store.len(), MAX_TILES);
}

#[test]
fn scenario_12_the_pinned_tile_is_held_in_addition_and_is_never_evicted() {
    let setup = Setup::standard();
    let mut store = store_of(&[1, 2, 3, 4, 5, 6, 7, 8], (1, 9));
    store.set_pinned(setup.tile(&window(3, 1, &FIVE)));
    assert_eq!(
        store.len(),
        MAX_TILES,
        "the pinned tile does not count within the eight"
    );
    assert!(store.pinned().is_some());
    // Eight more arrivals, all in view: the pinned tile survives every one.
    for bar in 9..17 {
        store.insert(setup.tile(&one_bar(bar)), (1, 16));
        assert_eq!(store.len(), MAX_TILES);
        assert!(store.pinned().is_some(), "after bar {bar}");
    }
    assert_eq!(
        store.pinned().map(|tile| tile.key().clone()),
        Some(window(3, 1, &FIVE))
    );
    store.clear_pinned();
    assert!(store.pinned().is_none());
}

#[test]
fn holds_and_ruler_queries_include_the_pinned_tile() {
    let setup = Setup::standard();
    let mut store = TileStore::new();
    store.insert(setup.tile(&window(1, 2, &FIVE)), (1, 2));
    store.set_pinned(setup.tile(&window(7, 1, &[3])));
    assert!(store.holds(2, 6));
    assert!(!store.holds(3, 2), "no tile covers bar 3");
    assert!(store.holds(7, 3), "the pinned tile");
    assert!(!store.holds(7, 2));
    assert!(store.holds_ruler(1) && store.holds_ruler(2) && store.holds_ruler(7));
    assert!(!store.holds_ruler(3));
}

#[test]
fn visible_ticks_are_found_by_time_in_a_half_open_interval_once_each_across_overlapping_tiles() {
    let setup = Setup::standard();
    let mut store = TileStore::new();
    store.insert(setup.tile(&window(1, 2, &[2])), (1, 2));
    store.insert(setup.tile(&window(1, 1, &FIVE)), (1, 2));
    let times = |from: i128, to: i128| -> Vec<Ratio> {
        store
            .visible_ticks(2, &frames(from), &frames(to))
            .iter()
            .map(|tick| tick.time().clone())
            .collect()
    };
    // Row 1/2 over bar 1: eight ticks, 12,000 frames apart, each once.
    assert_eq!(times(0, 96_000).len(), 8);
    assert_eq!(
        times(0, 36_000),
        [frames(0), frames(12_000), frames(24_000)],
        "the far edge is not visible"
    );
    assert_eq!(times(12_000, 24_001), [frames(12_000), frames(24_000)]);
    assert!(times(1, 11_999).is_empty());
}

#[test]
fn neighbours_outside_the_loaded_tiles_are_beyond() {
    let setup = Setup::standard();
    let mut store = TileStore::new();
    store.insert(setup.tile(&window(1, 1, &[2])), (1, 1));
    let tick_time = |neighbour: Neighbour<'_>| match neighbour {
        Neighbour::Tick(tick) => Some(tick.time().clone()),
        Neighbour::Beyond => None,
    };
    assert_eq!(
        tick_time(store.tick_after(2, &frames(0))),
        Some(frames(12_000))
    );
    assert_eq!(
        tick_time(store.tick_before(2, &frames(12_000))),
        Some(frames(0))
    );
    assert_eq!(
        tick_time(store.tick_before(2, &frames(0))),
        None,
        "nothing earlier is loaded"
    );
    assert_eq!(
        tick_time(store.tick_after(2, &frames(84_000))),
        None,
        "the next tick, at 96,000, lies in bar 2, which is not loaded"
    );
}

#[test]
fn the_store_derives_the_bar_length_the_range_start_and_the_unavailable_spans() {
    let setup = Setup::standard();
    let store = store_of(&[7], (7, 7));
    assert_eq!(store.bar_length(), Some(frames(96_000)));
    assert_eq!(store.shortest_beat_span(), Some(frames(24_000)));
    // Bar 7 starts at 576,000, so a range starting at bar 5 starts at 384,000.
    assert_eq!(store.range_start(5), Some(frames(384_000)));
    assert_eq!(setup.groups(), 4);
    let irregular = Setup::seven_eight();
    let mut store = TileStore::new();
    store.insert(irregular.tile(&window(1, 1, &[1_000])), (1, 1));
    let spans = store.unavailable_spans(1_000, &frames(600), &frames(825));
    let described: Vec<_> = spans
        .iter()
        .map(|span| (span.group, span.bar, span.start.clone(), span.end.clone()))
        .collect();
    assert_eq!(
        described,
        [
            (1, 1, frames(0), frames(750)),
            (2, 1, frames(750), frames(1_500))
        ],
        "group 1 from 600 to 750 and group 2 from 750 to 825 intersect the view"
    );
    assert!(
        store
            .unavailable_spans(1_000, &frames(1_500), &frames(2_625))
            .is_empty()
    );
}

#[test]
fn a_tick_is_found_by_the_engines_own_coordinate() {
    let store = Setup::standard().store(&[window(1, 2, &FIVE)]);
    let ticks = store.visible_ticks(5, &frames(0), &frames(192_000));
    assert_eq!(ticks.len(), 40);
    let tick = ticks[1];
    assert_eq!(*tick.time(), frames(4_800));
    assert_eq!(
        store.find(tick.key()).map(|found| found.time().clone()),
        Some(frames(4_800))
    );
}

// ---- Bolt 6, Step 2: stops (FD F1, N1) --------------------------------------------------

#[test]
fn u6_a_stop_names_its_position_and_bar_whether_it_is_a_tick_or_a_span() {
    use timetravel_viewer_core::StopRef;
    let store = Setup::seven_eight().store(&[window(1, 1, &[1_000])]);
    let spans = store.unavailable_spans(1_000, &frames(0), &frames(2_625));
    let span = StopRef::Span(spans[1].clone());
    assert_eq!((span.position().clone(), span.bar()), (frames(750), 1));
    let ticks = store.visible_ticks(1_000, &frames(1_500), &frames(1_501));
    let tick = StopRef::Tick(ticks[0]);
    assert_eq!((tick.position().clone(), tick.bar()), (frames(1_500), 1));
}

#[test]
fn u6_the_strict_neighbour_functions_of_u5_are_unchanged_and_the_stop_search_is_separate() {
    // `tick_after` and `tick_before` stay strict and tick-only (U1's keys used
    // them); the four-answer search is `stop_after` and `stop_before`.
    let store = Setup::standard().store(&[window(1, 2, &FIVE)]);
    let after = store.tick_after(2, &frames(12_000));
    assert!(matches!(after, Neighbour::Tick(tick) if *tick.time() == frames(24_000)));
    assert!(matches!(
        store.stop_after(2, &frames(12_000), false, (1, 2)),
        timetravel_viewer_core::StopSearch::Stop(_)
    ));
}
