//! Contract 0.8, `pulses` and `pulse-count`: the acceptance cases of the approved
//! design (PT1 to PT13, PX1, PX2, CL1 to CL5, CU1 to CU6, PC1 to PC3, the count
//! part of PV25, and GV1 to GV3), asked through the wire only
//! (`answer_any_encoded`, the entry the command line tool and the bridge call).
//!
//! Written before the behaviour (commit C1, the red state). On the 0.7 build
//! every request that names `"0.8"` is refused as an unsupported version, so the
//! tests fail at run time for that reason and compile today.
//!
//! Every expected number is a literal. The pulse tables were printed by the
//! independent exact model `pulse_oracle.py` of the design (Python fractions, no
//! code shared with the engine); the boundary pulses of CL and CU were worked out
//! apart with exact fractions from the definition. Nothing here is computed with
//! the code under test.
//!
//! A pulse is one row: `cycle`, the frame and the remainder (numerator,
//! denominator) of its exact time, the coordinate (bar, span, fraction numerator,
//! fraction denominator), `elapsedSeconds` (numerator, denominator), the `frames`
//! list and, where the answer carries one, the nearest frame (`""` when absent).
//! The answer text of a case is compared byte for byte with the text the design
//! gives (section 3), so the order of the members is part of the check.

use timetravel_contract::{ContractError, encode_answer};
use timetravel_engine::api::answer_any_encoded;

type P = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    u32,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
);

// ---------------------------------------------------------------------------
// Timelines, anchors and the case record
// ---------------------------------------------------------------------------

