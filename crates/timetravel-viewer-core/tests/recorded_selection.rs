//! The selection's source and the inspector's source line (Bolt 8, U7; functional
//! spec S3, S4, I1, I2, B5; scenarios 3, 4, 8b to 8h, 10; AC6.3.2; NFR10.6).
//!
//! Through the whole viewer (`ViewerState`), with the real engine's answers
//! standing in for stored fixtures. Written first, against the skeleton: no
//! source is copied yet, so these fail on behaviour. The label is where the tick
//! was chosen: it survives eviction, a missed Update, a kept-selection Update
//! and the pinned tile, and a pinned tile's source is never a label.
#![cfg(feature = "recorded")]

mod common;
mod recorded_support;

use common::rig::{FIVE, Rig};
use common::window;
use recorded_support::{
    AROUND_500, FAR_BARS, FIRST, PIN_BAR_1, answer_hit, engine_hit, recorded_grid, text_miss,
    viewer_deliver,
};
use timetravel_viewer_core::{
    Bridge, BridgeAnswer, Layout, Outgoing, PositionKey, Ratio, ReadModel, RecordedAnswer,
    RequestKind, ViewerState,
};

const TWO_BAR: &str = "two-bar-divisions-2-6";

struct RealBridge;

impl Bridge for RealBridge {
    fn call(&mut self, request_text: &str) -> BridgeAnswer {
        BridgeAnswer::Document(timetravel_bridge::handle_request(request_text))
    }
}

/// The recorded viewer with an Update grid answered by a hit on `name`.
fn open(bars: &str, name: &str) -> ViewerState {
    let mut viewer = ViewerState::new();
    viewer.set_recorded(true);
    viewer.settings.bars_to_show = bars.to_owned();
    let out = viewer.update_grid().expect("the first window is sent");
    viewer_deliver(&mut viewer, out.id, engine_hit(&out.text, name));
    viewer
}

/// The default grid, recorded, zoomed three times to the first beat.
fn first_beat(name: &str) -> ViewerState {
    let mut viewer = open("2", name);
    for _ in 0..3 {
        viewer.zoom_in();
    }
    viewer
}

fn canvas_point(viewer: &ViewerState, row: usize, frame: i128) -> (f64, f64) {
    let layout = Layout::STANDARD;
    let viewport = viewer.viewport().expect("a viewport");
    let x = layout.label_width + viewport.x(&Ratio::from_int(frame), layout.track_width);
    (x, layout.row_top(row) + layout.row_height / 2.0)
}

fn click(viewer: &mut ViewerState, row: usize, frame: i128) -> Option<PositionKey> {
    let (x, y) = canvas_point(viewer, row, frame);
    viewer.click_at(x, y, &Layout::STANDARD)
}

/// Answers every request the session hands out: `name_for` gives the fixture
/// that answers it, or `None` for a miss. Returns what was asked.
fn answer_all(
    viewer: &mut ViewerState,
    name_for: impl Fn(&Outgoing) -> Option<String>,
) -> Vec<Outgoing> {
    let mut asked = Vec::new();
    while let Some(out) = viewer.next_outgoing() {
        let answer: RecordedAnswer = match name_for(&out) {
            Some(name) => engine_hit(&out.text, &name),
            None => text_miss(&out.text),
        };
        viewer_deliver(viewer, out.id, answer);
        asked.push(out);
    }
    asked
}

fn source_of_selection(viewer: &ViewerState) -> Option<String> {
    viewer
        .navigation()
        .selection()
        .and_then(|selection| selection.source.clone())
}

fn source_line(viewer: &ViewerState) -> Option<String> {
    viewer.readout().source_line
}

/// Shows whole bars `first` and `first + 1` (start bar 1, 96,000 frames a bar).
fn show_bars(viewer: &mut ViewerState, first: u64) {
    let origin = Ratio::from_int(i128::from(first - 1) * 96_000);
    assert!(viewer.set_view(origin, Ratio::from_int(192_000)));
    viewer.view_changed();
}

// ======================================================================================
// S3: copied when the tick is chosen; I1: the inspector's line
// ======================================================================================

