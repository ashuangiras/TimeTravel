//! An ignored helper (Bolt 8, U7; functional spec V4, scenario 8): writes the exact
//! request texts the planner builds for the walkthrough's views under
//! `target/recorded-test/requests/`, so that `scripts/check-recorded.sh` can run
//! them through the command line tool (`measure/make-fixture.mjs`) and make the
//! multi-fixture responses at test time. The files are test artefacts under
//! `target/`, never tracked and never committed.
//!
//! The numbers come from the planner, not from the spec's table: the helper
//! drives the real session over a 1,000-bar grid (rows 2 to 6), and writes
//! whatever request the gate hands out for each view.
//!
//! Run by hand: `cargo test -p timetravel-viewer-core --features recorded
//! --test recorded_requests_helper -- --ignored`.
#![cfg(feature = "recorded")]

mod common;
mod recorded_support;

use std::path::PathBuf;

use common::rig::FIVE;
use common::window;
use recorded_support::{answer_hit, recorded_rig};

fn output_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/recorded-test/requests")
}

fn write(name: &str, text: &str) {
    let dir = output_dir();
    std::fs::create_dir_all(&dir).expect("the request folder");
    std::fs::write(dir.join(format!("{name}.request.json")), text).expect("a request file");
}

/// The two pinned-tile requests of the default grid (FS L5): a tick selected in
/// bar 1 and in bar 2, each asking for one bar with the five rows. They are the
/// requests `fixtures/viewer/pin-bar-1-divisions-2-6.json` and
/// `pin-bar-2-divisions-2-6.json` are made from (`measure/make-fixture.mjs`).
#[test]
#[ignore = "writes request texts under target/recorded-test/ for the pin fixtures"]
fn requests_helper_writes_the_two_pin_requests_of_the_default_grid() {
    let mut rig = recorded_rig();
    rig.session
        .begin_update(&timetravel_viewer_core::SettingsDraft::default());
    let sent = rig.pump();
    answer_hit(&mut rig, sent[0].id, "two-bar-divisions-2-6");
    rig.session.take_events();
    for (bar, frame) in [(1, 4_800), (2, 96_000 + 12_000)] {
        let tick_division = if bar == 1 { 5 } else { 2 };
        rig.select(tick_division, frame);
        let pin = rig.pump();
        assert_eq!(pin.len(), 1);
        assert_eq!(rig.window_of(pin[0].id), window(bar, 1, &FIVE));
        write(
            &format!("pin-bar-{bar}-divisions-2-6"),
            &rig.text_of(pin[0].id),
        );
        answer_hit(&mut rig, pin[0].id, &format!("pin-bar-{bar}-divisions-2-6"));
    }
}

#[test]
#[ignore = "writes request texts under target/recorded-test/ for scripts/check-recorded.sh"]
fn requests_helper_writes_the_walkthrough_requests() {
    // The Update's own first window (bars 1 to 119): the grid's initial fixture.
    let mut rig = recorded_rig();
    let mut draft = timetravel_viewer_core::SettingsDraft::default();
    draft.bars_to_show = "1000".to_owned();
    rig.session.begin_update(&draft);
    let sent = rig.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(rig.window_of(sent[0].id), window(1, 119, &FIVE));
    write("range-1000-first-window", &rig.text_of(sent[0].id));
    answer_hit(&mut rig, sent[0].id, "range-1000-first-window");
    rig.session.take_events();

    // 8b: bars 3 and 4 need no new window; a tick in bar 3 asks for its pin.
    rig.show_bars(3, 2);
    assert!(rig.pump().is_empty(), "the first window holds bars 3 and 4");
    rig.select(2, 2 * 96_000 + 12_000);
    let pin_3 = rig.pump();
    assert_eq!(pin_3.len(), 1);
    assert_eq!(rig.window_of(pin_3[0].id), window(3, 1, &FIVE));
    write("range-1000-pin-bar-3", &rig.text_of(pin_3[0].id));
    answer_hit(&mut rig, pin_3[0].id, "range-1000-pin-bar-3");

    // 8c: bars 500 and 501 ask for bars 442 to 560.
    rig.show_bars(500, 2);
    let around = rig.pump();
    assert_eq!(around.len(), 1);
    assert_eq!(rig.window_of(around[0].id), window(442, 119, &FIVE));
    write("range-1000-around-bar-500", &rig.text_of(around[0].id));
    answer_hit(&mut rig, around[0].id, "range-1000-around-bar-500");

    // 8d: a tick in bar 500 asks for its pin.
    rig.select(2, 499 * 96_000 + 12_000);
    let pin_500 = rig.pump();
    assert_eq!(pin_500.len(), 1);
    assert_eq!(rig.window_of(pin_500[0].id), window(500, 1, &FIVE));
    write("range-1000-pin-bar-500", &rig.text_of(pin_500[0].id));
    answer_hit(&mut rig, pin_500[0].id, "range-1000-pin-bar-500");

    // 8f: bars 800 and 801 ask for bars 742 to 860: no fixture is made for it.
    rig.show_bars(800, 2);
    let unmatched = rig.pump();
    assert_eq!(unmatched.len(), 1);
    assert_eq!(rig.window_of(unmatched[0].id), window(742, 119, &FIVE));
    write(
        "unmatched-window-bars-742-to-860",
        &rig.text_of(unmatched[0].id),
    );
}