/// 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz: a bar is 96,000 frames.
const TL_PLAIN: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
/// PT2, PT3: from bar 3, 90 BPM 7/8 grouped 2+2+3.
const TL_TEMPO: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
/// PT4, PT5, PT9, PT11: from bar 3, the same 120 BPM in 7/8 grouped 2+2+3.
const TL_METER: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
/// PT10: the PT2 map with one more change, 60 BPM 7/8 from bar 4.
const TL_EDIT: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]},{"at":{"bar":4},"tempo":{"value":"60","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
/// PT12: the change is at bar 2, so the anchor is on the join.
const TL_PREROLL_CHANGE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":2},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
/// PT13: a ratio tempo, then 267/2 BPM in 7/8 grouped 2+2+3 from bar 3.
const TL_RATIO: &str = r#""tempo":{"value":"400/3","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"267/2","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3]}]"#;
/// PT8: 140 BPM 4/4 grouped 2+2, then 90 BPM 7/8 grouped 3+2+2 from bar 3.
const TL_B: &str = r#""tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000,"changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}]"#;
/// PT8b: 140 BPM 4/4 grouped 2+2 alone (a whole note is 82,285 5/7 frames).
const TL_B_PLAIN: &str = r#""tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000"#;
/// PV25: the four coprime 12-digit tempos of the 0.7 fixtures, one a bar.
const TL_COPRIME: &str = r#""tempo":{"value":"999999999989/1","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"changes":[{"at":{"bar":2},"tempo":{"value":"999999999961/1","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1]},{"at":{"bar":3},"tempo":{"value":"999999999959/1","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1]},{"at":{"bar":4},"tempo":{"value":"999999999937/1","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1]}]"#;

const A_BAR1: &str =
    r#"{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const A_BAR2: &str =
    r#"{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"0","denominator":"1"}}}"#;
const A_FRAME0: &str = r#"{"frame":"0"}"#;

/// One acceptance case: the request it asks and the pulses the answer holds.
struct Case<'a> {
    timeline: &'a str,
    unit: &'a str,
    amount: (&'a str, &'a str),
    /// The JSON of `anchor`, or `""` to leave the member out (bar 1, span 1, 0).
    anchor: &'a str,
    /// `firstFrame`, `endFrameExclusive` and the expected `frameCount`.
    window: (&'a str, &'a str, &'a str),
    /// `time` or `nearest-frame`; `time` is left out of the request.
    assign: &'a str,
    /// Whether the `pulses` request also says `frameRounding: "nearest"`.
    rounding: bool,
    pulses: &'a [P],
}

fn request(operation: &str, case: &Case) -> String {
    let timeline = case.timeline;
    let unit = case.unit;
    let (numerator, denominator) = case.amount;
    let (first, end, _) = case.window;
    let anchor = if case.anchor.is_empty() {
        String::new()
    } else {
        format!(r#","anchor":{}"#, case.anchor)
    };
    let assign = if case.assign == "time" {
        ""
    } else {
        r#","assign":"nearest-frame""#
    };
    let rounding = if operation == "pulses" && case.rounding {
        r#","frameRounding":"nearest""#
    } else {
        ""
    };
    format!(
        r#"{{"version":"0.8","operation":"{operation}",{timeline},"cycleLength":{{"amount":{{"numerator":"{numerator}","denominator":"{denominator}"}},"unit":"{unit}"}}{anchor},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}}{assign}{rounding}}}"#
    )
}

fn window_json(first: &str, end: &str, frame_count: &str) -> String {
    format!(
        r#"{{"firstFrame":"{first}","endFrameExclusive":"{end}","frameCount":"{frame_count}"}}"#
    )
}

fn position_json(pulse: &P) -> String {
    let (cycle, frame, rn, rd, bar, span, fnum, fden, sn, sd, frames, nearest) = *pulse;
    let frames = frames
        .iter()
        .map(|frame| format!("\"{frame}\""))
        .collect::<Vec<_>>()
        .join(",");
    let nearest = if nearest.is_empty() {
        String::new()
    } else {
        format!(r#","nearestFrame":"{nearest}""#)
    };
    format!(
        r#"{{"coordinate":{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{fnum}","denominator":"{fden}"}}}},"time":{{"frame":"{frame}","remainder":{{"numerator":"{rn}","denominator":"{rd}"}}}},"elapsedSeconds":{{"numerator":"{sn}","denominator":"{sd}"}},"frames":[{frames}]{nearest},"cycle":"{cycle}"}}"#
    )
}

fn expected_pulses(case: &Case) -> String {
    let (first, end, frame_count) = case.window;
    let positions = case
        .pulses
        .iter()
        .map(position_json)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        r#"{{"kind":"pulses-result","version":"0.8","window":{},"positions":[{positions}]}}"#,
        window_json(first, end, frame_count)
    )
}

fn expected_count(case: &Case) -> String {
    let (first, end, frame_count) = case.window;
    format!(
        r#"{{"kind":"pulse-count-result","version":"0.8","window":{},"count":"{}"}}"#,
        window_json(first, end, frame_count),
        case.pulses.len()
    )
}

fn brief(error: &ContractError) -> String {
    format!(
        "{} {} {}",
        error.code.as_str(),
        error.field.as_deref().unwrap_or("-"),
        error
            .rule
            .clone()
            .or_else(|| error.limit.as_ref().map(|limit| limit.name.clone()))
            .unwrap_or_else(|| "-".to_owned())
    )
}

fn ask(text: &str) -> Result<String, ContractError> {
    answer_any_encoded(text.as_bytes()).map(|answer| encode_answer(&answer))
}

fn answer(text: &str) -> String {
    match ask(text) {
        Ok(answer) => answer,
        Err(error) => panic!("{text}\n-> an error: {} {}", brief(&error), error.message),
    }
}

fn refused(text: &str) -> ContractError {
    match ask(text) {
        Err(error) => error,
        Ok(answer) => panic!("{text}\n-> an answer: {answer}"),
    }
}

/// The case as `pulses`, byte for byte, and as `pulse-count`: the count is the
/// number of positions and the window is the same.
fn check(case: &Case) {
    let pulses = request("pulses", case);
    assert_eq!(answer(&pulses), expected_pulses(case), "{pulses}");
    let count = request("pulse-count", case);
    assert_eq!(answer(&count), expected_count(case), "{count}");
}

// ---------------------------------------------------------------------------
// The pulse tables (printed by pulse_oracle.py)
// ---------------------------------------------------------------------------

#[rustfmt::skip]
const PT1: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "216000", "0", "1", 3, 2, "0", "1", "9", "2", &["216000"], ""),
    ("7", "252000", "0", "1", 3, 3, "1", "2", "21", "4", &["252000"], ""),
];
#[rustfmt::skip]
const PT2: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "224000", "0", "1", 3, 2, "0", "1", "14", "3", &["224000"], ""),
    ("7", "272000", "0", "1", 3, 3, "1", "3", "17", "3", &["272000"], ""),
    ("8", "320000", "0", "1", 4, 1, "1", "2", "20", "3", &["320000"], ""),
];
#[rustfmt::skip]
const PT3: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "216000", "0", "1", 3, 1, "3", "4", "9", "2", &["216000"], ""),
    ("7", "252000", "0", "1", 3, 2, "7", "8", "21", "4", &["252000"], ""),
    ("8", "288000", "0", "1", 3, 3, "2", "3", "6", "1", &["288000"], ""),
    ("9", "324000", "0", "1", 4, 1, "5", "8", "27", "4", &["324000"], ""),
];
#[rustfmt::skip]
const PT4: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "216000", "0", "1", 3, 2, "0", "1", "9", "2", &["216000"], ""),
    ("7", "252000", "0", "1", 3, 3, "1", "3", "21", "4", &["252000"], ""),
    ("8", "288000", "0", "1", 4, 1, "1", "2", "6", "1", &["288000"], ""),
];
#[rustfmt::skip]
const PT5: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "48000", "0", "1", 1, 3, "0", "1", "1", "1", &["48000"], ""),
    ("2", "96000", "0", "1", 2, 1, "0", "1", "2", "1", &["96000"], ""),
    ("3", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("4", "192000", "0", "1", 3, 1, "0", "1", "4", "1", &["192000"], ""),
    ("5", "234000", "0", "1", 3, 2, "3", "4", "39", "8", &["234000"], ""),
    ("6", "276000", "0", "1", 4, 1, "0", "1", "23", "4", &["276000"], ""),
];
#[rustfmt::skip]
const PT6: &[P] = &[
    ("-2", "-72000", "0", "1", 0, 2, "0", "1", "-3", "2", &["-72000"], ""),
    ("-1", "-36000", "0", "1", 0, 3, "1", "2", "-3", "4", &["-36000"], ""),
];
#[rustfmt::skip]
const PT7: &[P] = &[
    ("-5", "-84000", "0", "1", 0, 1, "1", "2", "-7", "4", &["-84000"], ""),
    ("-4", "-48000", "0", "1", 0, 3, "0", "1", "-1", "1", &["-48000"], ""),
    ("-3", "-12000", "0", "1", 0, 4, "1", "2", "-1", "4", &["-12000"], ""),
    ("-2", "24000", "0", "1", 1, 2, "0", "1", "1", "2", &["24000"], ""),
    ("-1", "60000", "0", "1", 1, 3, "1", "2", "5", "4", &["60000"], ""),
    ("0", "96000", "0", "1", 2, 1, "0", "1", "2", "1", &["96000"], ""),
];
#[rustfmt::skip]
const PT8: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "30857", "1", "7", 1, 1, "3", "4", "9", "14", &["30857", "30858"], ""),
    ("2", "61714", "2", "7", 1, 2, "1", "2", "9", "7", &["61714", "61715"], ""),
    ("3", "92571", "3", "7", 2, 1, "1", "4", "27", "14", &["92571", "92572"], ""),
    ("4", "123428", "4", "7", 2, 2, "0", "1", "18", "7", &["123428", "123429"], ""),
    ("5", "154285", "5", "7", 2, 2, "3", "4", "45", "14", &["154285", "154286"], ""),
    ("6", "196571", "3", "7", 3, 1, "2", "3", "86", "21", &["196571", "196572"], ""),
    ("7", "244571", "3", "7", 3, 3, "0", "1", "107", "21", &["244571", "244572"], ""),
    ("8", "292571", "3", "7", 4, 1, "1", "3", "128", "21", &["292571", "292572"], ""),
];
#[rustfmt::skip]
const PT9: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("2", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("3", "216000", "0", "1", 3, 2, "0", "1", "9", "2", &["216000"], ""),
];
#[rustfmt::skip]
const PT10_BEFORE: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "224000", "0", "1", 3, 2, "0", "1", "14", "3", &["224000"], ""),
    ("7", "272000", "0", "1", 3, 3, "1", "3", "17", "3", &["272000"], ""),
    ("8", "320000", "0", "1", 4, 1, "1", "2", "20", "3", &["320000"], ""),
    ("9", "368000", "0", "1", 4, 3, "0", "1", "23", "3", &["368000"], ""),
    ("10", "416000", "0", "1", 5, 1, "0", "1", "26", "3", &["416000"], ""),
];
#[rustfmt::skip]
const PT10_AFTER: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "36000", "0", "1", 1, 2, "1", "2", "3", "4", &["36000"], ""),
    ("2", "72000", "0", "1", 1, 4, "0", "1", "3", "2", &["72000"], ""),
    ("3", "108000", "0", "1", 2, 1, "1", "2", "9", "4", &["108000"], ""),
    ("4", "144000", "0", "1", 2, 3, "0", "1", "3", "1", &["144000"], ""),
    ("5", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("6", "224000", "0", "1", 3, 2, "0", "1", "14", "3", &["224000"], ""),
    ("7", "272000", "0", "1", 3, 3, "1", "3", "17", "3", &["272000"], ""),
    ("8", "328000", "0", "1", 4, 1, "1", "2", "41", "6", &["328000"], ""),
    ("9", "400000", "0", "1", 4, 3, "0", "1", "25", "3", &["400000"], ""),
    ("10", "472000", "0", "1", 5, 1, "0", "1", "59", "6", &["472000"], ""),
];
#[rustfmt::skip]
const PT11: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "60000", "0", "1", 1, 3, "1", "2", "5", "4", &["60000"], ""),
    ("2", "120000", "0", "1", 2, 2, "0", "1", "5", "2", &["120000"], ""),
    ("3", "180000", "0", "1", 2, 4, "1", "2", "15", "4", &["180000"], ""),
    ("4", "240000", "0", "1", 3, 3, "0", "1", "5", "1", &["240000"], ""),
    ("5", "312000", "0", "1", 4, 2, "1", "2", "13", "2", &["312000"], ""),
];
#[rustfmt::skip]
const PT12: &[P] = &[
    ("-5", "-84000", "0", "1", 0, 1, "1", "2", "-7", "4", &["-84000"], ""),
    ("-4", "-48000", "0", "1", 0, 3, "0", "1", "-1", "1", &["-48000"], ""),
    ("-3", "-12000", "0", "1", 0, 4, "1", "2", "-1", "4", &["-12000"], ""),
    ("-2", "24000", "0", "1", 1, 2, "0", "1", "1", "2", &["24000"], ""),
    ("-1", "60000", "0", "1", 1, 3, "1", "2", "5", "4", &["60000"], ""),
    ("0", "96000", "0", "1", 2, 1, "0", "1", "2", "1", &["96000"], ""),
    ("1", "144000", "0", "1", 2, 2, "1", "2", "3", "1", &["144000"], ""),
    ("2", "192000", "0", "1", 2, 3, "2", "3", "4", "1", &["192000"], ""),
];
#[rustfmt::skip]
const PT13: &[P] = &[
    ("-2", "-64800", "0", "1", 0, 2, "0", "1", "-27", "20", &["-64800"], ""),
    ("-1", "-32400", "0", "1", 0, 3, "1", "2", "-27", "40", &["-32400"], ""),
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "32400", "0", "1", 1, 2, "1", "2", "27", "40", &["32400"], ""),
    ("2", "64800", "0", "1", 1, 4, "0", "1", "27", "20", &["64800"], ""),
    ("3", "97200", "0", "1", 2, 1, "1", "2", "81", "40", &["97200"], ""),
    ("4", "129600", "0", "1", 2, 3, "0", "1", "27", "10", &["129600"], ""),
    ("5", "162000", "0", "1", 2, 4, "1", "2", "27", "8", &["162000"], ""),
    ("6", "194373", "3", "89", 3, 2, "0", "1", "1802", "445", &["194373", "194374"], ""),
    ("7", "226732", "52", "89", 3, 3, "1", "3", "2102", "445", &["226732", "226733"], ""),
    ("8", "259092", "12", "89", 4, 1, "1", "2", "2402", "445", &["259092", "259093"], ""),
];
#[rustfmt::skip]
const PX1: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], ""),
    ("1", "0", "1", "2", 1, 1, "1", "48000", "1", "96000", &["0", "1"], ""),
    ("2", "1", "0", "1", 1, 1, "1", "24000", "1", "48000", &["1"], ""),
    ("3", "1", "1", "2", 1, 1, "1", "16000", "1", "32000", &["1", "2"], ""),
];
/// PX1 with `frameRounding: "nearest"`: the nearest frames 0, 1, 1 and 2.
#[rustfmt::skip]
const PX1_ROUNDED: &[P] = &[
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], "0"),
    ("1", "0", "1", "2", 1, 1, "1", "48000", "1", "96000", &["0", "1"], "1"),
    ("2", "1", "0", "1", 1, 1, "1", "24000", "1", "48000", &["1"], "1"),
    ("3", "1", "1", "2", 1, 1, "1", "16000", "1", "32000", &["1", "2"], "2"),
];
#[rustfmt::skip]
const PX2: &[P] = &[
    ("-1", "-1", "1", "2", 0, 4, "47999", "48000", "-1", "96000", &["-1", "0"], "0"),
    ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], "0"),
    ("1", "0", "1", "2", 1, 1, "1", "48000", "1", "96000", &["0", "1"], "1"),
    ("2", "1", "0", "1", 1, 1, "1", "24000", "1", "48000", &["1"], "1"),
];
#[rustfmt::skip]
const PT8B_FIRST_BY_TIME: &[P] = &[
    ("4", "123428", "4", "7", 2, 2, "0", "1", "18", "7", &["123428", "123429"], ""),
];
#[rustfmt::skip]
const PT8B_SECOND_BY_TIME: &[P] = &[
    ("5", "154285", "5", "7", 2, 2, "3", "4", "45", "14", &["154285", "154286"], ""),
];
#[rustfmt::skip]
const PT8B_SECOND_BY_NEAREST: &[P] = &[
    ("4", "123428", "4", "7", 2, 2, "0", "1", "18", "7", &["123428", "123429"], "123429"),
    ("5", "154285", "5", "7", 2, 2, "3", "4", "45", "14", &["154285", "154286"], "154286"),
];
#[rustfmt::skip]
const CL1: &[P] = &[
    ("-1000", "-96000000", "0", "1", -999, 1, "0", "1", "-2000", "1", &["-96000000"], ""),
];
#[rustfmt::skip]
const CL2: &[P] = &[
    ("-1000", "-96000000", "0", "1", -999, 1, "0", "1", "-2000", "1", &["-96000000"], "-96000000"),
];
#[rustfmt::skip]
const CL3: &[P] = &[
    ("-192000000", "-96000000", "0", "1", -999, 1, "0", "1", "-2000", "1", &["-96000000"], ""),
    ("-191999999", "-96000000", "1", "2", -999, 1, "1", "48000", "-191999999", "96000", &["-96000000", "-95999999"], ""),
];
#[rustfmt::skip]
const CL4: &[P] = &[
    ("-192000000", "-96000000", "0", "1", -999, 1, "0", "1", "-2000", "1", &["-96000000"], "-96000000"),
];
#[rustfmt::skip]
const CU1: &[P] = &[
    ("1009999", "96959904000", "0", "1", 1010000, 1, "0", "1", "2019998", "1", &["96959904000"], ""),
];
#[rustfmt::skip]
const CU2: &[P] = &[
    ("1009999", "96959904000", "0", "1", 1010000, 1, "0", "1", "2019998", "1", &["96959904000"], "96959904000"),
];
#[rustfmt::skip]
const CU3: &[P] = &[
    ("193919999999", "96959999999", "1", "2", 1010000, 4, "47999", "48000", "193919999999", "96000", &["96959999999", "96960000000"], "96960000000"),
];
#[rustfmt::skip]
const CU4: &[P] = &[
    ("193919999998", "96959999999", "0", "1", 1010000, 4, "23999", "24000", "96959999999", "48000", &["96959999999"], ""),
    ("193919999999", "96959999999", "1", "2", 1010000, 4, "47999", "48000", "193919999999", "96000", &["96959999999", "96960000000"], ""),
];