#[test]
fn source_scenario_3_a_selection_copies_the_source_of_the_drawn_tile_it_was_read_from() {
    let mut viewer = first_beat(TWO_BAR);
    assert!(click(&mut viewer, 3, 4_800).is_some());
    assert_eq!(source_of_selection(&viewer).as_deref(), Some(TWO_BAR));
}

#[test]
fn source_scenario_3_the_inspector_reads_the_source_line_first_and_the_values_follow() {
    let mut viewer = first_beat(TWO_BAR);
    click(&mut viewer, 3, 4_800);
    let readout = viewer.readout();
    assert_eq!(
        readout.source_line.as_deref(),
        Some("Source: recorded response two-bar-divisions-2-6")
    );
    assert_eq!(
        readout.selected.expect("selected").frame,
        "4,800",
        "the values are the live ones"
    );
}

#[test]
fn source_with_nothing_selected_there_is_no_source_line() {
    let viewer = first_beat(TWO_BAR);
    assert_eq!(source_line(&viewer), None);
}

#[test]
fn source_ac6_3_2_recorded_and_live_inspector_values_are_equal_except_the_source_line() {
    let mut recorded = first_beat(TWO_BAR);
    let mut live = ViewerState::new();
    live.submit(&mut RealBridge).expect("the default request");
    for _ in 0..3 {
        live.zoom_in();
    }
    for (row, frame) in [(4, 4_000), (3, 4_800)] {
        click(&mut recorded, row, frame);
        click(&mut live, row, frame);
        let (r, l) = (recorded.readout(), live.readout());
        assert_eq!(r.selected, l.selected, "frame {frame}");
        assert_eq!(r.unverified, l.unverified);
        assert_eq!(r.focus_line, l.focus_line);
        assert_eq!(l.source_line, None, "live has no source line");
        assert!(r.source_line.is_some(), "recorded has one");
    }
}

#[test]
fn source_a_live_selection_has_no_label() {
    let mut live = ViewerState::new();
    live.submit(&mut RealBridge).expect("the default request");
    for _ in 0..3 {
        live.zoom_in();
    }
    click(&mut live, 3, 4_800);
    assert!(live.navigation().selection().is_some());
    assert_eq!(source_of_selection(&live), None);
    assert_eq!(live.readout().source_line, None);
}

// ======================================================================================
// The label is kept
// ======================================================================================

#[test]
fn source_a_pin_hit_never_changes_the_label_or_the_used_fixtures() {
    let mut viewer = first_beat(TWO_BAR);
    click(&mut viewer, 3, 4_800);
    let asked = answer_all(&mut viewer, |out| {
        (out.kind == RequestKind::Window).then(|| PIN_BAR_1.to_owned())
    });
    assert_eq!(asked.len(), 1, "the pinned tile of bar 1 is asked for");
    assert_eq!(source_of_selection(&viewer).as_deref(), Some(TWO_BAR));
    assert_eq!(
        source_line(&viewer).as_deref(),
        Some("Source: recorded response two-bar-divisions-2-6"),
        "the pinned tile's source is never the label"
    );
    assert_eq!(viewer.session().used(), [TWO_BAR]);
}

#[test]
fn source_scenario_4_a_missed_update_keeps_the_label_the_banner_and_the_selection() {
    let mut viewer = first_beat(TWO_BAR);
    click(&mut viewer, 3, 4_800);
    answer_all(&mut viewer, |_| Some(PIN_BAR_1.to_owned()));
    let banner = viewer.banner_lines();
    assert_eq!(
        banner.as_deref(),
        Some(
            &["RECORDED RESPONSE: two-bar-divisions-2-6 (not computed live; developer setting is on)"
                .to_owned()][..]
        )
    );
    viewer.settings.bars_to_show = "5".to_owned();
    let out = viewer.update_grid().expect("the update is sent");
    viewer_deliver(&mut viewer, out.id, text_miss(&out.text));
    assert!(viewer.navigation().selection().is_some(), "kept");
    assert_eq!(source_of_selection(&viewer).as_deref(), Some(TWO_BAR));
    assert_eq!(
        source_line(&viewer).as_deref(),
        Some("Source: recorded response two-bar-divisions-2-6")
    );
    assert_eq!(
        viewer.banner_lines(),
        banner,
        "B5: the previous grid's text"
    );
    assert_eq!(viewer.take_recorded_misses(), [out.text]);
}

