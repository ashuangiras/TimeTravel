//! Shared helpers for the viewer-core tests: real results from the fixtures,
//! never hand-written shapes, so a change to the contract breaks the tests.
#![allow(dead_code)]

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{GridRequest, GridResult, Outcome, decode_request};
use timetravel_viewer_core::DisplayedGrid;

/// The request and result of a grid fixture under `fixtures/grid/`, and the
/// request text as the fixture stores it.
pub fn load(name: &str) -> (GridRequest, GridResult, String) {
    let path = format!(
        "{}/../../fixtures/grid/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("a fixture file");
    let fixture = parse_grid_fixture(&text).expect("a grid fixture");
    let request = decode_request(fixture.request.as_bytes()).expect("the fixture request decodes");
    let Outcome::GridResult(result) = fixture.expected else {
        panic!("{name} expects a result");
    };
    (request, result, fixture.request)
}

/// The two-bar viewer grid (divisions 2 to 6) as a displayed grid.
pub fn two_bar_grid() -> DisplayedGrid {
    let (request, result, _) = load("two-bar-divisions-2-6");
    DisplayedGrid::new(result, request).expect("a readable result")
}

/// The one-bar grid (divisions 5 and 6) as a displayed grid.
pub fn one_bar_grid() -> DisplayedGrid {
    let (request, result, _) = load("one-bar-divisions-5-6");
    DisplayedGrid::new(result, request).expect("a readable result")
}
