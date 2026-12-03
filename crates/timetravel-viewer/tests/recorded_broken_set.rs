//! A set that cannot be built (Bolt 8, U7; security design S3; functional spec M5,
//! scenario 16; NFR10.3, NFR10.8).
//!
//! For each of the four failure kinds of `RecordedSet::new`: recorded mode stays
//! on, the banner is B1, the alert of M5 is shown, every request is a miss and
//! every Update grid ends as the X1 miss, and nothing reaches the engine (no
//! answer is ever a result). Written first, against the skeleton, whose
//! `load_set` never fails: these fail on behaviour.
#![cfg(feature = "recorded")]

use std::path::Path;

use timetravel_contract::RecordedSetErrorKind;
use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_viewer::recorded::{Loaded, answer_for, load_set};
use timetravel_viewer_core::{BridgeAnswer, Message, ViewerState, recorded_texts};

fn grid_fixture(stem: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/grid")
        .join(format!("{stem}.json"));
    std::fs::read_to_string(path).expect("a committed fixture")
}

/// A text of each failure kind: (what it is, the texts, the kind, the names).
fn broken_sets() -> Vec<(&'static str, Vec<String>, RecordedSetErrorKind, Vec<String>)> {
    let good = grid_fixture("two-bar-divisions-2-6");
    let other = grid_fixture("one-bar-divisions-5-6");
    let copy_of_other = other.replacen(
        "\"name\": \"one-bar-divisions-5-6\"",
        "\"name\": \"copy-of-it\"",
        1,
    );
    assert_ne!(copy_of_other, other, "the copy has its own name");
    // An unreadable text is the second one supplied: its place, "#2", is its name.
    vec![
        (
            "a file that is not a grid fixture",
            vec![good.clone(), "this is not a fixture".to_owned()],
            RecordedSetErrorKind::UnreadableExample,
            vec!["#2".to_owned()],
        ),
        (
            "a request that cannot be looked up",
            vec![
                good.replacen(
                    "\"name\": \"two-bar-divisions-2-6\"",
                    "\"name\": \"no-key\"",
                    1,
                )
                .replacen("\"version\":\"0.1\"", "\"version\":\"9.9\"", 1),
            ],
            RecordedSetErrorKind::UnkeyableRequest,
            vec!["no-key".to_owned()],
        ),
        (
            "two examples that share a name",
            vec![good.clone(), good.clone()],
            RecordedSetErrorKind::DuplicateName,
            vec!["two-bar-divisions-2-6".to_owned()],
        ),
        (
            "two examples that share a request",
            vec![other, copy_of_other],
            RecordedSetErrorKind::DuplicateKey,
            vec!["one-bar-divisions-5-6".to_owned(), "copy-of-it".to_owned()],
        ),
    ]
}

fn load(texts: &[String]) -> Loaded {
    let borrowed: Vec<&str> = texts.iter().map(String::as_str).collect();
    load_set(&borrowed)
}

#[test]
fn broken_each_failure_kind_is_reported_with_its_names_and_leaves_an_empty_set() {
    for (what, texts, kind, names) in broken_sets() {
        let loaded = load(&texts);
        let failure = loaded
            .failure
            .unwrap_or_else(|| panic!("{what}: no failure reported"));
        assert_eq!(failure.kind, kind, "{what}");
        assert_eq!(failure.names, names, "{what}");
        assert!(loaded.set.is_empty(), "{what}: the page keeps an empty set");
    }
}

#[test]
fn broken_every_request_is_a_miss_and_never_a_result() {
    let request = parse_grid_fixture(&grid_fixture("two-bar-divisions-2-6"))
        .expect("a fixture")
        .request;
    for (what, texts, _, _) in broken_sets() {
        let loaded = load(&texts);
        assert!(loaded.failure.is_some(), "{what}: the set is broken");
        let answer = answer_for(&loaded.set, &request);
        assert_eq!(
            answer.answer,
            BridgeAnswer::NoRecording(request.clone()),
            "{what}: even a request a fixture holds is a miss"
        );
        assert_eq!(answer.source, None);
    }
}

#[test]
fn broken_the_page_stays_recorded_with_banner_b1_and_the_m5_alert_naming_reason_and_names() {
    for (what, texts, kind, names) in broken_sets() {
        let loaded = load(&texts);
        let failure = loaded
            .failure
            .unwrap_or_else(|| panic!("{what}: no failure"));
        let mut viewer = ViewerState::new();
        viewer.set_recorded(true);
        viewer.recorded_startup_failed(failure.kind, &failure.names);
        let alerts: Vec<String> = viewer.board().alerts().iter().map(Message::line).collect();
        assert_eq!(
            alerts,
            [recorded_texts::startup_failure(kind, &names)],
            "{what}"
        );
        assert!(alerts[0].starts_with("Recorded responses could not be loaded: "));
        assert!(alerts[0].ends_with("Recorded mode is still on; nothing was computed live."));
        assert!(viewer.session().is_recorded());
        assert_eq!(
            viewer.banner_lines(),
            Some(vec![
                "RECORDED RESPONSE MODE: no response shown yet (nothing is computed live; developer setting is on)"
                    .to_owned()
            ]),
            "{what}: B1"
        );
    }
}

#[test]
fn broken_every_update_grid_ends_as_the_x1_miss_with_no_grid_and_no_engine() {
    for (what, texts, _, _) in broken_sets() {
        let loaded = load(&texts);
        assert!(loaded.failure.is_some(), "{what}");
        let mut viewer = ViewerState::new();
        viewer.set_recorded(true);
        let out = viewer.update_grid().expect("the Update is sent");
        let answer = answer_for(&loaded.set, &out.text);
        viewer.answer_received_recorded(out.id, answer);
        viewer.answer_parsed(out.id);
        viewer.answer_applied(out.id);
        assert!(
            !viewer.session().is_latched(),
            "{what}: the bridge is never touched"
        );
        assert!(viewer.viewport().is_none(), "{what}: no grid");
        assert!(
            viewer
                .board()
                .alerts()
                .iter()
                .any(|alert| alert.text() == recorded_texts::update_miss()),
            "{what}: the X1 alert"
        );
        assert_eq!(
            viewer.take_recorded_misses(),
            [out.text],
            "{what}: logged once"
        );
    }
}

#[test]
fn broken_a_good_set_has_no_failure_and_is_not_empty() {
    let good = grid_fixture("two-bar-divisions-2-6");
    let loaded = load_set(&[good.as_str()]);
    assert_eq!(loaded.failure, None);
    assert_eq!(loaded.set.len(), 1);
}