#[test]
fn source_a_kept_selection_update_keeps_the_label_it_was_chosen_with() {
    // S3: settings unchanged (the rows may differ): the selection is kept and its
    // label is where the tick was chosen, not where later values came from.
    let mut viewer = first_beat(TWO_BAR);
    click(&mut viewer, 3, 4_800);
    answer_all(&mut viewer, |_| Some(PIN_BAR_1.to_owned()));
    let out = viewer.update_grid().expect("the same settings are sent");
    viewer_deliver(
        &mut viewer,
        out.id,
        engine_hit(&out.text, "another-fixture"),
    );
    assert!(
        viewer.navigation().selection().is_some(),
        "settings unchanged"
    );
    assert_eq!(source_of_selection(&viewer).as_deref(), Some(TWO_BAR));
    assert_eq!(
        source_line(&viewer).as_deref(),
        Some("Source: recorded response two-bar-divisions-2-6")
    );
    assert_eq!(viewer.session().used(), ["another-fixture"]);
}

#[test]
fn source_an_update_with_changed_settings_clears_the_selection_and_its_label() {
    let mut viewer = first_beat(TWO_BAR);
    click(&mut viewer, 3, 4_800);
    answer_all(&mut viewer, |_| Some(PIN_BAR_1.to_owned()));
    assert!(
        source_line(&viewer).is_some(),
        "the label shows before the update"
    );
    viewer.settings.bars_to_show = "1".to_owned();
    let out = viewer.update_grid().expect("the update is sent");
    viewer_deliver(
        &mut viewer,
        out.id,
        engine_hit(&out.text, "one-bar-divisions-2-6"),
    );
    assert!(viewer.navigation().selection().is_none());
    assert_eq!(source_line(&viewer), None);
}

// ======================================================================================
// Scenario 8: the walkthrough, through the viewer
// ======================================================================================

const PIN_3: &str = "range-1000-pin-bar-3";
const PIN_500: &str = "range-1000-pin-bar-500";

/// Names a pin fixture, a first-window fixture or the window fixture of a bar.
fn walkthrough_names(out: &Outgoing) -> Option<String> {
    let request = timetravel_contract::decode_request(out.text.as_bytes()).expect("a request");
    let first = request.start_bar.to_u64().expect("a bar");
    let count = request.bar_count.to_u64().expect("a count");
    Some(match (out.kind, first, count) {
        (RequestKind::Window, 3, 1) => PIN_3.to_owned(),
        (RequestKind::Window, 500, 1) => PIN_500.to_owned(),
        (RequestKind::Window, 442, 119) => AROUND_500.to_owned(),
        (_, first, count) => format!("window-{first}-{count}"),
    })
}

#[test]
fn source_scenario_8b_to_8d_each_tick_is_labelled_where_it_was_chosen() {
    let mut viewer = open("1000", FIRST);
    // 8a: the banner before anything else says the first fixture.
    let banner_8a = viewer.banner_lines();
    // 8b: bars 3 and 4, a tick in bar 3 (a hit on the first window, then its pin).
    show_bars(&mut viewer, 3);
    assert!(click(&mut viewer, 0, 2 * 96_000 + 12_000).is_some());
    let label_8b = source_of_selection(&viewer);
    answer_all(&mut viewer, walkthrough_names);
    let line_8b = source_line(&viewer);
    // 8c: bars 500 and 501: the window of bars 442 to 560, a hit.
    show_bars(&mut viewer, 500);
    let asked = answer_all(&mut viewer, walkthrough_names);
    assert!(
        asked
            .iter()
            .any(|out| out.kind == RequestKind::Window && out.text.contains("\"barCount\":119")),
        "the window around bar 500 is asked for"
    );
    let banner_8c = viewer.banner_lines();
    let label_8c = source_of_selection(&viewer);
    // 8d: a tick in bar 500: its label is the window it was chosen from, and the
    // pin fixture is never listed.
    assert!(click(&mut viewer, 0, 499 * 96_000 + 12_000).is_some());
    answer_all(&mut viewer, walkthrough_names);
    let line_8d = source_line(&viewer);
    let banner_8d = viewer.banner_lines();

    assert_eq!(
        banner_8a,
        Some(vec![
            "RECORDED RESPONSE: range-1000-first-window (not computed live; developer setting is on)"
                .to_owned()
        ])
    );
    assert_eq!(label_8b.as_deref(), Some(FIRST));
    assert_eq!(
        line_8b.as_deref(),
        Some("Source: recorded response range-1000-first-window")
    );
    assert_eq!(
        banner_8c,
        Some(vec![
            "RECORDED RESPONSE: range-1000-first-window (not computed live; developer setting is on)"
                .to_owned(),
            "Also from: range-1000-around-bar-500".to_owned()
        ])
    );
    assert_eq!(
        label_8c.as_deref(),
        Some(FIRST),
        "the bar 3 tick still reads the first window"
    );
    assert_eq!(
        line_8d.as_deref(),
        Some("Source: recorded response range-1000-around-bar-500")
    );
    assert_eq!(
        banner_8d, banner_8c,
        "a pin fixture is never an Also from name"
    );
}