// ---------------------------------------------------------------------------
// PT1 to PT13: the lattice across spans, bars, changes and the bar lines
// ---------------------------------------------------------------------------

#[test]
fn pt1_a_train_of_three_eighth_notes_in_one_tempo() {
    check(&Case {
        timeline: TL_PLAIN,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("0", "288000", "288000"),
        assign: "time",
        rounding: false,
        pulses: PT1,
    });
}

#[test]
fn pt1_the_design_text_of_the_first_four_pulses_is_the_answer_byte_for_byte() {
    // Section 3 of the design, written out in full and not built by the helpers.
    let request = r#"{"version":"0.8","operation":"pulses","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLength":{"amount":{"numerator":"3","denominator":"8"},"unit":"whole-notes"},"anchor":{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}},"window":{"firstFrame":"0","endFrameExclusive":"144000"}}"#;
    let expected = r#"{"kind":"pulses-result","version":"0.8","window":{"firstFrame":"0","endFrameExclusive":"144000","frameCount":"144000"},"positions":[{"coordinate":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"0","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"0","denominator":"1"},"frames":["0"],"cycle":"0"},{"coordinate":{"bar":1,"span":2,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"36000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"4"},"frames":["36000"],"cycle":"1"},{"coordinate":{"bar":1,"span":4,"fraction":{"numerator":"0","denominator":"1"}},"time":{"frame":"72000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"3","denominator":"2"},"frames":["72000"],"cycle":"2"},{"coordinate":{"bar":2,"span":1,"fraction":{"numerator":"1","denominator":"2"}},"time":{"frame":"108000","remainder":{"numerator":"0","denominator":"1"}},"elapsedSeconds":{"numerator":"9","denominator":"4"},"frames":["108000"],"cycle":"3"}]}"#;
    assert_eq!(answer(request), expected);
}

