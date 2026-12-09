//! Contract 0.7: the runs of `unavailableSpans` and their cap, beyond what
//! `maps.rs` pins: the spans a `window` or a `count` touches bar by bar, a run
//! that is computed per segment and never by walking bars, and the order in which
//! `window` and `count` refuse (the floor and the endpoint come before the cap).
//!
//! The expected values are derived by hand from the timeline in the comments; none
//! comes from running the engine. Results are read as text, so this file needs no
//! JSON reader: the list is cut out of the encoded answer and its entries are
//! compared as `division:span:firstBar-lastBar:step`.

use std::time::{Duration, Instant};

use timetravel_contract::encode_answer_outcome;
use timetravel_engine::api::answer_any_encoded;

fn answer(request: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(request.as_bytes()))
}

fn number_after(chunk: &str, key: &str) -> String {
    let marker = format!("\"{key}\":");
    let start = chunk.find(&marker).map_or(0, |at| at + marker.len());
    chunk
        .get(start..)
        .unwrap_or("")
        .trim_start_matches('"')
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect()
}

/// The entries of `unavailableSpans` as `division:span:firstBar-lastBar:num/den`.
fn listed(text: &str) -> Vec<String> {
    let Some(start) = text.find("\"unavailableSpans\":[") else {
        return Vec::new();
    };
    let list = text.get(start..).unwrap_or("");
    let list = list.split_once("]}]").map_or(list, |(entries, _)| entries);
    list.split("{\"division\"")
        .skip(1)
        .map(|chunk| {
            let chunk = format!("\"division\"{chunk}");
            let step = chunk
                .split_once("\"framesPerStep\"")
                .map_or("", |(_, step)| step);
            format!(
                "{}:{}:{}-{}:{}/{}",
                number_after(&chunk, "division"),
                number_after(&chunk, "span"),
                number_after(&chunk, "firstBar"),
                number_after(&chunk, "lastBar"),
                number_after(step, "numerator"),
                number_after(step, "denominator"),
            )
        })
        .collect()
}

fn request(operation: &str, timeline: &str, changes: &str, members: &str) -> String {
    let operation = if operation == "grid" {
        String::new()
    } else {
        format!(r#","operation":"{operation}""#)
    };
    format!(r#"{{"version":"0.7"{operation},{timeline},{changes},{members}}}"#)
}

fn entry(bar: i64, tempo: &str, numerator: usize) -> String {
    let grouping = vec!["1"; numerator].join(",");
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{tempo}","note":"quarter"}},"meter":{{"numerator":{numerator},"denominator":32}},"beatGrouping":[{grouping}]}}"#
    )
}

fn changes(entries: &[String]) -> String {
    format!(r#""changes":[{}]"#, entries.join(","))
}

fn window(first: &str, end: &str, division: u32) -> String {
    format!(
        r#""window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":[{division}]"#
    )
}

// 4 Hz, 4/4 in quarters (a span is a quarter): 120 BPM has a span of 2 frames, 240
// BPM of 1 frame, so division 2 (a step of 1/2 frame) is unavailable at 240 BPM.
// Bar 1 is frames 0 to 8; from bar 2 every bar is 4 frames: bar 2 is [8, 12), bar 3
// [12, 16), bar 4 [16, 20), bar 5 [20, 24).
const FOUR_HZ: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":4"#;

fn four_hz_entry(bar: i64, tempo: &str) -> String {
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{tempo}","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1]}}"#
    )
}

fn four_hz(operation: &str, entries: &[String], members: &str) -> String {
    answer(&request(operation, FOUR_HZ, &changes(entries), members))
}

#[test]
fn a_window_reports_each_bar_with_only_the_spans_it_overlaps_there() {
    // [15, 21) overlaps span 4 of bar 3 (frame 15), all of bar 4, and span 1 of bar
    // 5 (frame 20), all at 240 BPM where division 2 is unavailable (step 1/2).
    // Bars 3 and 4 share span 4 and bars 4 and 5 share span 1; spans 2 and 3 are
    // reported for bar 4 alone, which a list per segment could not say.
    for operation in ["window", "count"] {
        let text = four_hz(
            operation,
            &[four_hz_entry(2, "240"), four_hz_entry(6, "120")],
            &window("15", "21", 2),
        );
        assert_eq!(
            listed(&text),
            ["2:1:4-5:1/2", "2:2:4-4:1/2", "2:3:4-4:1/2", "2:4:3-4:1/2"],
            "{operation}: {text}"
        );
    }
}

#[test]
fn a_window_that_leaves_the_unavailable_stretch_ends_the_run_with_the_last_bar_it_touches() {
    // [10, 26) is bars 2 to 6 in part: bar 2 from frame 10 (spans 3 and 4), bars 3
    // to 5 whole, bar 6 (120 BPM, division 2 available) from frame 24. Division 2
    // is unavailable in bars 2 to 5 only.
    for operation in ["window", "count"] {
        let text = four_hz(
            operation,
            &[four_hz_entry(2, "240"), four_hz_entry(6, "120")],
            &window("10", "26", 2),
        );
        assert_eq!(
            listed(&text),
            ["2:1:3-5:1/2", "2:2:3-5:1/2", "2:3:2-5:1/2", "2:4:2-5:1/2"],
            "{operation}: {text}"
        );
    }
}

