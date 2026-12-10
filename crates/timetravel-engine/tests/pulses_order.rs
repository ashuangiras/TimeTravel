//! Contract 0.8, pulse trains: the order in which a `pulses` and a `pulse-count` request is checked.
//!
//! This is the table of rows PV1 to PV25 of section 12 of the approved design
//! (`contract-summary.md`), run for **both** operations through the decoded entry
//! (`answer_any_encoded`). Every row builds the base request with exactly the two faults it names and
//! expects the first of them, by `code`, rule or limit name and `field`. Each expected value is a literal
//! from the design table (A2-D11 and the written step order); none is computed by the code under test.
//! The label of a row says how it is pinned: **S** (the shipped 0.7 build answers the same two-fault
//! request, or the same pair on a sibling operation, with this error) or **D** (a design expectation that
//! only the new tests prove).
//!
//! The rows that differ between the operations (PV6, PV18, PV24, PV25) carry one expectation per operation.
//!
//! Red state: the shipped build does not support `"0.8"`, so every row of the two table tests fails today
//! with `unsupported-version`. [`shipped_analogues_of_the_design_rows_pass_on_the_shipped_build`] runs the
//! analogous requests that the shipped build can answer (`phase`, `unphase`, `coincidence` and `window` at
//! `"0.7"`, the probes printed by `pulse_oracle.py`) and passes today: it pins the order the design relies on.

use timetravel_contract::encode_answer_outcome;
use timetravel_engine::api::answer_any_encoded;

// ---- the answer of a request -----------------------------------------------------------------------

fn answer(request: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(request.as_bytes()))
}

/// The text of the first `"name":"..."` member of an answer.
fn text_member<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let marker = format!(r#""{name}":""#);
    let start = text.find(&marker)? + marker.len();
    let end = text[start..].find('"')? + start;
    Some(&text[start..end])
}

/// The name and the value of the `limit` member of an error.
fn limit_of(text: &str) -> Option<(&str, &str)> {
    let marker = r#""limit":{"name":""#;
    let start = text.find(marker)? + marker.len();
    let name_end = text[start..].find('"')? + start;
    let value_marker = r#""value":""#;
    let value_start = text[name_end..].find(value_marker)? + name_end + value_marker.len();
    let value_end = text[value_start..].find('"')? + value_start;
    Some((&text[start..name_end], &text[value_start..value_end]))
}

/// What a test reads from an answer: the code, the field, and the rule or the limit name.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    kind: String,
    code: Option<String>,
    name: Option<String>,
    field: Option<String>,
}

fn seen(text: &str) -> Seen {
    Seen {
        kind: text_member(text, "kind").unwrap_or_default().to_owned(),
        code: text_member(text, "code").map(str::to_owned),
        name: text_member(text, "rule")
            .or_else(|| limit_of(text).map(|(name, _)| name))
            .map(str::to_owned),
        field: text_member(text, "field").map(str::to_owned),
    }
}

// ---- the request -----------------------------------------------------------------------------------

/// A request that a row edits: every member is raw JSON text, so a row can break a type or add a member.
#[derive(Clone)]
struct Req {
    tempo: String,
    meter: String,
    grouping: String,
    sample_rate: String,
    changes: Option<String>,
    cycle: String,
    window: String,
    anchor: Option<String>,
    assign: Option<String>,
    frame_rounding: Option<String>,
    /// Extra members of the root, written last.
    extras: Vec<String>,
}

const TEMPO_120: &str = r#"{"value":"120","note":"quarter"}"#;

/// `{"amount":{"numerator":N,"denominator":D},"unit":U}` with `unit` as raw JSON and `extra` raw members.
fn cycle_text(numerator: &str, denominator: &str, unit: &str, extra: &str) -> String {
    format!(
        r#"{{"amount":{{"numerator":"{numerator}","denominator":"{denominator}"}},"unit":{unit}{extra}}}"#
    )
}

