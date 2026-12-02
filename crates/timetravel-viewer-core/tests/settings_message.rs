//! `SettingsDraft` and the request it builds (BR7.1, BR7.2, S23, S24), and
//! `Message` wording (BR6.1: message first, code second, plain text).

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{ContractError, WholeNumber, decode_request, encode_request};
use timetravel_viewer_core::{
    AddRefusal, Message, MessageKind, OverBudgetKind, Ratio, SelectionNotice, SettingsDraft,
    SettingsField, TIMELINE_INSTRUCTIONS, UncheckedReason, UncheckedRow, texts,
};

/// A row the engine's evidence does not cover, with the reason.
fn unchecked(division: u64, reason: UncheckedReason) -> UncheckedRow {
    UncheckedRow { division, reason }
}

fn fixture_request(name: &str) -> String {
    let path = format!(
        "{}/../../fixtures/grid/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("a fixture file");
    parse_grid_fixture(&text).expect("a grid fixture").request
}

/// The defaults with some fields typed over.
fn typed(change: impl FnOnce(&mut SettingsDraft)) -> SettingsDraft {
    let mut draft = SettingsDraft::default();
    change(&mut draft);
    draft
}

fn with_start_bar(text: &str) -> SettingsDraft {
    typed(|draft| draft.start_bar = text.to_owned())
}

#[test]
fn settings_open_pre_filled_and_build_the_two_bar_request() {
    let draft = SettingsDraft::default();
    assert_eq!(draft.tempo, "120");
    assert_eq!(draft.counts().id, "quarter");
    assert_eq!(draft.meter().id, "4/4");
    assert_eq!(draft.grouping().id, "1+1+1+1");
    assert_eq!(draft.sample_rate, "48000");
    assert_eq!(draft.start_bar, "1");
    assert_eq!(draft.bars_to_show, "2");

    // Typed equality with what the shared decoder reads from the fixture.
    let built = draft.build_request().expect("readable defaults");
    let decoded = decode_request(fixture_request("two-bar-divisions-2-6").as_bytes())
        .expect("the fixture request decodes");
    assert_eq!(built, decoded);
    // The text the bridge receives decodes back to the same request.
    assert_eq!(
        decode_request(encode_request(&built).as_bytes()).expect("round trip"),
        built
    );
}

#[test]
fn settings_whole_number_fields_accept_digits_after_trimming_spaces() {
    for (text, expected) in [("48000", "48000"), (" 48000 ", "48000"), ("01", "1")] {
        let request = with_start_bar(text).build_request().expect(text);
        assert_eq!(request.start_bar.to_string(), expected, "{text:?}");
    }
}

#[test]
fn settings_whole_number_fields_refuse_everything_but_ascii_digits() {
    for text in [
        "",
        "   ",
        "+2",
        "-1",
        "1.0",
        "1e0",
        "48,000",
        "1 2",
        "\u{661}\u{662}",
        "0x10",
        "1_0",
        "\t1",
    ] {
        let problem = with_start_bar(text)
            .build_request()
            .expect_err(&format!("{text:?} must be refused"));
        assert_eq!(problem.field(), SettingsField::StartBar, "{text:?}");
    }
}

#[test]
fn settings_problem_names_the_field_in_plain_language() {
    // S2 and S3 (from U5): the rule is named, not "digits only".
    let problem = with_start_bar("x").build_request().expect_err("refused");
    assert_eq!(
        problem.text(),
        "Start bar needs a whole number of 1 or more."
    );
    let draft = typed(|draft| draft.bars_to_show = "1.0".to_owned());
    assert_eq!(
        draft.build_request().expect_err("refused").text(),
        "Bars to show needs a whole number of 1 or more."
    );
    // Sample rate keeps the U1 wording (the engine judges its value).
    let draft = typed(|draft| draft.sample_rate = "48,000".to_owned());
    assert_eq!(
        draft.build_request().expect_err("refused").text(),
        "Settings problem. Sample rate must be a whole number, written with digits only."
    );
}

#[test]
fn settings_the_first_unreadable_field_in_form_order_is_the_one_named() {
    let draft = typed(|draft| {
        draft.sample_rate = "x".to_owned();
        draft.start_bar = "y".to_owned();
        draft.bars_to_show = "z".to_owned();
    });
    assert_eq!(
        draft.build_request().expect_err("refused").field(),
        SettingsField::SampleRate
    );
}

#[test]
fn settings_digits_of_any_length_are_sent_exactly_and_the_tempo_is_sent_as_typed() {
    let long = "99999999999999999999999999999999999999999999";
    let draft = typed(|draft| {
        draft.sample_rate = format!(" {long} ");
        draft.tempo = " abc ".to_owned();
    });
    let request = draft.build_request().expect("only the digits are checked");
    assert_eq!(
        request.sample_rate,
        WholeNumber::parse(long).expect("digits")
    );
    assert_eq!(request.tempo.value, " abc ", "the tempo is never trimmed");
    assert!(encode_request(&request).contains(long));
}

#[test]
fn settings_the_choices_map_to_the_contract_fields_and_never_ask_for_rounding() {
    let mut draft = SettingsDraft::default();
    assert!(draft.set_counts("dotted-quarter"));
    assert!(draft.set_meter("6/8"));
    assert!(draft.set_grouping("3+3"));
    assert!(
        !draft.set_counts("nonsense"),
        "an unknown choice is refused"
    );
    let request = draft.build_request().expect("readable");
    assert_eq!(request.tempo.note, "quarter");
    assert!(request.tempo.dotted);
    assert_eq!(request.meter.numerator.to_string(), "6");
    assert_eq!(request.meter.denominator.to_string(), "8");
    assert_eq!(
        request
            .beat_grouping
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["3", "3"]
    );
    assert_eq!(
        request
            .divisions
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["2", "3", "4", "5", "6"]
    );
    assert_eq!(request.frame_rounding, None);
}

#[test]
fn message_shows_the_message_first_and_the_code_second() {
    let error = ContractError::not_yet_supported();
    let message = Message::engine_error(&error);
    assert_eq!(message.kind(), MessageKind::EngineError);
    assert_eq!(
        message.line(),
        "This build supports only 120 quarter-note BPM, 4/4 and 48000 Hz from bar 1 with the first-slice division sets. (not-yet-supported)"
    );
    assert_eq!(message.code(), Some("not-yet-supported"));
    assert!(message.is_alert());
}

#[test]
fn message_text_is_plain_text_and_never_interpreted() {
    let mut body = (*ContractError::not_yet_supported()).clone();
    body.message = "<img src=x onerror=alert(1)> & <b>bold</b>".to_owned();
    let message = Message::engine_error(&body.into());
    assert_eq!(
        message.line(),
        "<img src=x onerror=alert(1)> & <b>bold</b> (not-yet-supported)"
    );
}

#[test]
fn message_status_and_settings_lines_carry_no_code() {
    assert_eq!(Message::updating().line(), "Updating grid...");
    assert_eq!(Message::updated().line(), "Grid updated.");
    assert!(!Message::updated().is_alert());
    let problem = with_start_bar("").build_request().expect_err("refused");
    let message = Message::settings_problem(&problem);
    assert_eq!(message.kind(), MessageKind::SettingsProblem);
    assert_eq!(message.code(), None);
    assert!(message.is_alert());
}

#[test]
fn message_the_bridge_failures_use_the_shared_internal_failure_shape() {
    let start = Message::engine_error(&ContractError::wasm_start_failure());
    assert_eq!(
        start.line(),
        "The engine could not start in the browser. Reload the page to try again. (internal-failure)"
    );
    // The latched-failure wording proposed in the NFR Design (pending the
    // owner's confirmation at the checkpoint).
    let latched = Message::latched_engine_failure();
    assert_eq!(
        latched.line(),
        "The engine failed. Reload the page to try again. (internal-failure)"
    );
    assert_eq!(latched.kind(), MessageKind::EngineError);
}

// ---- U5: S1 to S3b, in order, with the exact texts and the focus target ------------

fn problem(draft: &SettingsDraft) -> (SettingsField, String) {
    let found = draft.build_request().expect_err("a field is invalid");
    (found.field(), found.text())
}

fn bars(start: &str, count: &str) -> SettingsDraft {
    typed(|draft| {
        draft.start_bar = start.to_owned();
        draft.bars_to_show = count.to_owned();
    })
}

#[test]
fn s2_start_bar_is_digits_from_1_to_1_000_000() {
    assert_eq!(
        problem(&with_start_bar("0")),
        (
            SettingsField::StartBar,
            "Start bar needs a whole number of 1 or more.".to_owned()
        )
    );
    assert_eq!(
        problem(&with_start_bar("1000001")),
        (
            SettingsField::StartBar,
            "Start bar can be at most 1,000,000.".to_owned()
        )
    );
    for text in ["1", "01", " 5 ", "1000000"] {
        // Bars to show 1 keeps the range at or below bar 1,000,000.
        assert!(bars(text, "1").build_request().is_ok(), "{text:?}");
    }
}

#[test]
fn s3_bars_to_show_is_digits_from_1_to_1_000_and_scenario_15_names_the_rule() {
    let zero = bars("1", "0");
    assert_eq!(
        problem(&zero),
        (
            SettingsField::BarsToShow,
            "Bars to show needs a whole number of 1 or more.".to_owned()
        )
    );
    assert_eq!(
        problem(&bars("1", "1001")),
        (
            SettingsField::BarsToShow,
            "Bars to show can be at most 1,000.".to_owned()
        )
    );
    assert!(bars("1", "1000").build_request().is_ok());
    assert!(bars("1", "1").build_request().is_ok());
    // Scenario 14: start bar 2, one bar.
    let request = bars("2", "1").build_request().expect("bar 2");
    assert_eq!(request.start_bar.to_string(), "2");
    assert_eq!(request.bar_count.to_string(), "1");
}

#[test]
fn s3b_the_whole_range_stays_at_or_below_bar_1_000_000_and_names_bars_to_show() {
    let text = "This viewer shows bars up to 1,000,000. Lower Bars to show or Start bar.";
    // Scenario 18: start 1,000,000 with 5 bars is refused, with 1 it is accepted.
    assert_eq!(
        problem(&bars("1000000", "5")),
        (SettingsField::BarsToShow, text.to_owned())
    );
    assert!(bars("1000000", "1").build_request().is_ok());
    // 999,901 + 100 ends exactly at bar 1,000,000; one more bar does not.
    assert!(bars("999901", "100").build_request().is_ok());
    assert_eq!(
        problem(&bars("999901", "101")),
        (SettingsField::BarsToShow, text.to_owned())
    );
}

#[test]
fn s1_the_first_invalid_field_in_form_order_is_the_one_named() {
    // Sample rate, then Start bar, then Bars to show.
    let all = typed(|draft| {
        draft.sample_rate = "x".to_owned();
        draft.start_bar = "0".to_owned();
        draft.bars_to_show = "0".to_owned();
    });
    assert_eq!(problem(&all).0, SettingsField::SampleRate);
    assert_eq!(problem(&bars("0", "0")).0, SettingsField::StartBar);
    assert_eq!(problem(&bars("1", "0")).0, SettingsField::BarsToShow);
    // S3b only when both are valid: an invalid Start bar wins.
    assert_eq!(problem(&bars("1000001", "5")).0, SettingsField::StartBar);
}

#[test]
fn nfr10_3_text_of_any_length_is_refused_with_its_message_or_passed_on_never_cut() {
    let long = "9".repeat(100_000);
    assert_eq!(
        problem(&bars(&long, "1")),
        (
            SettingsField::StartBar,
            "Start bar can be at most 1,000,000.".to_owned()
        )
    );
    assert_eq!(
        problem(&bars("1", &long)),
        (
            SettingsField::BarsToShow,
            "Bars to show can be at most 1,000.".to_owned()
        )
    );
    // Sample rate and tempo have no length limit of the viewer's own.
    let draft = typed(|draft| {
        draft.sample_rate = long.clone();
        draft.tempo = "1".repeat(10_000);
    });
    let request = draft.build_request().expect("passed on to the engine");
    assert_eq!(request.sample_rate.to_string().len(), 100_000);
    assert_eq!(request.tempo.value.len(), 10_000);
}

#[test]
fn nfr10_2_markup_in_a_field_is_refused_as_text_and_the_problem_never_echoes_it() {
    let (field, text) = problem(&with_start_bar("<script>alert(1)</script>"));
    assert_eq!(field, SettingsField::StartBar);
    assert_eq!(text, "Start bar needs a whole number of 1 or more.");
    assert!(!text.contains('<') && !text.contains("script"), "{text}");
    // The tempo is the engine's to judge: it is sent exactly as typed.
    let draft = typed(|draft| draft.tempo = "<b>120</b>".to_owned());
    assert_eq!(
        draft.build_request().expect("sent").tempo.value,
        "<b>120</b>"
    );
}

#[test]
fn the_request_for_update_grid_carries_the_rows_given() {
    let request = SettingsDraft::default()
        .build_request_for(&[2, 4, 7])
        .expect("readable");
    let divisions: Vec<_> = request.divisions.iter().map(ToString::to_string).collect();
    assert_eq!(divisions, ["2", "4", "7"]);
    // The checks are the same ones.
    assert_eq!(
        with_start_bar("0")
            .build_request_for(&[2])
            .expect_err("refused")
            .field(),
        SettingsField::StartBar
    );
}

// ---- U5: every new text, pinned by one test ----------------------------------------

#[test]
fn text_updating_grid_with_and_without_a_previous_result() {
    assert_eq!(Message::updating_grid(false).line(), "Updating grid.");
    assert_eq!(
        Message::updating_grid(true).line(),
        "Updating grid. The previous result stays shown."
    );
    assert!(!Message::updating_grid(true).is_alert());
    assert_eq!(texts::updating_button(), "Updating ...");
}

#[test]
fn text_grid_not_computed_and_the_previous_result_label() {
    assert_eq!(Message::grid_not_computed().line(), "Grid not computed");
    assert_eq!(texts::previous_result(), "Previous result");
}

#[test]
fn text_the_wait_message_is_a_polite_status() {
    let message = Message::please_wait();
    assert_eq!(message.line(), "Please wait. The grid is still updating.");
    assert_eq!(message.kind(), MessageKind::Status);
    assert!(!message.is_alert());
}

#[test]
fn text_the_row_messages() {
    assert_eq!(
        Message::rows_updating().line(),
        "Updating rows. The previous rows stay shown."
    );
    assert_eq!(
        Message::row_change_cancelled().line(),
        "Row change cancelled by Update grid."
    );
    assert_eq!(Message::row_removed(4).line(), "Row 1/4 beat removed.");
    assert_eq!(
        Message::row_removed_selection_cleared(5).line(),
        "Row 1/5 beat removed. Selection cleared."
    );
    assert_eq!(
        Message::selection_cleared().line(),
        "Selection cleared. No row shown reaches the selected tick."
    );
    assert_eq!(
        Message::selection_unverified(&[
            unchecked(24, UncheckedReason::NotYetChecked),
            unchecked(2490, UncheckedReason::NotYetChecked)
        ])
        .line(),
        "Selection kept. Not yet checked whether 1/24 beat, 1/2490 beat reaches the selected tick."
    );
    assert_eq!(
        texts::row_unverified(),
        "Not yet checked whether this row reaches the selected tick."
    );
    let failed = Message::row_change_failed();
    assert_eq!(
        failed.line(),
        "Row change failed. The previous rows are still shown."
    );
    assert!(failed.is_alert());
}

#[test]
fn text_each_add_refusal_is_an_alert_with_its_r1_wording() {
    for (refusal, text) in [
        (
            AddRefusal::NotAWholeNumber,
            "That row was not added. Enter a whole number of 1 or more.",
        ),
        (
            AddRefusal::TooLarge,
            "That row was not added. The largest division is 1,000,000.",
        ),
        (AddRefusal::Duplicate(7), "Row 1/7 beat is already shown."),
        (
            AddRefusal::Full,
            "That row was not added. At most 12 rows can be shown. Remove one first.",
        ),
    ] {
        let message = Message::add_refused(&refusal);
        assert_eq!(message.line(), text);
        assert_eq!(message.kind(), MessageKind::Refusal);
        assert!(message.is_alert(), "{text}");
    }
}

#[test]
fn text_the_window_status_and_the_failure_lines() {
    assert_eq!(
        Message::loading_ticks(442, 560).line(),
        "Loading ticks for bars 442 to 560 ..."
    );
    assert!(!Message::loading_ticks(1, 2).is_alert());
    let failed = Message::ticks_not_loaded();
    assert_eq!(
        failed.line(),
        "Ticks could not be loaded. The ticks already shown stay."
    );
    assert!(failed.is_alert());
    let error = ContractError::not_yet_supported();
    let problem = Message::problem_line(&error);
    assert_eq!(problem.line(), format!("Problem: {}", error.message));
    assert_eq!(Message::code_line(&error).line(), "Code: not-yet-supported");
}

#[test]
fn text_the_state_texts_of_a_row() {
    assert_eq!(texts::dense(), "zoom in to see ticks");
    assert_eq!(texts::waiting(), "Loading ticks ...");
    assert_eq!(
        texts::load_failed(),
        "Ticks could not be loaded for these bars."
    );
    assert_eq!(
        texts::too_much_open(),
        "Not loaded: too much is open at this zoom. Zoom in or out."
    );
}

#[test]
fn text_w3_a_row_too_big_on_its_own_names_its_division_and_its_estimate() {
    assert_eq!(
        texts::too_big_on_its_own(24_000, 96_004),
        "Not shown: one bar of 1/24000 beat has up to 96,004 ticks, more than the 10,000 this viewer requests at once. Zooming cannot show them, because the engine returns whole bars. Remove the row or use a coarser division."
    );
    assert_eq!(
        texts::over_budget(OverBudgetKind::TooBigOnItsOwn, 24_001, 96_008),
        texts::too_big_on_its_own(24_001, 96_008)
    );
}

#[test]
fn text_w3_a_row_left_out_for_now_names_the_estimate_of_the_rows_shown_together() {
    assert_eq!(
        texts::left_out_for_now(10_044),
        "Left out for now: the rows shown together would have about 10,044 ticks a bar, more than the 10,000 this viewer requests at once. This row would load on its own. Remove rows or use coarser divisions."
    );
    assert_eq!(
        texts::over_budget(OverBudgetKind::LeftOutForNow, 2_490, 10_044),
        texts::left_out_for_now(10_044)
    );
    assert_eq!(
        texts::over_budget(OverBudgetKind::TooMuchOpen, 5, 0),
        texts::too_much_open()
    );
}

#[test]
fn text_every_row_state_has_words_of_its_own() {
    let all = [
        texts::dense(),
        texts::waiting(),
        texts::load_failed(),
        texts::too_much_open(),
        texts::too_big_on_its_own(24_000, 96_004),
        texts::left_out_for_now(10_044),
        texts::unavailable(1_000, &Ratio::new(3, 4).expect("3/4")),
    ];
    for (index, text) in all.iter().enumerate() {
        assert!(!text.is_empty(), "state {index} has text");
        for other in &all[index + 1..] {
            assert_ne!(text, other);
        }
    }
}

#[test]
fn text_an_unavailable_span_says_why_in_the_engines_own_figures() {
    let text = texts::unavailable(1_000, &Ratio::new(3, 4).expect("3/4"));
    assert!(text.contains("1/1000 beat"), "{text}");
    assert!(text.contains("unavailable"), "{text}");
    assert!(text.contains("shorter than one frame"), "{text}");
    assert!(text.contains("3/4"), "{text}");
}

#[test]
fn text_the_ruler_notes_that_beat_labels_are_hidden() {
    assert!(texts::beat_labels_hidden().contains("hidden"));
}

#[test]
fn text_m2_the_inspectors_empty_text_follows_the_selection_notice() {
    let standard = "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter.";
    assert_eq!(SelectionNotice::None.inspector_empty_text(), standard);
    assert_eq!(
        SelectionNotice::SettingsChanged.inspector_empty_text(),
        standard
    );
    assert_eq!(
        SelectionNotice::RowRemoved.inspector_empty_text(),
        "Nothing selected yet. The row for the selected tick was removed."
    );
    assert_eq!(SelectionNotice::default(), SelectionNotice::None);
}

// ---- Bolt 6, Step 5: the texts U6 supplies (FD F1, I3, N7; NFR10.2) ---------------------
// Written before the behaviour: against the stubs these fail.

/// A text that is shown or spoken is plain text: no markup characters, one line.
fn assert_plain(text: &str) {
    assert!(!text.is_empty(), "a text was not written");
    assert!(
        !text.contains(['<', '>', '&', '`', '\n', '\r', '"']),
        "plain text only: {text:?}"
    );
}

#[test]
fn text_i3_the_unverified_status_lines_are_pinned_one_by_one() {
    assert_eq!(
        texts::unverified_first_line(),
        "Unverified selection: no shown row is known to reach this position."
    );
    assert_eq!(texts::row_names(&[2496]), "1/2496 beat");
    assert_eq!(
        texts::row_names(&[3, 5, 2496]),
        "1/3 beat, 1/5 beat, 1/2496 beat"
    );
    assert_eq!(
        texts::unverified_not_checked_yet(&[2496]),
        "Not checked yet: 1/2496 beat."
    );
    assert_eq!(
        texts::unverified_not_checked_yet(&[3, 5]),
        "Not checked yet: 1/3 beat, 1/5 beat."
    );
    assert_eq!(
        texts::unverified_cannot_be_checked(&[24_000]),
        "Cannot be checked here: 1/24000 beat. One bar of such a row has too many ticks for the viewer to ask the engine about it on its own (the viewer's limit is 10,000 positions in one request)."
    );
    assert_eq!(
        texts::unverified_check_failed(&[2496]),
        "The check failed for: 1/2496 beat."
    );
}

#[test]
fn text_i3_the_over_budget_wording_promises_no_answer_and_the_not_yet_wording_is_only_for_pending_rows()
 {
    let over_budget = texts::unverified_cannot_be_checked(&[24_000]);
    for promise in [
        "yet",
        "soon",
        "will",
        "wait",
        "pending",
        "later",
        "try again",
    ] {
        assert!(
            !over_budget.to_lowercase().contains(promise),
            "never says an answer is coming: {over_budget:?} ({promise})"
        );
    }
    let failed = texts::unverified_check_failed(&[2496]);
    assert!(
        !failed.to_lowercase().contains("yet"),
        "a failed check is not 'not yet': {failed:?}"
    );
    assert!(texts::unverified_not_checked_yet(&[3]).contains("yet"));
}

#[test]
fn text_i3_the_inspector_lines_follow_the_notice_in_the_order_of_the_table() {
    // Scenario 25: only a row not yet checked.
    let pending = SelectionNotice::Unverified {
        rows: vec![unchecked(2496, UncheckedReason::NotYetChecked)],
    };
    assert_eq!(
        pending.unverified_lines(),
        [
            "Unverified selection: no shown row is known to reach this position.",
            "Not checked yet: 1/2496 beat."
        ]
    );
    // Scenario 26: a row too big to ask.
    let too_big = SelectionNotice::Unverified {
        rows: vec![unchecked(24_000, UncheckedReason::TooBigToAsk)],
    };
    assert_eq!(
        too_big.unverified_lines(),
        [
            texts::unverified_first_line(),
            texts::unverified_cannot_be_checked(&[24_000])
        ]
    );
    // Scenario 27: the failed check replaces "not yet".
    let failed = SelectionNotice::Unverified {
        rows: vec![unchecked(2496, UncheckedReason::CheckFailed)],
    };
    assert_eq!(
        failed.unverified_lines(),
        [
            texts::unverified_first_line(),
            "The check failed for: 1/2496 beat.".to_owned()
        ]
    );
    // Mixed: one sentence per reason, each row in one sentence only, the rows of a
    // sentence ascending and joined with ", ".
    let mixed = SelectionNotice::Unverified {
        rows: vec![
            unchecked(5, UncheckedReason::CheckFailed),
            unchecked(3, UncheckedReason::NotYetChecked),
            unchecked(24_000, UncheckedReason::TooBigToAsk),
            unchecked(7, UncheckedReason::NotYetChecked),
        ],
    };
    assert_eq!(
        mixed.unverified_lines(),
        [
            texts::unverified_first_line(),
            texts::unverified_not_checked_yet(&[3, 7]),
            texts::unverified_cannot_be_checked(&[24_000]),
            texts::unverified_check_failed(&[5]),
        ]
    );
    // Every other notice has no unverified lines.
    for notice in [
        SelectionNotice::None,
        SelectionNotice::RowRemoved,
        SelectionNotice::SettingsChanged,
    ] {
        assert!(notice.unverified_lines().is_empty(), "{notice:?}");
    }
}

#[test]
fn text_i3_the_announcement_when_the_unverified_state_begins() {
    // Only rows not yet checked: U5's own wording stays (scenario 25).
    assert_eq!(
        Message::selection_unverified(&[unchecked(2496, UncheckedReason::NotYetChecked)]).line(),
        "Selection kept. Not yet checked whether 1/2496 beat reaches the selected tick."
    );
    // Scenario 26: a row that can never be asked.
    assert_eq!(
        Message::selection_unverified(&[unchecked(24_000, UncheckedReason::TooBigToAsk)]).line(),
        "Selection kept as unverified. Cannot be checked here: 1/24000 beat."
    );
    // A failed check.
    assert_eq!(
        Message::selection_unverified(&[unchecked(2496, UncheckedReason::CheckFailed)]).line(),
        "Selection kept as unverified. The check failed for: 1/2496 beat."
    );
    // Mixed reasons: one short sentence for each, in the order of the inspector.
    let mixed = Message::selection_unverified(&[
        unchecked(5, UncheckedReason::CheckFailed),
        unchecked(3, UncheckedReason::NotYetChecked),
        unchecked(24_000, UncheckedReason::TooBigToAsk),
    ]);
    assert_eq!(
        mixed.line(),
        "Selection kept as unverified. Not checked yet: 1/3 beat. Cannot be checked here: 1/24000 beat. The check failed for: 1/5 beat."
    );
    assert!(!mixed.is_alert(), "polite, once");
    assert_eq!(mixed.kind(), MessageKind::Status);
}

#[test]
fn text_n7_a_blocked_move_says_why_in_u5s_own_words_as_a_polite_status() {
    let dense = Message::blocked_move(2, &texts::dense());
    assert_eq!(dense.line(), "1/2 beat row. zoom in to see ticks");
    assert_eq!(dense.kind(), MessageKind::Status);
    assert!(!dense.is_alert(), "the polite region, never the alert");
    assert!(!dense.is_clearing());
    assert_eq!(
        Message::blocked_move(2, &texts::load_failed()).line(),
        "1/2 beat row. Ticks could not be loaded for these bars."
    );
    assert_eq!(
        Message::blocked_move(24_000, &texts::too_big_on_its_own(24_000, 96_000)).line(),
        format!(
            "1/24000 beat row. {}",
            texts::too_big_on_its_own(24_000, 96_000)
        )
    );
    assert_eq!(
        Message::blocked_move(2, &texts::too_much_open()).line(),
        "1/2 beat row. Not loaded: too much is open at this zoom. Zoom in or out."
    );
}

#[test]
fn text_f1_a_loaded_row_with_no_tick_in_view_has_its_own_status_sentence() {
    assert_eq!(
        texts::no_tick_in_view(),
        "No tick of this row is in view. Press Left or Right to move along the row."
    );
}

#[test]
fn text_i3_the_inspector_empty_texts_are_unchanged_and_an_unverified_notice_is_not_empty() {
    let standard = "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter.";
    let unverified = SelectionNotice::Unverified {
        rows: vec![unchecked(2496, UncheckedReason::NotYetChecked)],
    };
    assert_eq!(unverified.inspector_empty_text(), standard);
    assert_eq!(
        SelectionNotice::RowRemoved.inspector_empty_text(),
        "Nothing selected yet. The row for the selected tick was removed."
    );
}

#[test]
fn text_a3_the_canvas_instruction_text_lists_the_keys_and_says_spans_are_stops() {
    // Pinned by this one test (FD "Work outside the code"): it replaces the
    // Chrome check X3's length check as the pin.
    assert_eq!(
        TIMELINE_INSTRUCTIONS,
        "Rows of ticks, in the order of the row labels. Press Left, Right, Up or Down to move between ticks and unavailable spans, which are stops too, and Enter to select the focused tick. Press plus or minus to zoom in or out around the focused tick, 0 to fit the whole range, Shift with Left or Right to pan, and Home or End to go to the start or end of the range. With a mouse, drag to pan, scroll to zoom at the pointer, and use the bar under the rows to move."
    );
    assert_plain(TIMELINE_INSTRUCTIONS);
}

#[test]
fn text_nfr10_2_every_new_text_is_plain_text_and_repeats_nothing_a_person_typed() {
    assert_plain(&texts::no_tick_in_view());
    assert_plain(&texts::unverified_first_line());
    assert_plain(&texts::unverified_not_checked_yet(&[3, 5]));
    assert_plain(&texts::unverified_check_failed(&[3]));
    // The over-budget sentence carries an apostrophe and parentheses but no markup.
    let long = texts::unverified_cannot_be_checked(&[24_000]);
    assert!(!long.contains(['<', '>', '&', '`', '\n']), "{long:?}");
    assert_plain(&Message::blocked_move(2, &texts::dense()).line());
    assert_plain(
        &Message::selection_unverified(&[unchecked(24_000, UncheckedReason::TooBigToAsk)]).line(),
    );
}

#[test]
fn text_nfr10_2_engine_text_in_a_row_or_window_failure_stays_plain_text() {
    let mut body = (*ContractError::not_yet_supported()).clone();
    body.message = "<img src=x onerror=alert(1)> & \"quoted\"".to_owned();
    let error: ContractError = body.into();
    assert_eq!(
        Message::problem_line(&error).line(),
        "Problem: <img src=x onerror=alert(1)> & \"quoted\""
    );
}