#[test]
fn source_scenario_8e_the_label_survives_the_eviction_of_its_tile() {
    let mut viewer = open("1000", FIRST);
    show_bars(&mut viewer, 500);
    answer_all(&mut viewer, walkthrough_names);
    assert!(click(&mut viewer, 0, 499 * 96_000 + 12_000).is_some());
    answer_all(&mut viewer, walkthrough_names);
    let before_eviction = source_line(&viewer);
    // More windows, until the tile of bars 442 to 560 is evicted.
    let holds_around_500 = |viewer: &ViewerState| {
        viewer
            .session()
            .tiles()
            .keys()
            .iter()
            .any(|key| key.first_bar == 442)
    };
    let mut far = FAR_BARS.iter();
    while holds_around_500(&viewer) {
        let first = *far
            .next()
            .expect("the tile around bar 500 was never evicted");
        show_bars(&mut viewer, first);
        answer_all(&mut viewer, walkthrough_names);
    }
    assert!(viewer.navigation().selection().is_some(), "still selected");

    assert_eq!(
        before_eviction.as_deref(),
        Some("Source: recorded response range-1000-around-bar-500")
    );
    assert_eq!(
        source_line(&viewer).as_deref(),
        Some("Source: recorded response range-1000-around-bar-500"),
        "the pinned tile may supply the values now, but never the label"
    );
    let banner = viewer.banner_lines().expect("recorded");
    assert_eq!(
        banner[0],
        "RECORDED RESPONSE: range-1000-first-window (not computed live; developer setting is on)"
    );
    assert!(banner[1].starts_with("Also from: range-1000-around-bar-500, "));
    assert!(banner[1].contains(", and "), "capped at three names");
}

// ======================================================================================
// S3: a pinned tile's source is never a label
// ======================================================================================

fn evict_the_first_window(rig: &mut Rig) {
    let mut far = FAR_BARS.iter();
    while rig
        .session
        .tiles()
        .keys()
        .iter()
        .any(|key| key.first_bar == 1)
    {
        let first = *far.next().expect("the first window was never evicted");
        rig.show_bars(first, 2);
        let sent = rig.pump();
        assert_eq!(sent.len(), 1);
        answer_hit(rig, sent[0].id, &format!("w{first}"));
    }
}

#[test]
fn source_a_tick_only_the_pinned_tile_holds_has_no_source_never_the_pinned_tiles() {
    let mut rig = recorded_grid("1000", FIRST);
    let tick = rig.select(2, 2 * 96_000);
    let position = tick.coordinate.clone();
    assert_eq!(
        rig.session.tick_source(&position).as_deref(),
        Some(FIRST),
        "read from the drawn tile (S4)"
    );
    let pin = rig.pump();
    assert_eq!(rig.window_of(pin[0].id), window(3, 1, &FIVE));
    answer_hit(&mut rig, pin[0].id, PIN_3);
    assert_eq!(
        rig.session.tick_source(&position).as_deref(),
        Some(FIRST),
        "the pinned tile does not take over the label"
    );
    evict_the_first_window(&mut rig);
    assert!(
        rig.session.tick(&position).is_some(),
        "the pinned tile holds it"
    );
    assert_eq!(
        rig.session.tick_source(&position),
        None,
        "only the pinned tile holds it: its source is never a label"
    );
}