#[test]
fn pt1_an_omitted_anchor_is_bar_1_span_1_fraction_0() {
    let explicit = Case {
        timeline: TL_PLAIN,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("0", "288000", "288000"),
        assign: "time",
        rounding: false,
        pulses: PT1,
    };
    let omitted = Case {
        anchor: "",
        ..explicit
    };
    for operation in ["pulses", "pulse-count"] {
        assert_eq!(
            answer(&request(operation, &omitted)),
            answer(&request(operation, &explicit)),
            "{operation}"
        );
    }
    check(&omitted);
}

#[test]
fn pt1_adjacent_windows_hold_2_2_and_4_pulses_and_their_counts_add_up_to_8() {
    let window = |first: &'static str, end: &'static str, frames: &'static str, from, to| {
        check(&Case {
            timeline: TL_PLAIN,
            unit: "whole-notes",
            amount: ("3", "8"),
            anchor: A_BAR1,
            window: (first, end, frames),
            assign: "time",
            rounding: false,
            pulses: &PT1[from..to],
        });
    };
    window("0", "72000", "72000", 0, 2);
    window("72000", "144000", "72000", 2, 4);
    // The pulse at 288,000 belongs to the next window, not to this one.
    window("144000", "288000", "144000", 4, 8);
}

#[test]
fn pt2_a_tempo_change_stretches_the_step_across_the_join() {
    // Pulse 5 is at 180,000 and pulse 6 at 224,000: one step of 44,000 frames.
    check(&Case {
        timeline: TL_TEMPO,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("0", "330000", "330000"),
        assign: "time",
        rounding: false,
        pulses: PT2,
    });
}

