//! The viewer fixtures against the engine (Bolt 8, U7; functional spec L5, V3;
//! NFR2.1).
//!
//! U4's cross-surface checks keep exact lists of `fixtures/grid/` and do not read
//! `fixtures/viewer/`, so U7 compares each file of the new folder with the
//! engine's own answer for its request. The engine is reached through the
//! bridge's text entry (`handle_request`, which calls the engine library's
//! `answer_encoded`), the same entry the core's other tests use.
//!
//! Ignored until Step 8 makes the two pin fixtures; the folder does not exist
//! before then.
#![cfg(feature = "recorded")]

use std::path::{Path, PathBuf};

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{Outcome, decode_outcome};

fn viewer_fixture_files() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/viewer");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    paths.sort();
    paths
}

#[test]
fn fixtures_viewer_holds_the_two_pin_fixtures_for_the_default_grid() {
    let names: Vec<String> = viewer_fixture_files()
        .iter()
        .map(|path| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a file name")
                .to_owned()
        })
        .collect();
    assert_eq!(
        names,
        ["pin-bar-1-divisions-2-6", "pin-bar-2-divisions-2-6"]
    );
}

#[test]
fn fixtures_viewer_every_file_equals_the_engines_answer_for_its_request() {
    let files = viewer_fixture_files();
    assert_eq!(files.len(), 2);
    for path in files {
        let text = std::fs::read_to_string(&path).expect("a readable fixture");
        let fixture = parse_grid_fixture(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        let answer = timetravel_bridge::handle_request(&fixture.request);
        let outcome = decode_outcome(&answer).expect("the engine's outcome");
        assert!(
            matches!(outcome, Outcome::GridResult(_)),
            "{}: the engine answers a result",
            path.display()
        );
        assert_eq!(
            outcome,
            fixture.expected,
            "{}: the file holds the engine's own answer",
            path.display()
        );
    }
}