#[test]
fn a_map_that_repeats_its_tempo_makes_one_run_across_segments_of_a_window() {
    // Three entries of the same 240 BPM definition are three segments; the runs of
    // bars 2 to 9 are one entry for each span.
    let entries = [
        four_hz_entry(2, "240"),
        four_hz_entry(4, "240"),
        four_hz_entry(6, "240"),
    ];
    let text = four_hz("count", &entries, &window("8", "40", 2));
    assert_eq!(
        listed(&text),
        ["2:1:2-9:1/2", "2:2:2-9:1/2", "2:3:2-9:1/2", "2:4:2-9:1/2"],
        "{text}"
    );
}

#[test]
fn ten_thousand_bars_in_one_segment_are_one_run_and_the_whole_timeline_is_not_walked() {
    // Division 2 is unavailable in every bar from bar 2 on. A grid over 10,000 bars
    // is four entries (one for each span); a count over the whole timeline (bar 1
    // is 8 frames and 1,009,999 bars are 4 frames each: 4,040,004 frames) is four
    // entries reaching bar 1,010,000, with 8 ticks in bar 1.
    let entries = [four_hz_entry(2, "240")];
    let grid = four_hz(
        "grid",
        &entries,
        r#""startBar":2,"barCount":10000,"divisions":[2]"#,
    );
    assert_eq!(
        listed(&grid),
        [
            "2:1:2-10001:1/2",
            "2:2:2-10001:1/2",
            "2:3:2-10001:1/2",
            "2:4:2-10001:1/2"
        ],
        "{grid}"
    );
    let started = Instant::now();
    let counted = four_hz("count", &entries, &window("0", "4040004", 2));
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert!(counted.contains(r#""count":"8""#), "{counted}");
    assert_eq!(
        listed(&counted),
        [
            "2:1:2-1010000:1/2",
            "2:2:2-1010000:1/2",
            "2:3:2-1010000:1/2",
            "2:4:2-1010000:1/2"
        ],
        "{counted}"
    );
}

#[test]
fn a_changes_request_with_no_unavailable_division_lists_nothing() {
    let text = four_hz("window", &[four_hz_entry(2, "240")], &window("0", "8", 1));
    assert!(text.contains(r#""kind":"window-result""#), "{text}");
    assert!(listed(&text).is_empty(), "{text}");
}

// The cap's own timeline (the one `maps.rs` uses): 1 Hz, 32/32 at 20 BPM in
// quarters is a bar of 12 frames, so the lowest start is bar -999 at frame
// -12,000; bars 1 to 7 hold 10,000 entries for 50 divisions and bar 8 one more.
const CAP: &str = r#""tempo":{"value":"20","note":"quarter"},"meter":{"numerator":32,"denominator":32},"beatGrouping":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"sampleRate":1"#;

fn cap_entries() -> Vec<String> {
    vec![
        entry(2, "24", 32),
        entry(3, "30", 32),
        entry(4, "40", 32),
        entry(5, "48", 32),
        entry(6, "60", 32),
        entry(7, "15", 8),
        entry(8, "0.151", 1),
    ]
}

fn fifty(first: &str, end: &str) -> String {
    let all: Vec<String> = (1..=50).map(|division| division.to_string()).collect();
    format!(
        r#""window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":[{}]"#,
        all.join(",")
    )
}

fn cap_answer(operation: &str, first: &str, end: &str) -> String {
    answer(&request(
        operation,
        CAP,
        &changes(&cap_entries()),
        &fifty(first, end),
    ))
}

#[test]
fn the_floor_is_refused_before_the_cap_for_window_and_count() {
    for operation in ["window", "count"] {
        let refused = cap_answer(operation, "-12001", "50");
        assert!(
            refused.contains(r#""name":"pre-roll-bars""#)
                && refused.contains(r#""field":"window.firstFrame""#),
            "{operation}: {refused}"
        );
        // One frame higher the floor is met and the cap decides.
        let capped = cap_answer(operation, "-12000", "50");
        assert!(
            capped.contains(r#""name":"unavailable-entries""#),
            "{operation}: {capped}"
        );
    }
}

#[test]
fn the_endpoint_is_refused_before_the_cap_for_a_window() {
    // L = 7,574,954,899/151 frames: the last end by time is 50,165,265.
    let refused = cap_answer("window", "0", "50165266");
    assert!(
        refused.contains(r#""name":"bar-number""#)
            && refused.contains(r#""field":"window.endFrameExclusive""#),
        "{refused}"
    );
}