#[test]
fn pt3_a_cycle_length_in_seconds_ignores_the_tempo_change() {
    check(&Case {
        timeline: TL_TEMPO,
        unit: "seconds",
        amount: ("3", "4"),
        anchor: A_BAR1,
        window: ("0", "330000", "330000"),
        assign: "time",
        rounding: false,
        pulses: PT3,
    });
}

#[test]
fn pt4_a_meter_change_alone_does_not_move_whole_note_pulses() {
    check(&Case {
        timeline: TL_METER,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("0", "300000", "300000"),
        assign: "time",
        rounding: false,
        pulses: PT4,
    });
}

#[test]
fn pt5_half_a_bar_lands_on_the_bar_lines_in_a_7_8_bar() {
    check(&Case {
        timeline: TL_METER,
        unit: "bars",
        amount: ("1", "2"),
        anchor: A_BAR1,
        window: ("0", "300000", "300000"),
        assign: "time",
        rounding: false,
        pulses: PT5,
    });
}

#[test]
fn pt6_pulses_before_the_anchor_have_negative_cycles_and_tile_across_zero() {
    check(&Case {
        timeline: TL_PLAIN,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("-96000", "0", "96000"),
        assign: "time",
        rounding: false,
        pulses: PT6,
    });
}

#[test]
fn pt7_an_anchor_in_bar_2_with_a_window_across_zero_splits_3_and_3() {
    let whole = Case {
        timeline: TL_PLAIN,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR2,
        window: ("-96000", "100000", "196000"),
        assign: "time",
        rounding: false,
        pulses: PT7,
    };
    check(&whole);
    check(&Case {
        window: ("-96000", "0", "96000"),
        pulses: &PT7[..3],
        ..whole
    });
    check(&Case {
        window: ("0", "100000", "100000"),
        pulses: &PT7[3..],
        ..whole
    });
}

#[test]
fn pt8_fractional_frames_across_a_join_keep_the_exact_time_and_both_frames() {
    check(&Case {
        timeline: TL_B,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("0", "330000", "330000"),
        assign: "time",
        rounding: false,
        pulses: PT8,
    });
}

#[test]
fn pt8b_by_time_a_pulse_between_frames_is_in_the_window_of_its_floor_frame() {
    let case = |first: &'static str, end: &'static str, frames: &'static str, pulses| Case {
        timeline: TL_B_PLAIN,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_FRAME0,
        window: (first, end, frames),
        assign: "time",
        rounding: false,
        pulses,
    };
    check(&case("120000", "123429", "3429", PT8B_FIRST_BY_TIME));
    check(&case("123429", "160000", "36571", PT8B_SECOND_BY_TIME));
}

#[test]
fn pt8b_by_nearest_frame_the_same_pulse_moves_to_the_window_of_its_nearest_frame() {
    let case = |first: &'static str, end: &'static str, frames: &'static str, pulses| Case {
        timeline: TL_B_PLAIN,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_FRAME0,
        window: (first, end, frames),
        assign: "nearest-frame",
        rounding: false,
        pulses,
    };
    check(&case("120000", "123429", "3429", &[]));
    check(&case("123429", "160000", "36571", PT8B_SECOND_BY_NEAREST));
}

#[test]
fn pt9_three_spans_in_a_7_8_bar() {
    check(&Case {
        timeline: TL_METER,
        unit: "spans",
        amount: ("3", "1"),
        anchor: A_BAR1,
        window: ("0", "300000", "300000"),
        assign: "time",
        rounding: false,
        pulses: PT9,
    });
}

#[test]
fn pt10_an_edit_at_bar_4_leaves_pulses_0_to_7_and_moves_8_9_and_10() {
    let case = |timeline, end: &'static str, pulses| Case {
        timeline,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("0", end, end),
        assign: "time",
        rounding: false,
        pulses,
    };
    check(&case(TL_TEMPO, "420000", PT10_BEFORE));
    check(&case(TL_EDIT, "500000", PT10_AFTER));
    // Before the edit bar (frame 304,000) the two answers hold the same pulses.
    let before = answer(&request(
        "pulses",
        &case(TL_TEMPO, "304000", &PT10_BEFORE[..8]),
    ));
    let after = answer(&request(
        "pulses",
        &case(TL_EDIT, "304000", &PT10_AFTER[..8]),
    ));
    assert_eq!(before, after);
    assert_eq!(
        before,
        expected_pulses(&case(TL_TEMPO, "304000", &PT10_BEFORE[..8]))
    );
}

