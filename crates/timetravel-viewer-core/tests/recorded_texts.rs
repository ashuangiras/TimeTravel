//! The recorded texts, character by character (Bolt 8, U7; functional spec X1 to
//! X5, M5, B1 to B3, I1, D3; NFR10.1, NFR10.6, NFR10.7).
//!
//! The texts are fixed (X5): a test compares each character, and the code may
//! not reword them without the owner. Written first, against the skeleton whose
//! builders return placeholders, so every test fails on behaviour.
#![cfg(feature = "recorded")]

mod common;
mod recorded_support;

use recorded_support::{
    CHECK_MISS, ROW_MISS, UPDATE_MISS, UPDATE_MISS_ANNOUNCED, WINDOW_LOAD_FAILED,
    WINDOW_MISS_442_560, recorded_rig,
};
use timetravel_contract::RecordedSetErrorKind;
use timetravel_viewer_core::{
    Message, MessageKind, SelectionNotice, UncheckedReason, UncheckedRow, ViewerState,
    recorded_texts,
};

const B1: &str = "RECORDED RESPONSE MODE: no response shown yet (nothing is computed live; developer setting is on)";

fn b2(name: &str) -> String {
    format!("RECORDED RESPONSE: {name} (not computed live; developer setting is on)")
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

// ---- X1 to X4: the miss texts -------------------------------------------------------

#[test]
fn texts_x1_the_update_miss_is_the_pinned_text_with_the_mockups_hint() {
    assert_eq!(recorded_texts::update_miss(), UPDATE_MISS);
    assert_eq!(
        recorded_texts::update_miss_announced(),
        UPDATE_MISS_ANNOUNCED
    );
    assert_eq!(
        UPDATE_MISS,
        format!(
            "{} Recorded mode is still on; nothing was computed live. Choose settings that match a recording, or ask a developer.",
            UPDATE_MISS_ANNOUNCED
        )
    );
}

#[test]
fn texts_x2_the_window_miss_names_the_bars_and_the_row_text_is_the_recorded_variant() {
    assert_eq!(recorded_texts::window_miss(442, 560), WINDOW_MISS_442_560);
    assert_eq!(
        recorded_texts::window_miss(1, 119),
        "No recorded response covers bars 1 to 119. The ticks already shown stay. Recorded mode is still on; nothing was computed live."
    );
    assert_eq!(recorded_texts::window_load_failed(), WINDOW_LOAD_FAILED);
}

#[test]
fn texts_x3_and_x4_the_row_and_check_alerts() {
    assert_eq!(recorded_texts::row_miss(), ROW_MISS);
    assert_eq!(recorded_texts::check_miss(), CHECK_MISS);
}

#[test]
fn texts_every_miss_alert_is_an_alert_with_no_code_and_no_markup_of_its_own() {
    let alerts = [
        Message::recorded_update_miss(),
        Message::recorded_window_miss(442, 560),
        Message::recorded_row_miss(),
        Message::recorded_check_miss(),
        Message::recorded_startup_failure(RecordedSetErrorKind::DuplicateName, &names(&["a"])),
    ];
    let expected = [
        UPDATE_MISS,
        WINDOW_MISS_442_560,
        ROW_MISS,
        CHECK_MISS,
        "Recorded responses could not be loaded: two examples share a name (a). Recorded mode is still on; nothing was computed live.",
    ];
    for (alert, text) in alerts.iter().zip(expected) {
        assert_eq!(alert.text(), text);
        assert_eq!(alert.kind(), MessageKind::Alert);
        assert!(alert.is_alert());
        assert_eq!(alert.code(), None, "no Code: line");
        assert_eq!(alert.line(), text);
        assert!(!text.contains('<') && !text.contains('&'));
    }
}

// ---- X4: the inspector's unverified line -------------------------------------------

#[test]
fn texts_x4_the_missed_check_line_names_the_rows_in_place_of_the_failed_check_line() {
    assert_eq!(
        recorded_texts::unverified_check_missed(&[40]),
        "No recorded response covered the check for: 1/40 beat."
    );
    assert_eq!(
        recorded_texts::unverified_check_missed(&[2490, 24]),
        "No recorded response covered the check for: 1/24 beat, 1/2490 beat.",
        "ascending, joined as the live lines are"
    );
}

#[test]
fn texts_x4_an_unverified_selection_with_a_missed_row_reads_the_recorded_line() {
    let notice = SelectionNotice::Unverified {
        rows: vec![UncheckedRow {
            division: 40,
            reason: UncheckedReason::NoRecording,
        }],
    };
    assert_eq!(
        notice.unverified_lines(),
        [
            "Unverified selection: no shown row is known to reach this position.",
            "No recorded response covered the check for: 1/40 beat."
        ]
    );
    // The live line is untouched for a live failed check.
    let live = SelectionNotice::Unverified {
        rows: vec![UncheckedRow {
            division: 40,
            reason: UncheckedReason::CheckFailed,
        }],
    };
    assert_eq!(
        live.unverified_lines()[1],
        "The check failed for: 1/40 beat."
    );
}

// ---- M5: the start-up text ---------------------------------------------------------

#[test]
fn texts_m5_each_failure_kind_has_its_reason_in_words() {
    for (kind, reason) in [
        (
            RecordedSetErrorKind::UnreadableExample,
            "a file is not a grid fixture",
        ),
        (
            RecordedSetErrorKind::UnkeyableRequest,
            "a request cannot be looked up",
        ),
        (
            RecordedSetErrorKind::DuplicateName,
            "two examples share a name",
        ),
        (
            RecordedSetErrorKind::DuplicateKey,
            "two examples share a request",
        ),
    ] {
        assert_eq!(recorded_texts::startup_reason(kind), reason);
        assert_eq!(
            recorded_texts::startup_failure(kind, &names(&["x"])),
            format!(
                "Recorded responses could not be loaded: {reason} (x). Recorded mode is still on; nothing was computed live."
            )
        );
    }
}

#[test]
fn texts_m5_several_names_are_joined_in_order_and_the_alert_is_an_alert() {
    let text = recorded_texts::startup_failure(
        RecordedSetErrorKind::DuplicateKey,
        &names(&["one-bar-divisions-5-6", "copy-of-it"]),
    );
    assert_eq!(
        text,
        "Recorded responses could not be loaded: two examples share a request (one-bar-divisions-5-6, copy-of-it). Recorded mode is still on; nothing was computed live."
    );
    let message = Message::recorded_startup_failure(
        RecordedSetErrorKind::DuplicateKey,
        &names(&["one-bar-divisions-5-6", "copy-of-it"]),
    );
    assert_eq!(message.text(), text);
}

#[test]
fn texts_m5_the_viewer_raises_the_alert_and_stays_in_recorded_mode_with_banner_b1() {
    let mut viewer = ViewerState::new();
    viewer.set_recorded(true);
    viewer.recorded_startup_failed(RecordedSetErrorKind::UnreadableExample, &names(&["#2"]));
    let alerts: Vec<String> = viewer.board().alerts().iter().map(Message::line).collect();
    assert_eq!(
        alerts,
        [
            "Recorded responses could not be loaded: a file is not a grid fixture (#2). Recorded mode is still on; nothing was computed live."
        ]
    );
    assert!(viewer.session().is_recorded());
    assert_eq!(viewer.banner_lines(), Some(vec![B1.to_owned()]));
}

// ---- B1 to B3: the banner ----------------------------------------------------------

#[test]
fn banner_b1_with_no_response_shown_yet() {
    assert_eq!(recorded_texts::banner_lines(&[]), [B1]);
}

#[test]
fn banner_b2_names_the_initial_fixture() {
    assert_eq!(
        recorded_texts::banner_lines(&names(&["two-bar-divisions-2-6"])),
        ["RECORDED RESPONSE: two-bar-divisions-2-6 (not computed live; developer setting is on)"]
    );
}

#[test]
fn banner_b3_adds_the_also_from_line_in_first_use_order_leaving_the_initial_out() {
    assert_eq!(
        recorded_texts::banner_lines(&names(&["n1", "n2"])),
        [b2("n1"), "Also from: n2".to_owned()]
    );
    assert_eq!(
        recorded_texts::banner_lines(&names(&["n1", "n3", "n2", "n4"])),
        [b2("n1"), "Also from: n3, n2, n4".to_owned()],
        "three names are shown whole"
    );
}

#[test]
fn banner_b3_shortens_more_than_three_names_to_and_n_more() {
    assert_eq!(
        recorded_texts::banner_lines(&names(&["n1", "n2", "n3", "n4", "n5"])),
        [b2("n1"), "Also from: n2, n3, n4, and 1 more".to_owned()]
    );
    assert_eq!(
        recorded_texts::banner_lines(&names(&["n1", "n2", "n3", "n4", "n5", "n6", "n7", "n8"])),
        [b2("n1"), "Also from: n2, n3, n4, and 4 more".to_owned()]
    );
}

#[test]
fn banner_is_a_pure_function_of_the_used_list() {
    let used = names(&["a", "b", "c", "d", "e"]);
    assert_eq!(
        recorded_texts::banner_lines(&used),
        recorded_texts::banner_lines(&used)
    );
    assert_eq!(recorded_texts::banner_lines(&used).len(), 2);
}

#[test]
fn banner_there_is_none_in_live_mode_and_it_follows_the_used_list_in_recorded_mode() {
    let live = ViewerState::new();
    assert_eq!(live.banner_lines(), None, "live mode has no banner");
    let mut recorded = ViewerState::new();
    recorded.set_recorded(true);
    assert_eq!(recorded.banner_lines(), Some(vec![B1.to_owned()]));
    let rig = recorded_rig();
    assert!(rig.session.is_recorded());
}

// ---- I1 and D3 ---------------------------------------------------------------------

#[test]
fn source_line_i1_reads_source_recorded_response_name() {
    assert_eq!(
        recorded_texts::source_line("two-bar-divisions-2-6"),
        "Source: recorded response two-bar-divisions-2-6"
    );
}

#[test]
fn console_line_d3_carries_the_exact_request_text() {
    let request =
        r#"{"version":"0.1","tempo":{"value":"120.0","note":"quarter"},"divisions":[2,6]}"#;
    assert_eq!(
        recorded_texts::console_line(request),
        format!("TimeTravel recorded mode: no recorded response matches this request: {request}")
    );
}
