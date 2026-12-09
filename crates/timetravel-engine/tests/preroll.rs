//! Contract 0.6: pre-roll and signed positions, through the decoded entry
//! (`answer_any_encoded`), the one the command line tool and the bridge call.
//!
//! Written before the behaviour (the red state): every request that names
//! `"0.6"` is refused on the 0.5 build as an unsupported version, and the
//! requests that name 0.3 to 0.5 pin the refusals that must not change.
//!
//! Timelines. `TA`: 120 quarter-note BPM, 4/4 as 1+1+1+1, 48 kHz (a beat is
//! 24,000 frames, a bar 96,000). `TT`: 40 BPM, 4/4, 1 Hz (a beat is 1.5 frames, a
//! bar 6 frames, so the beats of bar 0 start at -6, -4.5, -3 and -1.5).

use timetravel_contract::encode_answer_outcome;
use timetravel_engine::api::answer_any_encoded;

const TA: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const TT: &str = r#""tempo":{"value":"40","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1"#;
const ORIGIN: &str = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#;

fn answer(request: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(request.as_bytes()))
}

fn request(version: &str, operation: &str, timeline: &str, members: &str) -> String {
    let operation = if operation.is_empty() {
        String::new()
    } else {
        format!(r#""operation":"{operation}","#)
    };
    format!(r#"{{"version":"{version}",{operation}{timeline},{members}}}"#)
}

fn coordinate(bar: i64, span: u32, numerator: u32, denominator: u32) -> String {
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
    )
}

fn coordinate_json(bar: i64, span: u32, numerator: u32, denominator: u32) -> String {
    format!(
        r#""coordinate":{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
    )
}

fn count_of(text: &str) -> String {
    let start = text
        .find(r#""count":""#)
        .unwrap_or_else(|| panic!("no count in {text}"))
        + r#""count":""#.len();
    let end = text[start..].find('"').expect("a closing quote") + start;
    text[start..end].to_owned()
}

// ---- the version -------------------------------------------------------------------------

#[test]
fn preroll_0_6_is_supported_and_a_ratio_tempo_is_still_valid_there() {
    let grid = request(
        "0.6",
        "",
        r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
        r#""startBar":1,"barCount":1,"divisions":[]"#,
    );
    let text = answer(&grid);
    assert!(
        text.starts_with(r#"{"kind":"grid-result","version":"0.6""#),
        "{text}"
    );
}

// ---- coordinates before bar 1 -------------------------------------------------------------

#[test]
fn preroll_a_coordinate_before_bar_1_resolves_to_a_negative_frame() {
    let text = answer(&request(
        "0.6",
        "resolve",
        TA,
        &format!(
            r#""points":[{}],"frameRounding":"nearest""#,
            coordinate(0, 4, 0, 1)
        ),
    ));
    let expected = r#"{"coordinate":{"bar":0,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"-24000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"-1","denominator":"2"},"frames":["-24000"],"nearestFrame":"-24000""#;
    assert!(text.contains(expected), "{text}");
}

#[test]
fn preroll_a_negative_fractional_frame_is_the_floor_plus_a_remainder() {
    // One seventh of a beat before bar 1 beat 1 is -24000/7 = -3428 4/7 frames:
    // frame -3429, remainder 3/7, nearest frame -3429.
    let text = answer(&request(
        "0.6",
        "resolve",
        TA,
        &format!(
            r#""points":[{}],"frameRounding":"nearest""#,
            coordinate(0, 4, 6, 7)
        ),
    ));
    assert!(
        text.contains(
            r#""time":{"frame":"-3429","remainder":{"numerator":"3","denominator":"7"}},"elapsedSeconds":{"numerator":"-1","denominator":"14"},"frames":["-3429","-3428"],"nearestFrame":"-3429""#
        ),
        "{text}"
    );
}

#[test]
fn preroll_bars_0_and_below_are_laid_out_like_every_other_bar() {
    // Bar -1 starts at -192,000 frames, bar 0 at -96,000, bar 1 at 0.
    for (bar, frame) in [(-1_i64, "-192000"), (0, "-96000"), (1, "0")] {
        let text = answer(&request(
            "0.6",
            "resolve",
            TA,
            &format!(r#""points":[{}]"#, coordinate(bar, 1, 0, 1)),
        ));
        assert!(
            text.contains(&format!(r#""time":{{"frame":"{frame}""#)),
            "{bar}: {text}"
        );
    }
}

// ---- times before bar 1 -------------------------------------------------------------------

#[test]
fn preroll_a_negative_frame_locates_to_bar_0() {
    let text = answer(&request(
        "0.6",
        "locate",
        TA,
        r#""times":[{"frame":"-24000"}]"#,
    ));
    assert!(
        text.contains(&format!(
            r#""point":{{{},"time":{{"frame":"-24000""#,
            coordinate_json(0, 4, 0, 1)
        )),
        "{text}"
    );
}

#[test]
fn preroll_negative_seconds_locate_to_the_same_coordinate_as_the_equal_frame() {
    let text = answer(&request(
        "0.6",
        "locate",
        TA,
        r#""times":[{"seconds":{"numerator":"-1","denominator":"2"}}]"#,
    ));
    assert!(text.contains(&coordinate_json(0, 4, 0, 1)), "{text}");
    assert!(
        text.contains(r#""elapsedSeconds":{"numerator":"-1","denominator":"2"}"#),
        "{text}"
    );
}

#[test]
fn preroll_a_negative_time_is_reexpressed_at_another_rate() {
    // -24,000 frames at 48 kHz is -0.5 s: -22,050 frames at 44.1 kHz.
    let text = answer(&request(
        "0.6",
        "reexpress",
        TA,
        r#""points":[{"frame":"-24000"}],"sampleRates":[44100]"#,
    ));
    assert!(text.contains(r#""frame":"-22050""#), "{text}");
    assert!(
        text.contains(r#""elapsedSeconds":{"numerator":"-1","denominator":"2"}"#),
        "{text}"
    );
}

// ---- offset and unphase reach before bar 1 --------------------------------------------------

#[test]
fn preroll_an_offset_of_one_beat_before_bar_1_beat_1_is_bar_0_beat_4() {
    for (amount, unit) in [("-1", "spans"), ("-24000", "frames")] {
        let text = answer(&request(
            "0.6",
            "offset",
            TA,
            &format!(
                r#""items":[{{"from":{ORIGIN},"by":{{"amount":{{"numerator":"{amount}","denominator":"1"}},"unit":"{unit}"}}}}]"#
            ),
        ));
        assert!(
            text.contains(&coordinate_json(0, 4, 0, 1)),
            "{unit}: {text}"
        );
    }
}

#[test]
fn preroll_an_unphase_position_before_the_origin_is_answered() {
    let text = answer(&request(
        "0.6",
        "unphase",
        TA,
        r#""cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"items":[{"cycle":"-1","phase":{"numerator":"1","denominator":"2"}}]"#,
    ));
    // -1 cycle and a half of a bar: -0.5 bar = -48,000 frames = bar 0 span 3.
    assert!(text.contains(&coordinate_json(0, 3, 0, 1)), "{text}");
}

#[test]
fn preroll_before_origin_is_still_raised_at_0_3_to_0_5_and_never_at_0_6() {
    let members = format!(
        r#""items":[{{"from":{ORIGIN},"by":{{"amount":{{"numerator":"-1","denominator":"1"}},"unit":"frames"}}}}]"#
    );
    for version in ["0.3", "0.4", "0.5"] {
        let text = answer(&request(version, "offset", TA, &members));
        assert!(
            text.contains(r#""rule":"before-origin""#)
                && text.contains(&format!(r#""version":"{version}""#))
                && text.contains(r#""field":"items[0].by""#),
            "{version}: {text}"
        );
    }
    let text = answer(&request("0.6", "offset", TA, &members));
    assert!(!text.contains("before-origin"), "{text}");
    assert!(
        text.starts_with(r#"{"kind":"offset-result","version":"0.6""#),
        "{text}"
    );
}

// ---- the grid and the windows --------------------------------------------------------------

#[test]
fn preroll_a_grid_may_start_at_bar_0() {
    let text = answer(&request(
        "0.6",
        "",
        TA,
        r#""startBar":0,"barCount":2,"divisions":[1]"#,
    ));
    assert!(
        text.contains(r#""range":{"startBar":0,"barCount":2,"firstFrame":"-96000","endFrameExclusive":"96000""#),
        "{text}"
    );
    assert!(text.contains(&coordinate_json(0, 1, 0, 1)), "{text}");
}

#[test]
fn preroll_a_window_across_zero_holds_the_ticks_of_both_sides_and_tiles() {
    // Half beats are 12,000 frames apart: [-48,000, 48,000) holds eight ticks.
    let whole = answer(&request(
        "0.6",
        "count",
        TA,
        r#""window":{"firstFrame":"-48000","endFrameExclusive":"48000"},"divisions":[2]"#,
    ));
    assert_eq!(count_of(&whole), "8", "{whole}");
    let window = answer(&request(
        "0.6",
        "window",
        TA,
        r#""window":{"firstFrame":"-48000","endFrameExclusive":"48000"},"divisions":[2]"#,
    ));
    for expected in [
        coordinate_json(0, 3, 0, 1),
        coordinate_json(0, 3, 1, 2),
        coordinate_json(0, 4, 0, 1),
        coordinate_json(0, 4, 1, 2),
        coordinate_json(1, 1, 0, 1),
        coordinate_json(1, 1, 1, 2),
        coordinate_json(1, 2, 0, 1),
        coordinate_json(1, 2, 1, 2),
    ] {
        assert!(window.contains(&expected), "{expected} in {window}");
    }
    let first = answer(&request(
        "0.6",
        "count",
        TA,
        r#""window":{"firstFrame":"-48000","endFrameExclusive":"0"},"divisions":[2]"#,
    ));
    let second = answer(&request(
        "0.6",
        "count",
        TA,
        r#""window":{"firstFrame":"0","endFrameExclusive":"48000"},"divisions":[2]"#,
    ));
    assert_eq!(
        (count_of(&first), count_of(&second)),
        ("4".to_owned(), "4".to_owned())
    );
}

// ---- the half-frame tie: an exact half goes to the later frame --------------------------------

#[test]
fn preroll_nearest_sends_an_exact_half_to_the_greater_frame_below_zero_too() {
    // (frame, remainder 1/2) -> nearest frame: -1 1/2 -> 0 (the direct -0.5 case),
    // -2 1/2 -> -1 (-1.5), 0 1/2 -> 1 (+0.5), and every whole frame the same way.
    for (frame, nearest) in [
        (-1_i64, 0_i64),
        (-2, -1),
        (0, 1),
        (-6, -5),
        (5, 6),
        (-1000, -999),
    ] {
        let text = answer(&request(
            "0.6",
            "reexpress",
            TA,
            &format!(
                r#""points":[{{"frame":"{frame}","remainder":{{"numerator":"1","denominator":"2"}}}}],"sampleRates":[48000],"frameRounding":"nearest""#
            ),
        ));
        assert!(
            text.contains(&format!(r#""nearestFrame":"{nearest}""#)),
            "frame {frame} + 1/2: {text}"
        );
    }
}

#[test]
fn preroll_a_tick_at_minus_1_5_frames_is_in_one_window_by_time_and_another_by_nearest_frame() {
    // 40 BPM at 1 Hz, division 1: the tick at -1.5 frames (bar 0, span 4) is frame -2
    // with remainder 1/2, and its nearest frame is -1.
    let count = |first: i32, end: i32, assign: &str| {
        let text = answer(&request(
            "0.6",
            "count",
            TT,
            &format!(
                r#""window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":[1],"assign":"{assign}""#
            ),
        ));
        count_of(&text)
    };
    assert_eq!(count(-2, -1, "time"), "1");
    assert_eq!(count(-1, 0, "time"), "0");
    assert_eq!(count(-1, 0, "nearest-frame"), "1");
    assert_eq!(count(-2, -1, "nearest-frame"), "0");
    // The ticks are every 1.5 frames: -6, -4.5, -3, -1.5, 0, 1.5, 3. By time they
    // fall in the windows of frames -6, -5, -3, -2, 0, 1 and 3; by nearest frame (the
    // floor of the time plus one half) in those of -6, -4, -3, -1, 0, 2 and 3.
    for first in -6..=3 {
        for (assign, frames) in [
            ("time", [-6, -5, -3, -2, 0, 1, 3]),
            ("nearest-frame", [-6, -4, -3, -1, 0, 2, 3]),
        ] {
            let expected = if frames.contains(&first) { "1" } else { "0" };
            assert_eq!(
                count(first, first + 1, assign),
                expected,
                "[{first}, {}) {assign}",
                first + 1
            );
        }
    }
    let window = answer(&request(
        "0.6",
        "window",
        TT,
        r#""window":{"firstFrame":"-2","endFrameExclusive":"-1"},"divisions":[1],"assign":"time""#,
    ));
    assert!(window.contains(&coordinate_json(0, 4, 0, 1)), "{window}");
    assert!(
        window.contains(r#""time":{"frame":"-2","remainder":{"numerator":"1","denominator":"2"}}"#),
        "{window}"
    );
}

// ---- the pre-roll limit: 1,000 bars before bar 1 -------------------------------------------------

#[test]
fn preroll_bar_minus_999_is_the_lowest_bar_and_minus_1000_is_refused() {
    let lowest = answer(&request(
        "0.6",
        "resolve",
        TA,
        &format!(r#""points":[{}]"#, coordinate(-999, 1, 0, 1)),
    ));
    assert!(lowest.contains(r#""frame":"-96000000""#), "{lowest}");
    let below = answer(&request(
        "0.6",
        "resolve",
        TA,
        &format!(r#""points":[{}]"#, coordinate(-1000, 1, 0, 1)),
    ));
    assert!(
        below.contains(r#""code":"limit-exceeded""#)
            && below.contains(r#""field":"points[0].bar""#)
            && below.contains(r#""limit":{"name":"pre-roll-bars","value":"1000"}"#),
        "{below}"
    );
}

#[test]
fn preroll_a_time_below_the_start_of_bar_minus_999_is_refused_at_its_item() {
    let ok = answer(&request(
        "0.6",
        "locate",
        TA,
        r#""times":[{"frame":"-96000000"}]"#,
    ));
    assert!(ok.contains(&coordinate_json(-999, 1, 0, 1)), "{ok}");
    let refused = answer(&request(
        "0.6",
        "locate",
        TA,
        r#""times":[{"frame":"-96000001"}]"#,
    ));
    assert!(
        refused.contains(r#""code":"limit-exceeded""#)
            && refused.contains(r#""field":"times[0]""#)
            && refused.contains(r#""limit":{"name":"pre-roll-bars","value":"1000"}"#),
        "{refused}"
    );
}

#[test]
fn preroll_the_grid_start_bar_and_the_window_start_have_the_same_floor() {
    let ok = answer(&request(
        "0.6",
        "",
        TA,
        r#""startBar":-999,"barCount":1,"divisions":[]"#,
    ));
    assert!(ok.starts_with(r#"{"kind":"grid-result""#), "{ok}");
    let refused = answer(&request(
        "0.6",
        "",
        TA,
        r#""startBar":-1000,"barCount":1,"divisions":[]"#,
    ));
    assert!(
        refused.contains(r#""field":"startBar""#)
            && refused.contains(r#""limit":{"name":"pre-roll-bars","value":"1000"}"#),
        "{refused}"
    );
    // At 40 BPM and 1 Hz a bar is 6 frames: the floor is -6,000.
    let window_ok = answer(&request(
        "0.6",
        "count",
        TT,
        r#""window":{"firstFrame":"-6000","endFrameExclusive":"-5990"},"divisions":[1]"#,
    ));
    assert!(
        window_ok.starts_with(r#"{"kind":"count-result""#),
        "{window_ok}"
    );
    let window_refused = answer(&request(
        "0.6",
        "count",
        TT,
        r#""window":{"firstFrame":"-6001","endFrameExclusive":"-5990"},"divisions":[1]"#,
    ));
    assert!(
        window_refused.contains(r#""field":"window.firstFrame""#)
            && window_refused.contains(r#""limit":{"name":"pre-roll-bars","value":"1000"}"#),
        "{window_refused}"
    );
}

#[test]
fn preroll_the_largest_magnitudes_stay_under_the_exact_bound() {
    // The corner of the 0.5 search: 1/9,999,999 a minute, thirty-second notes, 32/1,
    // 1 MHz, the end of bar 1,010,000 is about 6.2054e23 frames; the pre-roll floor
    // (1,000 bars) is far smaller and both are answered, not refused.
    let timeline = r#""tempo":{"value":"1/9999999","note":"thirty-second"},"meter":{"numerator":32,"denominator":1},"beatGrouping":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"sampleRate":1000000"#;
    let high = answer(&request(
        "0.6",
        "resolve",
        timeline,
        &format!(r#""points":[{}]"#, coordinate(1_010_000, 32, 31, 32)),
    ));
    assert!(high.starts_with(r#"{"kind":"resolve-result""#), "{high}");
    let low = answer(&request(
        "0.6",
        "resolve",
        timeline,
        &format!(r#""points":[{}]"#, coordinate(-999, 1, 0, 1)),
    ));
    assert!(low.starts_with(r#"{"kind":"resolve-result""#), "{low}");
    assert!(low.contains(r#""frame":"-"#), "{low}");
}

// ---- spelling and gating -------------------------------------------------------------------

#[test]
fn preroll_a_signed_text_is_canonical_at_0_6() {
    for frame in ["-0", "+1", "01", "-01", "- 1"] {
        let text = answer(&request(
            "0.6",
            "locate",
            TA,
            &format!(r#""times":[{{"frame":"{frame}"}}]"#),
        ));
        assert!(
            text.contains(r#""rule":"decimal-text""#)
                && text.contains(r#""field":"times[0].frame""#),
            "{frame}: {text}"
        );
    }
    // A remainder stays unsigned: a negative one is refused at 0.6 as well.
    let text = answer(&request(
        "0.6",
        "reexpress",
        TA,
        r#""points":[{"frame":"5","remainder":{"numerator":"-1","denominator":"2"}}],"sampleRates":[44100]"#,
    ));
    assert!(text.contains(r#""rule":"decimal-text""#), "{text}");
}

#[test]
fn preroll_requests_that_name_0_1_to_0_5_keep_refusing_zero_negative_and_signed_positions() {
    for version in ["0.2", "0.3", "0.4", "0.5"] {
        let bar_0 = answer(&request(
            version,
            "resolve",
            TA,
            &format!(r#""points":[{}]"#, coordinate(0, 1, 0, 1)),
        ));
        assert!(
            bar_0.contains(r#""rule":"positive-whole-number""#)
                && bar_0.contains(&format!(r#""version":"{version}""#)),
            "{version}: {bar_0}"
        );
    }
    for version in ["0.3", "0.4", "0.5"] {
        let frame = answer(&request(
            version,
            "locate",
            TA,
            r#""times":[{"frame":"-1"}]"#,
        ));
        assert!(
            frame.contains(r#""rule":"decimal-text""#)
                && frame.contains(r#""field":"times[0].frame""#)
                && frame.contains(&format!(r#""version":"{version}""#)),
            "{version}: {frame}"
        );
    }
    for version in ["0.4", "0.5"] {
        let window = answer(&request(
            version,
            "window",
            TA,
            r#""window":{"firstFrame":"-1","endFrameExclusive":"10"}"#,
        ));
        assert!(
            window.contains(r#""rule":"decimal-text""#)
                && window.contains(r#""field":"window.firstFrame""#),
            "{version}: {window}"
        );
    }
    let grid = answer(&request(
        "0.5",
        "",
        TA,
        r#""startBar":0,"barCount":1,"divisions":[]"#,
    ));
    assert!(grid.contains(r#""rule":"positive-whole-number""#), "{grid}");
}