#[test]
fn pt11_five_halves_of_a_span_cross_the_uneven_7_8_bar() {
    check(&Case {
        timeline: TL_METER,
        unit: "spans",
        amount: ("5", "2"),
        anchor: A_BAR1,
        window: ("0", "330000", "330000"),
        assign: "time",
        rounding: false,
        pulses: PT11,
    });
}

#[test]
fn pt12_the_pre_roll_keeps_the_opening_tempo_when_a_change_follows_at_bar_2() {
    check(&Case {
        timeline: TL_PREROLL_CHANGE,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR2,
        window: ("-96000", "200000", "296000"),
        assign: "time",
        rounding: false,
        pulses: PT12,
    });
}

#[test]
fn pt13_a_ratio_tempo_pre_roll_and_a_change_together() {
    check(&Case {
        timeline: TL_RATIO,
        unit: "whole-notes",
        amount: ("3", "8"),
        anchor: A_BAR1,
        window: ("-86400", "260000", "346400"),
        assign: "time",
        rounding: false,
        pulses: PT13,
    });
}

// ---------------------------------------------------------------------------
// PX1, PX2: distinct pulses in one sample keep their own cycle
// ---------------------------------------------------------------------------

#[test]
fn px1_by_time_four_pulses_in_two_frames_two_pairs_share_a_floor_frame() {
    check(&Case {
        timeline: TL_PLAIN,
        unit: "frames",
        amount: ("1", "2"),
        anchor: A_FRAME0,
        window: ("0", "2", "2"),
        assign: "time",
        rounding: false,
        pulses: PX1,
    });
}

#[test]
fn px1_frame_rounding_nearest_adds_the_nearest_frame_without_changing_membership() {
    check(&Case {
        timeline: TL_PLAIN,
        unit: "frames",
        amount: ("1", "2"),
        anchor: A_FRAME0,
        window: ("0", "2", "2"),
        assign: "time",
        rounding: true,
        pulses: PX1_ROUNDED,
    });
}

#[test]
fn px2_by_nearest_frame_a_half_frame_before_the_window_belongs_to_it() {
    check(&Case {
        timeline: TL_PLAIN,
        unit: "frames",
        amount: ("1", "2"),
        anchor: A_FRAME0,
        window: ("0", "2", "2"),
        assign: "nearest-frame",
        rounding: false,
        pulses: PX2,
    });
}

// ---------------------------------------------------------------------------
// CL1 to CL5 and CU1 to CU6: both ends of the timeline, both rules
// ---------------------------------------------------------------------------

fn end_case<'a>(
    amount: (&'a str, &'a str),
    window: (&'a str, &'a str, &'a str),
    assign: &'a str,
    pulses: &'a [P],
) -> Case<'a> {
    Case {
        timeline: TL_PLAIN,
        unit: if amount.1 == "2" { "frames" } else { "bars" },
        amount,
        anchor: A_BAR1,
        window,
        assign,
        rounding: false,
        pulses,
    }
}

#[test]
fn cl1_one_bar_apart_the_floor_pulse_is_the_start_of_bar_minus_999() {
    check(&end_case(
        ("1", "1"),
        ("-96000000", "-95904000", "96000"),
        "time",
        CL1,
    ));
}

#[test]
fn cl2_the_same_window_by_nearest_frame_holds_the_same_pulse() {
    check(&end_case(
        ("1", "1"),
        ("-96000000", "-95904000", "96000"),
        "nearest-frame",
        CL2,
    ));
}

#[test]
fn cl3_by_time_a_half_frame_step_holds_both_pulses_of_the_first_frame() {
    check(&end_case(
        ("1", "2"),
        ("-96000000", "-95999999", "1"),
        "time",
        CL3,
    ));
}

#[test]
fn cl4_by_nearest_frame_the_pulse_off_the_timeline_is_not_in_the_window() {
    // The pulse at -96,000,000 1/2 (cycle -192,000,001) rounds to -96,000,000
    // and would be in the window without the clamp; it is before the timeline.
    check(&end_case(
        ("1", "2"),
        ("-96000000", "-95999999", "1"),
        "nearest-frame",
        CL4,
    ));
}

#[test]
fn cl5_a_first_frame_below_the_floor_is_the_pre_roll_limit_for_both_operations() {
    for assign in ["time", "nearest-frame"] {
        let case = end_case(("1", "1"), ("-96000001", "-95999999", "2"), assign, &[]);
        for operation in ["pulses", "pulse-count"] {
            let error = refused(&request(operation, &case));
            assert_eq!(
                brief(&error),
                "limit-exceeded window.firstFrame pre-roll-bars",
                "{operation} {assign}"
            );
        }
    }
}

#[test]
fn cu1_one_bar_apart_the_pulse_at_the_end_of_the_timeline_does_not_exist() {
    check(&end_case(
        ("1", "1"),
        ("96959904000", "96960000000", "96000"),
        "time",
        CU1,
    ));
}

#[test]
fn cu2_by_nearest_frame_the_end_pulse_is_not_added_to_the_one_before_it() {
    check(&end_case(
        ("1", "1"),
        ("96959904000", "96960000001", "96001"),
        "nearest-frame",
        CU2,
    ));
}

