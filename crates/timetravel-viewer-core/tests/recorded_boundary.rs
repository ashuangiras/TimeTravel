//! The rendering boundary of the recorded texts (Bolt 8, U7; security design S1;
//! NFR10.1).
//!
//! Kept completely apart from the name rule: a fixture name is validated at
//! build time (`name_rule`), and this file never uses that rule, because the
//! rule would reject the very strings used here. Every string built from a
//! fixture name or a request text is made by one set of pure functions that take
//! `&str` and return `String` with the text interpolated **unchanged**; nothing
//! is escaped, dropped, interpreted or wrapped in markup. The page shows these
//! strings only as text nodes.
#![cfg(feature = "recorded")]

use timetravel_contract::RecordedSetErrorKind;
use timetravel_viewer_core::{Message, recorded_texts};

const MARKUP: &str = "<b>x</b><img src=x onerror=1>";
const ENTITY: &str = "&amp; <script>";

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn boundary_the_banner_carries_a_markup_like_name_exactly_as_given() {
    for odd in [MARKUP, ENTITY] {
        let lines = recorded_texts::banner_lines(&names(&[odd]));
        assert_eq!(
            lines,
            [format!(
                "RECORDED RESPONSE: {odd} (not computed live; developer setting is on)"
            )]
        );
    }
}

#[test]
fn boundary_the_also_from_line_carries_markup_like_names_exactly_as_given() {
    let lines = recorded_texts::banner_lines(&names(&["first", MARKUP, ENTITY]));
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1], format!("Also from: {MARKUP}, {ENTITY}"));
}

#[test]
fn boundary_the_source_line_carries_a_markup_like_name_exactly_as_given() {
    for odd in [MARKUP, ENTITY] {
        assert_eq!(
            recorded_texts::source_line(odd),
            format!("Source: recorded response {odd}")
        );
    }
}

#[test]
fn boundary_the_console_line_carries_markup_like_request_text_exactly_as_given() {
    for odd in [MARKUP, ENTITY] {
        assert_eq!(
            recorded_texts::console_line(odd),
            format!("TimeTravel recorded mode: no recorded response matches this request: {odd}")
        );
    }
}

#[test]
fn boundary_the_startup_text_carries_markup_like_names_exactly_as_given() {
    let kind = RecordedSetErrorKind::DuplicateName;
    for odd in [MARKUP, ENTITY] {
        let text = recorded_texts::startup_failure(kind, &names(&[odd]));
        assert!(text.contains(&format!("({odd})")), "{text}");
        assert_eq!(
            Message::recorded_startup_failure(kind, &names(&[odd])).text(),
            text,
            "the message and the builder agree"
        );
    }
}

#[test]
fn boundary_the_fixed_texts_add_no_markup_of_their_own() {
    let texts = [
        recorded_texts::update_miss(),
        recorded_texts::update_miss_announced(),
        recorded_texts::window_miss(442, 560),
        recorded_texts::window_load_failed(),
        recorded_texts::row_miss(),
        recorded_texts::check_miss(),
        recorded_texts::unverified_check_missed(&[40]),
        recorded_texts::banner_lines(&[]).join("\n"),
        recorded_texts::banner_lines(&names(&["a", "b"])).join("\n"),
        recorded_texts::source_line("a"),
        recorded_texts::console_line("{}"),
    ];
    for text in texts {
        assert!(!text.is_empty(), "a builder returned nothing");
        assert!(
            !text.contains('<') && !text.contains('>') && !text.contains('&'),
            "markup of its own: {text}"
        );
    }
}

/// The recorded code never builds markup from a name or a request: the page
/// shows text nodes only. A source guard over the files that make or show the
/// banner, the source line and the messages.
#[test]
fn boundary_source_guard_the_banner_source_and_message_code_never_uses_inner_html() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let files = [
        "src/message.rs",
        "src/inspector.rs",
        "src/viewer.rs",
        "src/session.rs",
        "../timetravel-viewer/src/app.rs",
        "../timetravel-viewer/src/recorded.rs",
        "../timetravel-viewer/src/scheduler.rs",
    ];
    for file in files {
        let path = format!("{manifest}/{file}");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        assert!(!text.contains("inner_html"), "{file} uses inner_html");
        assert!(
            !text.contains("set_inner_html"),
            "{file} uses set_inner_html"
        );
    }
}

/// The guard above passes on a page with no banner at all, so it also requires
/// the banner to be drawn from the core's builder (one set of pure functions).
#[test]
fn boundary_source_guard_the_page_draws_the_banner_from_the_cores_builder() {
    let path = format!(
        "{}/../timetravel-viewer/src/app.rs",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the page source");
    assert!(
        text.contains("banner_lines"),
        "app.rs shows the banner from the core's banner_lines"
    );
}
