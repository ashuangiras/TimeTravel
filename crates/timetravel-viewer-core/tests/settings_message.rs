//! `SettingsDraft` and the request it builds (BR7.1, BR7.2, S23, S24), and
//! `Message` wording (BR6.1: message first, code second, plain text).

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{ContractError, WholeNumber, decode_request, encode_request};
use timetravel_viewer_core::{Message, MessageKind, SettingsDraft, SettingsField};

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
    for (text, expected) in [
        ("48000", "48000"),
        (" 48000 ", "48000"),
        ("01", "1"),
        ("0", "0"),
    ] {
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
    let problem = with_start_bar("x").build_request().expect_err("refused");
    assert_eq!(
        problem.text(),
        "Settings problem. Start bar must be a whole number, written with digits only."
    );
    let draft = typed(|draft| draft.bars_to_show = "1.0".to_owned());
    assert_eq!(
        draft.build_request().expect_err("refused").text(),
        "Settings problem. Bars to show must be a whole number, written with digits only."
    );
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