/// `{"firstFrame":F,"endFrameExclusive":E}` with both as raw JSON and `extra` raw members.
fn window_text(first: &str, end: &str, extra: &str) -> String {
    format!(r#"{{"firstFrame":{first},"endFrameExclusive":{end}{extra}}}"#)
}

fn coordinate_text(bar: i64) -> String {
    format!(r#"{{"bar":{bar},"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}}"#)
}

fn coordinate_anchor(bar: i64, extra: &str) -> String {
    format!(r#"{{"coordinate":{}{extra}}}"#, coordinate_text(bar))
}

fn frame_anchor(frame: &str) -> String {
    format!(r#"{{"frame":"{frame}"}}"#)
}

/// One `changes` entry at `bar` (90 BPM, 4/4) with `extra` raw members.
fn change_entry(bar: i64, extra: &str) -> String {
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"90","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1]{extra}}}"#
    )
}

impl Req {
    /// 120 BPM quarter, 4/4 grouped 1+1+1+1, 48 kHz, a cycle length of 3/8 whole notes, anchor (1,1,0),
    /// window [0, 144000), `assign` omitted.
    fn base() -> Self {
        Self {
            tempo: TEMPO_120.to_owned(),
            meter: r#"{"numerator":4,"denominator":4}"#.to_owned(),
            grouping: "[1,1,1,1]".to_owned(),
            sample_rate: "48000".to_owned(),
            changes: None,
            cycle: cycle_text("3", "8", r#""whole-notes""#, ""),
            window: window_text(r#""0""#, r#""144000""#, ""),
            anchor: Some(coordinate_anchor(1, "")),
            assign: None,
            frame_rounding: None,
            extras: Vec::new(),
        }
    }

    fn text(&self, version: &str, operation: &str) -> String {
        let mut out = format!(
            r#"{{"version":"{version}","operation":"{operation}","tempo":{},"meter":{},"beatGrouping":{},"sampleRate":{}"#,
            self.tempo, self.meter, self.grouping, self.sample_rate
        );
        if let Some(changes) = &self.changes {
            out.push_str(&format!(r#","changes":{changes}"#));
        }
        out.push_str(&format!(
            r#","cycleLength":{},"window":{}"#,
            self.cycle, self.window
        ));
        if let Some(anchor) = &self.anchor {
            out.push_str(&format!(r#","anchor":{anchor}"#));
        }
        if let Some(assign) = &self.assign {
            out.push_str(&format!(r#","assign":{assign}"#));
        }
        if let Some(rounding) = &self.frame_rounding {
            out.push_str(&format!(r#","frameRounding":{rounding}"#));
        }
        for extra in &self.extras {
            out.push(',');
            out.push_str(extra);
        }
        out.push('}');
        out
    }
}

// ---- the expectations --------------------------------------------------------------------------------

/// What an operation must answer for a row.
#[derive(Clone, Copy)]
enum Want {
    /// An error: its `code`, its rule or limit name, its `field` (none for the `pulses` limit) and, for a
    /// limit, its value.
    Error {
        code: &'static str,
        name: &'static str,
        field: Option<&'static str>,
        limit_value: Option<&'static str>,
    },
    /// A `pulse-count` answer with this exact count.
    Count(&'static str),
}

const fn error(code: &'static str, name: &'static str, field: &'static str) -> Want {
    Want::Error {
        code,
        name,
        field: Some(field),
        limit_value: None,
    }
}

const BOUND: Want = error("unrepresentable-value", "exact-value-bound", "window");

struct Row {
    id: &'static str,
    /// `S` (pinned by the shipped build) or `D` (a design expectation).
    label: char,
    /// The variants of the row: each applies exactly the faults the row names to the base request.
    edits: &'static [fn(&mut Req)],
    pulses: Want,
    count: Want,
}

/// A row whose expectation is the same for both operations.
const fn same(id: &'static str, label: char, edits: &'static [fn(&mut Req)], want: Want) -> Row {
    Row {
        id,
        label,
        edits,
        pulses: want,
        count: want,
    }
}

fn first_frame_number(request: &mut Req) {
    request.window = window_text("0", r#""144000""#, "");
}

fn sample_rate_text(request: &mut Req) {
    request.sample_rate = r#""48000""#.to_owned();
}

fn cycle_unit_number(request: &mut Req) {
    request.cycle = cycle_text("3", "8", "5", "");
}

fn anchor_with_two_forms(request: &mut Req) {
    request.anchor = Some(format!(
        r#"{{"coordinate":{},"frame":"0"}}"#,
        coordinate_text(1)
    ));
}

fn assign_number(request: &mut Req) {
    request.assign = Some("5".to_owned());
}

fn assign_sometime(request: &mut Req) {
    request.assign = Some(r#""sometime""#.to_owned());
}

fn zero_cycle(request: &mut Req) {
    request.cycle = cycle_text("0", "1", r#""whole-notes""#, "");
}

fn window_reversed(request: &mut Req) {
    request.window = window_text(r#""100""#, r#""50""#, "");
}

fn window_first_below_floor(request: &mut Req) {
    request.window = window_text(r#""-96000001""#, r#""144000""#, "");
}

fn anchor_bar_above(request: &mut Req) {
    request.anchor = Some(coordinate_anchor(1_010_001, ""));
}

fn anchor_bar_below(request: &mut Req) {
    request.anchor = Some(coordinate_anchor(-1000, ""));
}

fn anchor_frame_below(request: &mut Req) {
    request.anchor = Some(frame_anchor("-96000001"));
}

/// The four coprime 12-digit tempos of the 0.7 fixtures, one bar each (bars 1 to 4).
fn coprime_map(request: &mut Req) {
    request.tempo = r#"{"value":"999999999989/1","note":"quarter"}"#.to_owned();
    let entry = |bar: u32, tempo: &str| {
        format!(
            r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{tempo}/1","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1]}}"#
        )
    };
    request.changes = Some(format!(
        "[{},{},{}]",
        entry(2, "999999999961"),
        entry(3, "999999999959"),
        entry(4, "999999999937")
    ));
}

/// Rows PV1 to PV25 of section 12 of the design.
const ROWS: [Row; 25] = [
    // PV1 (S): an unknown member at the root and an unknown member of `window`.
    same(
        "PV1",
        'S',
        &[|r| {
            r.extras.push(r#""foo":1"#.to_owned());
            r.window = window_text(r#""0""#, r#""144000""#, r#","extra":1"#);
        }],
        error("invalid-field", "unknown-field", "foo"),
    ),
    // PV2 (D): unknown members of `window`, `cycleLength` and `anchor`.
    same(
        "PV2",
        'D',
        &[|r| {
            r.window = window_text(r#""0""#, r#""144000""#, r#","extra":1"#);
            r.cycle = cycle_text("3", "8", r#""whole-notes""#, r#","extra":1"#);
            r.anchor = Some(coordinate_anchor(1, r#","extra":1"#));
        }],
        error("invalid-field", "unknown-field", "window.extra"),
    ),
    // PV3 (S): unknown members of `cycleLength` and `anchor`.
    same(
        "PV3",
        'S',
        &[|r| {
            r.cycle = cycle_text("3", "8", r#""whole-notes""#, r#","extra":1"#);
            r.anchor = Some(coordinate_anchor(1, r#","extra":1"#));
        }],
        error("invalid-field", "unknown-field", "cycleLength.extra"),
    ),
    // PV4 (S): an unknown member of `cycleLength` and `window.firstFrame` as a JSON number (step 4 before 5).
    same(
        "PV4",
        'S',
        &[|r| {
            r.cycle = cycle_text("3", "8", r#""whole-notes""#, r#","extra":1"#);
            first_frame_number(r);
        }],
        error("invalid-field", "unknown-field", "cycleLength.extra"),
    ),
    // PV5 (S): `divisions` and `sampleRate` as text.
    same(
        "PV5",
        'S',
        &[|r| {
            r.extras.push(r#""divisions":[1]"#.to_owned());
            sample_rate_text(r);
        }],
        error("invalid-field", "unknown-field", "divisions"),
    ),
    // PV6 (S): `frameRounding` and an unknown member of `window`. `frameRounding` is an unknown root member
    // of `pulse-count` and a defined member of `pulses`.
    Row {
        id: "PV6",
        label: 'S',
        edits: &[|r| {
            r.frame_rounding = Some(r#""nearest""#.to_owned());
            r.window = window_text(r#""0""#, r#""144000""#, r#","extra":1"#);
        }],
        pulses: error("invalid-field", "unknown-field", "window.extra"),
        count: error("invalid-field", "unknown-field", "frameRounding"),
    },
    // PV7 (S): `sampleRate` as text and an unknown member of `changes[0]`.
    same(
        "PV7",
        'S',
        &[|r| {
            sample_rate_text(r);
            r.changes = Some(format!("[{}]", change_entry(2, r#","zzz":1"#)));
        }],
        error("invalid-field", "wrong-type", "sampleRate"),
    ),
    // PV8 (S): `changes[0].at.bar` of 1 and `window.firstFrame` as a JSON number.
    same(
        "PV8",
        'S',
        &[|r| {
            r.changes = Some(format!("[{}]", change_entry(1, "")));
            first_frame_number(r);
        }],
        error("invalid-field", "allowed-range", "changes[0].at.bar"),
    ),
    // PV9 (D): `window.firstFrame` as a number and `cycleLength.unit` as the number 5.
    same(
        "PV9",
        'D',
        &[|r| {
            first_frame_number(r);
            cycle_unit_number(r);
        }],
        error("invalid-field", "wrong-type", "window.firstFrame"),
    ),
    // PV10 (S): `cycleLength.unit` as a number and an anchor with both `coordinate` and `frame`.
    same(
        "PV10",
        'S',
        &[|r| {
            cycle_unit_number(r);
            anchor_with_two_forms(r);
        }],
        error("invalid-field", "wrong-type", "cycleLength.unit"),
    ),
    // PV11 (D): an anchor with two forms and `assign` as a number.
    same(
        "PV11",
        'D',
        &[|r| {
            anchor_with_two_forms(r);
            assign_number(r);
        }],
        error("invalid-field", "item-form", "anchor"),
    ),
    // PV12 (D): `window` [100, 50) and a zero cycle length amount.
    same(
        "PV12",
        'D',
        &[|r| {
            window_reversed(r);
            zero_cycle(r);
        }],
        error("invalid-field", "allowed-range", "window.endFrameExclusive"),
    ),
    // PV13 (S): a zero cycle length amount and a coordinate anchor in bar 1,010,001.
    same(
        "PV13",
        'S',
        &[|r| {
            zero_cycle(r);
            anchor_bar_above(r);
        }],
        error("invalid-field", "greater-than-zero", "cycleLength.amount"),
    ),
    // PV14 (D): `window` [100, 50) and a coordinate anchor in bar 1,010,001; the same with bar -1,000.
    same(
        "PV14",
        'D',
        &[
            |r| {
                window_reversed(r);
                anchor_bar_above(r);
            },
            |r| {
                window_reversed(r);
                anchor_bar_below(r);
            },
        ],
        error("invalid-field", "allowed-range", "window.endFrameExclusive"),
    ),
    // PV15 (D): a coordinate anchor in bar 1,010,001 and `assign: "sometime"`.
    same(
        "PV15",
        'D',
        &[|r| {
            anchor_bar_above(r);
            assign_sometime(r);
        }],
        error("limit-exceeded", "bar-number", "anchor.coordinate.bar"),
    ),
    // PV16 (D): a coordinate anchor in bar -1,000 and `assign: "sometime"`.
    same(
        "PV16",
        'D',
        &[|r| {
            anchor_bar_below(r);
            assign_sometime(r);
        }],
        error("limit-exceeded", "pre-roll-bars", "anchor.coordinate.bar"),
    ),
    // PV17 (D): a frame anchor of -96,000,001 and `assign: "sometime"` (a frame anchor's limit is derived).
    same(
        "PV17",
        'D',
        &[|r| {
            anchor_frame_below(r);
            assign_sometime(r);
        }],
        error("invalid-field", "allowed-value", "assign"),
    ),
    // PV18 (D): `assign: "sometime"` and `frameRounding: "bogus"`.
    Row {
        id: "PV18",
        label: 'D',
        edits: &[|r| {
            assign_sometime(r);
            r.frame_rounding = Some(r#""bogus""#.to_owned());
        }],
        pulses: error("invalid-field", "allowed-value", "assign"),
        count: error("invalid-field", "unknown-field", "frameRounding"),
    },
    // PV19 (D): a coordinate anchor in bar 1,010,001 and a first frame of -96,000,001 (step 6 before 7.2).
    same(
        "PV19",
        'D',
        &[|r| {
            anchor_bar_above(r);
            window_first_below_floor(r);
        }],
        error("limit-exceeded", "bar-number", "anchor.coordinate.bar"),
    ),
    // PV20 (D): a frame anchor of -96,000,001 and a first frame of -96,000,001 (7.1 before 7.2).
    same(
        "PV20",
        'D',
        &[|r| {
            anchor_frame_below(r);
            window_first_below_floor(r);
        }],
        error("limit-exceeded", "pre-roll-bars", "anchor"),
    ),
    // PV21 (S, `window`): a first frame of -96,000,001 and an end of 96,960,000,001 under `time`.
    same(
        "PV21",
        'S',
        &[|r| r.window = window_text(r#""-96000001""#, r#""96960000001""#, "")],
        error("limit-exceeded", "pre-roll-bars", "window.firstFrame"),
    ),
    // PV22 (S, `window`): an end of 96,960,000,001 under `time` and a 1-frame cycle length (a count above
    // 10,000).
    same(
        "PV22",
        'S',
        &[|r| {
            r.window = window_text(r#""0""#, r#""96960000001""#, "");
            r.cycle = cycle_text("1", "1", r#""frames""#, "");
        }],
        error("limit-exceeded", "bar-number", "window.endFrameExclusive"),
    ),
    // PV23 (D): a count above 2^127 - 1 and above 10,000 (the request of PC3): the count is judged first.
    same(
        "PV23",
        'D',
        &[|r| {
            r.cycle = cycle_text("1", "1000000000000000000000000000000", r#""frames""#, "");
            r.window = window_text(r#""0""#, r#""1000000000""#, "");
        }],
        BOUND,
    ),
    // PV24 (D): a count of 10,001 (PC2). `pulses` refuses at the limit with no `field`; `pulse-count` answers.
    Row {
        id: "PV24",
        label: 'D',
        edits: &[|r| {
            r.cycle = cycle_text("1", "1", r#""frames""#, "");
            r.window = window_text(r#""0""#, r#""10001""#, "");
        }],
        pulses: Want::Error {
            code: "limit-exceeded",
            name: "pulses",
            field: None,
            limit_value: Some("10000"),
        },
        count: Want::Count("10001"),
    },
    // PV25 (S, `unphase`): the four coprime 12-digit tempo map, a cycle length of 100,000 bars, window [0, 2).
    // `pulse-count` answers 2; `pulses` refuses the pulse at the start of bar 100,001 (step 7.6).
    Row {
        id: "PV25",
        label: 'S',
        edits: &[|r| {
            coprime_map(r);
            r.cycle = cycle_text("100000", "1", r#""bars""#, "");
            r.window = window_text(r#""0""#, r#""2""#, "");
        }],
        pulses: BOUND,
        count: Want::Count("2"),
    },
];

// ---- the checks --------------------------------------------------------------------------------------

/// The mismatch of an answer with an expectation, if any.
fn mismatch(text: &str, want: Want, operation: &str) -> Option<String> {
    let got = seen(text);
    match want {
        Want::Count(count) => {
            let expected_kind = "pulse-count-result";
            let counted = text_member(text, "count");
            (got.kind != expected_kind || counted != Some(count))
                .then(|| format!("expected {expected_kind} with count {count}, got {text}"))
        }
        Want::Error {
            code,
            name,
            field,
            limit_value,
        } => {
            let expected = Seen {
                kind: "error".to_owned(),
                code: Some(code.to_owned()),
                name: Some(name.to_owned()),
                field: field.map(str::to_owned),
            };
            if got != expected {
                return Some(format!("expected {expected:?}, got {text}"));
            }
            if let Some(value) = limit_value
                && limit_of(text).map(|(_, v)| v) != Some(value)
            {
                return Some(format!("expected the limit value {value}, got {text}"));
            }
            if operation == "pulses" && name == "pulses" {
                // The suggestion names the count that was refused, a shorter window and a longer cycle.
                let suggestion = text_member(text, "suggestion").unwrap_or_default();
                if !(suggestion.contains("10001") || suggestion.contains("10,001")) {
                    return Some(format!(
                        "the suggestion does not name the count 10001: {text}"
                    ));
                }
            }
            None
        }
    }
}

fn run_rows(operation: &str) {
    let mut failures = Vec::new();
    for row in &ROWS {
        let want = if operation == "pulses" {
            row.pulses
        } else {
            row.count
        };
        for (variant, edit) in row.edits.iter().enumerate() {
            let mut request = Req::base();
            edit(&mut request);
            let text = answer(&request.text("0.8", operation));
            if let Some(problem) = mismatch(&text, want, operation) {
                failures.push(format!(
                    "{} ({}) {operation} variant {variant}: {problem}",
                    row.id, row.label
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} variants of the {} rows of the {operation} check order fail:\n{}",
        failures.len(),
        ROWS.len(),
        failures.join("\n")
    );
}

#[test]
fn the_table_holds_the_rows_pv1_to_pv25_once_each() {
    for (index, row) in ROWS.iter().enumerate() {
        assert_eq!(row.id, format!("PV{}", index + 1));
        assert!(matches!(row.label, 'S' | 'D'), "{}", row.id);
        assert!(!row.edits.is_empty(), "{}", row.id);
    }
}

#[test]
fn pulses_refuses_every_pair_of_faults_in_the_designed_order() {
    run_rows("pulses");
}

#[test]
fn pulse_count_refuses_every_pair_of_faults_in_the_designed_order() {
    run_rows("pulse-count");
}

// ---- the shipped analogues ----------------------------------------------------------------------------

/// A 0.7 request of `operation` on the base timeline with `tail` raw members after `sampleRate`.
fn shipped(operation: &str, sample_rate: &str, tail: &str) -> String {
    format!(
        r#"{{"version":"0.7","operation":"{operation}","tempo":{TEMPO_120},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":{sample_rate}{tail}}}"#
    )
}

const ONE_BAR: &str = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}"#;

fn bars_cycle(numerator: &str, extra: &str) -> String {
    cycle_text(numerator, "1", r#""bars""#, extra)
}

const BAD_POINTS: &str =
    r#"[{"coordinate":{"bar":1,"span":9,"fraction":{"numerator":"0","denominator":"1"}}}]"#;

type Probe = (
    &'static str,
    String,
    &'static str,
    &'static str,
    &'static str,
);

/// Probes of the shipped build, the competing-error probes of `pulse_oracle.py`: the order the new
/// operations reuse. Each is `(what, request, code, field, rule or limit name)`.
fn analogues() -> Vec<Probe> {
    let phase = |sample_rate: &str, tail: String| shipped("phase", sample_rate, &tail);
    let unphase = |tail: String| shipped("unphase", "48000", &tail);
    let window = |first: &str, end: &str| {
        shipped(
            "window",
            "48000",
            &format!(
                r#","divisions":[1],"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}}"#
            ),
        )
    };
    let coincidence = |tail: String| shipped("coincidence", "48000", &tail);
    let zero = bars_cycle("0", "");
    let one_extra = bars_cycle("1", r#","extra":1"#);
    let wrong_unit = cycle_text("1", "1", "5", "");
    vec![
        (
            "phase: an unknown root member before an unknown cycleLength member (PV1)",
            phase(
                "48000",
                format!(
                    r#","foo":1,"cycleLength":{one_extra},"anchor":{},"points":[]"#,
                    coordinate_anchor(1, "")
                ),
            ),
            "invalid-field",
            "foo",
            "unknown-field",
        ),
        (
            "phase: an unknown cycleLength member before an unknown anchor member (PV3)",
            phase(
                "48000",
                format!(
                    r#","cycleLength":{one_extra},"anchor":{},"points":[]"#,
                    coordinate_anchor(1, r#","extra":1"#)
                ),
            ),
            "invalid-field",
            "cycleLength.extra",
            "unknown-field",
        ),
        (
            "phase: an unknown member before a wrong-typed sampleRate (PV4)",
            phase(
                r#""48000""#,
                format!(
                    r#","cycleLength":{one_extra},"anchor":{},"points":[]"#,
                    coordinate_anchor(1, "")
                ),
            ),
            "invalid-field",
            "cycleLength.extra",
            "unknown-field",
        ),
        (
            "phase: a wrong-typed sampleRate before an unknown member of a changes entry (PV7)",
            phase(
                r#""48000""#,
                format!(
                    r#","changes":[{}],"cycleLength":{ONE_BAR},"anchor":{},"points":[]"#,
                    change_entry(2, r#","zzz":1"#),
                    coordinate_anchor(1, "")
                ),
            ),
            "invalid-field",
            "sampleRate",
            "wrong-type",
        ),
        (
            "phase: a bad changes value before a wrong-typed cycleLength unit (PV8, PV9)",
            phase(
                "48000",
                format!(
                    r#","changes":[{}],"cycleLength":{wrong_unit},"anchor":{},"points":[]"#,
                    change_entry(1, ""),
                    coordinate_anchor(1, "")
                ),
            ),
            "invalid-field",
            "changes[0].at.bar",
            "allowed-range",
        ),
        (
            "phase: a wrong-typed cycleLength unit before an anchor with two forms (PV10)",
            phase(
                "48000",
                format!(
                    r#","cycleLength":{wrong_unit},"anchor":{{"coordinate":{},"frame":"0"}},"points":[]"#,
                    coordinate_text(1)
                ),
            ),
            "invalid-field",
            "cycleLength.unit",
            "wrong-type",
        ),
        (
            "phase: a coordinate anchor in bar 1,010,001 and a bad later field (PV15)",
            phase(
                "48000",
                format!(
                    r#","cycleLength":{ONE_BAR},"anchor":{},"points":{BAD_POINTS}"#,
                    coordinate_anchor(1_010_001, "")
                ),
            ),
            "limit-exceeded",
            "anchor.coordinate.bar",
            "bar-number",
        ),
        (
            "phase: a coordinate anchor in bar -1,000 and a bad later field (PV16)",
            phase(
                "48000",
                format!(
                    r#","cycleLength":{ONE_BAR},"anchor":{},"points":{BAD_POINTS}"#,
                    coordinate_anchor(-1000, "")
                ),
            ),
            "limit-exceeded",
            "anchor.coordinate.bar",
            "pre-roll-bars",
        ),
        (
            "phase: a zero cycle length before a coordinate anchor in bar 1,010,001 (PV13)",
            phase(
                "48000",
                format!(
                    r#","cycleLength":{zero},"anchor":{},"points":[]"#,
                    coordinate_anchor(1_010_001, "")
                ),
            ),
            "invalid-field",
            "cycleLength.amount",
            "greater-than-zero",
        ),
        (
            "phase: a frame anchor of -96,000,001 and a bad later field (PV17)",
            phase(
                "48000",
                format!(
                    r#","cycleLength":{ONE_BAR},"anchor":{},"points":{BAD_POINTS}"#,
                    frame_anchor("-96000001")
                ),
            ),
            "invalid-field",
            "points[0].coordinate.span",
            "allowed-range",
        ),
        (
            "phase: a frame anchor of -96,000,001 alone (PV20)",
            phase(
                "48000",
                format!(
                    r#","cycleLength":{ONE_BAR},"anchor":{},"points":[]"#,
                    frame_anchor("-96000001")
                ),
            ),
            "limit-exceeded",
            "anchor",
            "pre-roll-bars",
        ),
        (
            "unphase: a coordinate anchor in bar 1,010,001 before a bad item (PV19)",
            unphase(format!(
                r#","cycleLength":{ONE_BAR},"anchor":{},"items":[{{"cycle":"0","phase":{{"numerator":"5","denominator":"2"}}}}]"#,
                coordinate_anchor(1_010_001, "")
            )),
            "limit-exceeded",
            "anchor.coordinate.bar",
            "bar-number",
        ),
        (
            "unphase: a zero cycle length before a coordinate anchor in bar 1,010,001 (PV13)",
            unphase(format!(
                r#","cycleLength":{zero},"anchor":{},"items":[]"#,
                coordinate_anchor(1_010_001, "")
            )),
            "invalid-field",
            "cycleLength.amount",
            "greater-than-zero",
        ),
        (
            "window: a first frame below the floor before an end above the endpoint (PV21)",
            window("-96000001", "96960000001"),
            "limit-exceeded",
            "window.firstFrame",
            "pre-roll-bars",
        ),
        (
            "window: an end before the first frame before the floor (PV12, PV14)",
            window("-96000002", "-96000003"),
            "invalid-field",
            "window.endFrameExclusive",
            "allowed-range",
        ),
        (
            "window: an end above the endpoint before the positions limit (PV22)",
            window("0", "96960000001"),
            "limit-exceeded",
            "window.endFrameExclusive",
            "bar-number",
        ),
        (
            "coincidence: a coordinate anchor in bar 1,010,001 alone",
            coincidence(format!(
                r#","cycleLengths":[{ONE_BAR}],"anchor":{},"count":3"#,
                coordinate_anchor(1_010_001, "")
            )),
            "limit-exceeded",
            "anchor.coordinate.bar",
            "bar-number",
        ),
        (
            "coincidence: a coordinate anchor in bar -1,000 alone",
            coincidence(format!(
                r#","cycleLengths":[{ONE_BAR}],"anchor":{},"count":3"#,
                coordinate_anchor(-1000, "")
            )),
            "limit-exceeded",
            "anchor.coordinate.bar",
            "pre-roll-bars",
        ),
        (
            "coincidence: the count limit (5,000) before a coordinate anchor in bar 1,010,001",
            coincidence(format!(
                r#","cycleLengths":[{ONE_BAR}],"anchor":{},"count":5000"#,
                coordinate_anchor(1_010_001, "")
            )),
            "limit-exceeded",
            "count",
            "coincidence-count",
        ),
        (
            "coincidence: a wrong-typed count before a coordinate anchor in bar 1,010,001",
            coincidence(format!(
                r#","cycleLengths":[{ONE_BAR}],"anchor":{},"count":"3""#,
                coordinate_anchor(1_010_001, "")
            )),
            "invalid-field",
            "count",
            "wrong-type",
        ),
        (
            "coincidence: a zero cycle length before a coordinate anchor in bar 1,010,001",
            coincidence(format!(
                r#","cycleLengths":[{zero}],"anchor":{},"count":3"#,
                coordinate_anchor(1_010_001, "")
            )),
            "invalid-field",
            "cycleLengths[0].amount",
            "greater-than-zero",
        ),
        (
            "coincidence: a coordinate anchor in bar 1,010,001 before a bad frameRounding (PV18)",
            coincidence(format!(
                r#","cycleLengths":[{ONE_BAR}],"anchor":{},"count":3,"frameRounding":"bogus""#,
                coordinate_anchor(1_010_001, "")
            )),
            "limit-exceeded",
            "anchor.coordinate.bar",
            "bar-number",
        ),
        (
            "coincidence: a frame anchor of -96,000,001 alone (derived, step 7)",
            coincidence(format!(
                r#","cycleLengths":[{ONE_BAR}],"anchor":{},"count":3"#,
                frame_anchor("-96000001")
            )),
            "limit-exceeded",
            "anchor",
            "pre-roll-bars",
        ),
        (
            "coincidence: a bad frameRounding before a frame anchor of -96,000,001 (PV17)",
            coincidence(format!(
                r#","cycleLengths":[{ONE_BAR}],"anchor":{},"count":3,"frameRounding":"bogus""#,
                frame_anchor("-96000001")
            )),
            "invalid-field",
            "frameRounding",
            "allowed-value",
        ),
    ]
}

#[test]
fn shipped_analogues_of_the_design_rows_pass_on_the_shipped_build() {
    let probes = analogues();
    assert_eq!(
        probes.len(),
        24,
        "the 16 probes of phase, unphase and window and the 8 of coincidence"
    );
    let mut failures = Vec::new();
    for (what, request, code, field, name) in probes {
        let got = seen(&answer(&request));
        let want = Seen {
            kind: "error".to_owned(),
            code: Some(code.to_owned()),
            name: Some(name.to_owned()),
            field: Some(field.to_owned()),
        };
        if got != want {
            failures.push(format!("{what}: expected {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