#[test]
fn cu3_by_nearest_frame_the_pulse_half_a_frame_before_the_end_has_nearest_frame_l() {
    check(&end_case(
        ("1", "2"),
        ("96960000000", "96960000001", "1"),
        "nearest-frame",
        CU3,
    ));
}

#[test]
fn cu4_by_time_the_last_two_half_frame_pulses_of_the_timeline() {
    check(&end_case(
        ("1", "2"),
        ("96959999999", "96960000000", "1"),
        "time",
        CU4,
    ));
}

#[test]
fn cu5_an_empty_window_at_the_endpoint_is_valid_and_holds_no_pulse() {
    check(&end_case(
        ("1", "2"),
        ("96960000000", "96960000000", "0"),
        "time",
        &[],
    ));
}

#[test]
fn cu6_an_end_above_the_endpoint_is_the_bar_number_limit_for_both_operations() {
    // The highest end is 96,960,000,000 by time and 96,960,000,001 by nearest frame.
    for (assign, end) in [("time", "96960000001"), ("nearest-frame", "96960000002")] {
        let case = end_case(("1", "1"), ("96959904000", end, "96001"), assign, &[]);
        for operation in ["pulses", "pulse-count"] {
            let error = refused(&request(operation, &case));
            assert_eq!(
                brief(&error),
                "limit-exceeded window.endFrameExclusive bar-number",
                "{operation} {assign}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// PC1 to PC3 and the count part of PV25: the size of the answer
// ---------------------------------------------------------------------------

fn one_frame_case(end: &str) -> Case<'_> {
    Case {
        timeline: TL_PLAIN,
        unit: "frames",
        amount: ("1", "1"),
        anchor: "",
        window: ("0", end, end),
        assign: "time",
        rounding: false,
        pulses: &[],
    }
}

#[test]
fn pc1_ten_thousand_pulses_are_answered_and_the_count_says_ten_thousand() {
    let case = one_frame_case("10000");
    let text = answer(&request("pulses", &case));
    assert_eq!(text.matches(r#""cycle":""#).count(), 10_000);
    let first: P = ("0", "0", "0", "1", 1, 1, "0", "1", "0", "1", &["0"], "");
    // 9,999 frames in: bar 1, span 1 (a span is 24,000 frames) at 9999/24000 =
    // 3333/8000, and 9999/48000 = 3333/16000 seconds.
    let last: P = (
        "9999",
        "9999",
        "0",
        "1",
        1,
        1,
        "3333",
        "8000",
        "3333",
        "16000",
        &["9999"],
        "",
    );
    let head = format!(
        r#"{{"kind":"pulses-result","version":"0.8","window":{},"positions":[{},"#,
        window_json("0", "10000", "10000"),
        position_json(&first)
    );
    assert!(
        text.starts_with(&head),
        "{}",
        &text[..head.len().min(text.len())]
    );
    assert!(text.ends_with(&format!("{}]}}", position_json(&last))));
    assert_eq!(
        answer(&request("pulse-count", &case)),
        format!(
            r#"{{"kind":"pulse-count-result","version":"0.8","window":{},"count":"10000"}}"#,
            window_json("0", "10000", "10000")
        )
    );
}

#[test]
fn pc2_pulses_refuse_a_window_of_10001_with_the_pulses_limit_and_no_field() {
    let case = one_frame_case("10001");
    let error = refused(&request("pulses", &case));
    assert_eq!(brief(&error), "limit-exceeded - pulses");
    assert_eq!(error.version, "0.8");
    assert_eq!(error.field, None);
    let limit = error.limit.as_ref().expect("a limit");
    assert_eq!(limit.name, "pulses");
    assert_eq!(limit.value, "10000");
    let suggestion = error.suggestion.as_deref().expect("a suggestion");
    assert!(
        suggestion.contains("10001") || suggestion.contains("10,001"),
        "the suggestion names the count: {suggestion}"
    );
    assert!(
        suggestion.contains("pulse-count"),
        "the suggestion says that pulse-count gives the count: {suggestion}"
    );
}

#[test]
fn pc2_pulse_count_answers_10001_where_pulses_refuses() {
    let case = one_frame_case("10001");
    assert_eq!(
        answer(&request("pulse-count", &case)),
        format!(
            r#"{{"kind":"pulse-count-result","version":"0.8","window":{},"count":"10001"}}"#,
            window_json("0", "10001", "10001")
        )
    );
}

#[test]
fn pc2_pulse_count_answers_the_whole_timeline_as_96_960_000_000() {
    let case = one_frame_case("96960000000");
    assert_eq!(
        answer(&request("pulse-count", &case)),
        format!(
            r#"{{"kind":"pulse-count-result","version":"0.8","window":{},"count":"96960000000"}}"#,
            window_json("0", "96960000000", "96960000000")
        )
    );
    let error = refused(&request("pulses", &case));
    assert_eq!(brief(&error), "limit-exceeded - pulses");
}

#[test]
fn pc3_a_count_above_the_exact_bound_is_unrepresentable_for_both_operations() {
    // 10^9 frames of 1/10^30 frame is 10^39 pulses, above 2^127 - 1 (about
    // 1.7 x 10^38): the count is judged before the limit of 10,000.
    let case = Case {
        amount: ("1", "1000000000000000000000000000000"),
        window: ("0", "1000000000", "1000000000"),
        ..one_frame_case("1000000000")
    };
    for operation in ["pulses", "pulse-count"] {
        let error = refused(&request(operation, &case));
        assert_eq!(
            brief(&error),
            "unrepresentable-value window exact-value-bound",
            "{operation}"
        );
    }
}

#[test]
fn pv25_pulse_count_answers_where_the_pulse_time_cannot_be_written() {
    // Four coprime 12-digit tempos make the start of bar 100,001 unwritable, so
    // `pulses` refuses pulse 1; the bar-space measure at frame 2 is about
    // 173,611 and ceil(173,611 / 100,000) = 2, so the count is 2 and needs no
    // pulse time.
    let case = Case {
        timeline: TL_COPRIME,
        unit: "bars",
        amount: ("100000", "1"),
        anchor: A_BAR1,
        window: ("0", "2", "2"),
        assign: "time",
        rounding: false,
        pulses: &[],
    };
    assert_eq!(
        answer(&request("pulse-count", &case)),
        format!(
            r#"{{"kind":"pulse-count-result","version":"0.8","window":{},"count":"2"}}"#,
            window_json("0", "2", "2")
        )
    );
}

// ---------------------------------------------------------------------------
// GV1 to GV3: 0.8 keeps every 0.7 capability
// ---------------------------------------------------------------------------

/// The ratio-tempo, pre-roll and change map of PT13, as `TL_RATIO` says it.
fn gv_request(version: &str, operation: &str, tail: &str) -> String {
    let operation = if operation.is_empty() {
        String::new()
    } else {
        format!(r#","operation":"{operation}""#)
    };
    format!(r#"{{"version":"{version}"{operation},{TL_RATIO},{tail}}}"#)
}

/// The answer to `text` with the version written back to 0.7.
fn as_0_7(answer: &str) -> String {
    answer.replacen(r#""version":"0.8""#, r#""version":"0.7""#, 1)
}

/// Every needle in `text`, each after the one before it.
fn assert_in_order(text: &str, needles: &[String]) {
    let mut from = 0;
    for needle in needles {
        match text[from..].find(needle.as_str()) {
            Some(at) => from += at + needle.len(),
            None => panic!("{needle}\nnot found in order in\n{text}"),
        }
    }
}

fn time_json(frame: &str, numerator: &str, denominator: &str) -> String {
    format!(
        r#""time":{{"frame":"{frame}","remainder":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
    )
}

#[test]
fn gv1_resolve_at_0_8_keeps_ratio_tempo_pre_roll_and_changes() {
    let points = r#""points":[{"bar":0,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":0,"span":4,"fraction":{"numerator":"1","denominator":"2"}},{"bar":3,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":3,"span":3,"fraction":{"numerator":"1","denominator":"2"}},{"bar":4,"span":1,"fraction":{"numerator":"0","denominator":"1"}}]"#;
    let at_0_8 = answer(&gv_request("0.8", "resolve", points));
    assert_in_order(
        &at_0_8,
        &[
            time_json("-86400", "0", "1"),
            time_json("-10800", "0", "1"),
            time_json("172800", "0", "1"),
            time_json("232125", "75", "89"),
            time_json("248305", "55", "89"),
        ],
    );
    let at_0_7 = answer(&gv_request("0.7", "resolve", points));
    assert_eq!(as_0_7(&at_0_8), at_0_7);
}

#[test]
fn gv2_window_at_0_8_across_zero_holds_the_16_span_starts() {
    let tail = r#""window":{"firstFrame":"-90000","endFrameExclusive":"260000"},"divisions":[1]"#;
    let at_0_8 = answer(&gv_request("0.8", "window", tail));
    let tick = |bar: i64, span: u32, frame: &str, numerator: &str, denominator: &str| {
        format!(
            r#"{{"coordinate":{{"bar":{bar},"span":{span},"fraction":{{"numerator":"0","denominator":"1"}}}},{}"#,
            time_json(frame, numerator, denominator)
        )
    };
    let ticks = [
        tick(0, 1, "-86400", "0", "1"),
        tick(0, 2, "-64800", "0", "1"),
        tick(0, 3, "-43200", "0", "1"),
        tick(0, 4, "-21600", "0", "1"),
        tick(1, 1, "0", "0", "1"),
        tick(1, 2, "21600", "0", "1"),
        tick(1, 3, "43200", "0", "1"),
        tick(1, 4, "64800", "0", "1"),
        tick(2, 1, "86400", "0", "1"),
        tick(2, 2, "108000", "0", "1"),
        tick(2, 3, "129600", "0", "1"),
        tick(2, 4, "151200", "0", "1"),
        tick(3, 1, "172800", "0", "1"),
        tick(3, 2, "194373", "3", "89"),
        tick(3, 3, "215946", "6", "89"),
        tick(4, 1, "248305", "55", "89"),
    ];
    assert_in_order(&at_0_8, &ticks);
    assert_eq!(at_0_8.matches(r#""coordinate":"#).count(), 16);
    let at_0_7 = answer(&gv_request("0.7", "window", tail));
    assert_eq!(as_0_7(&at_0_8), at_0_7);
}

#[test]
fn gv3_the_grid_at_0_8_with_no_operation_is_the_named_grid() {
    let tail = r#""startBar":0,"barCount":4,"divisions":[]"#;
    let omitted = answer(&gv_request("0.8", "", tail));
    let named = answer(&gv_request("0.8", "grid", tail));
    assert_eq!(omitted, named);
    assert!(omitted.starts_with(r#"{"kind":"grid-result","version":"0.8","#));
    assert!(omitted.contains(r#""firstFrame":"-86400","endFrameExclusive":"248306""#));
    for (bar, frame) in [(0, "-86400"), (1, "0"), (2, "86400"), (3, "172800")] {
        let start = format!(
            r#"{{"bar":{bar},"start":{{"frame":"{frame}","remainder":{{"numerator":"0","denominator":"1"}}}}"#
        );
        assert!(omitted.contains(&start), "bar {bar}: {start}");
    }
    assert_eq!(as_0_7(&omitted), answer(&gv_request("0.7", "", tail)));
}
