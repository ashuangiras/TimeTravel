//! The request text inside each pin fixture equals what the planner builds
//! (Bolt 8, U7; functional spec L5, V3; independent review, minor 6).
//!
//! `fixtures/viewer/pin-bar-1-divisions-2-6.json` and `pin-bar-2-divisions-2-6.json`
//! are made from the request the session hands out for a tick selected in bar 1
//! and in bar 2 of the default grid. If the planner's request text ever changes
//! (a field, an order, a margin), a recorded lookup would miss and the Q9 case
//! would raise an alert; this test catches that without the ignored helper
//! (`recorded_requests_helper.rs`) and without a build.
#![cfg(feature = "recorded")]

mod common;
mod recorded_support;

use std::path::Path;

use common::rig::FIVE;
use common::window;
use recorded_support::{answer_hit, recorded_rig};
use timetravel_contract::fixtures::parse_grid_fixture;

fn fixture_request(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/viewer")
        .join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    parse_grid_fixture(&text)
        .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()))
        .request
}

/// The pinned-tile request the session asks for when `division`'s tick at `frame`
/// is selected in `bar` of the default grid (two bars, rows 2 to 6).
fn planner_pin_request(bar: u64, division: u64, frame: i128) -> String {
    let mut rig = recorded_rig();
    rig.session
        .begin_update(&timetravel_viewer_core::SettingsDraft::default());
    let sent = rig.pump();
    assert_eq!(sent.len(), 1, "the Update's own window");
    answer_hit(&mut rig, sent[0].id, "two-bar-divisions-2-6");
    rig.session.take_events();
    rig.select(division, frame);
    let pin = rig.pump();
    assert_eq!(pin.len(), 1, "the pinned tile of bar {bar} is asked for");
    assert_eq!(
        rig.window_of(pin[0].id),
        window(bar, 1, &FIVE),
        "one bar, the five fitted rows"
    );
    rig.text_of(pin[0].id)
}

#[test]
fn pin_bar_1_fixture_holds_the_request_the_planner_builds_for_a_tick_in_bar_1() {
    let planned = planner_pin_request(1, 5, 4_800);
    assert!(!planned.trim().is_empty(), "the planner built a request");
    assert_eq!(
        fixture_request("pin-bar-1-divisions-2-6").trim(),
        planned.trim()
    );
}

#[test]
fn pin_bar_2_fixture_holds_the_request_the_planner_builds_for_a_tick_in_bar_2() {
    let planned = planner_pin_request(2, 2, 96_000 + 12_000);
    assert!(!planned.trim().is_empty(), "the planner built a request");
    assert_eq!(
        fixture_request("pin-bar-2-divisions-2-6").trim(),
        planned.trim()
    );
}

#[test]
fn the_two_pin_requests_are_two_different_requests() {
    // A guard against a vacuous pass: the two planner texts are two requests.
    let first = planner_pin_request(1, 5, 4_800);
    let second = planner_pin_request(2, 2, 96_000 + 12_000);
    assert_ne!(first.trim(), second.trim());
    assert_ne!(
        fixture_request("pin-bar-1-divisions-2-6").trim(),
        fixture_request("pin-bar-2-divisions-2-6").trim()
    );
}
