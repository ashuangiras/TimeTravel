//! Tests for the 0.3 operations through `EngineApi` (contract 0.3): `locate`
//! (times to coordinates, with optional quantization to the nearest tick) and
//! `offset` (a coordinate plus a signed duration), through the dispatcher the
//! command line tool and the bridge call.
//!
//! Written before the behaviour (the project's testing contract: exact-value,
//! range-boundary and cross-surface tests come first). Until the engine answers
//! `locate` and `offset`, every test that needs an answer fails: the dispatcher
//! refuses a 0.3 request that names one of them. The recorded documents
//! (`fixtures/locate`, `fixtures/offset`, the new raw cases) are the contract's
//! own numbers, computed by an independent model; the quantization tests also
//! compare the engine with a brute-force scan of nearby ticks done here, on
//! exact 128-bit rationals, so that no result is checked against engine code.
//!
//! The typed entries are tested in `timing_typed.rs`, the exact helpers in
//! `crates/timetravel-exact/tests/exact.rs`, the independent `BigRational` model in `reference_model.rs`, and
//! the inverse pairs in `inverse.rs`.

use std::cmp::Ordering;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::Instant;

use timetravel_contract::fixtures::{
    OperationExample, parse_operation_example, parse_raw_input_case,
};
use timetravel_contract::{
    Answer, AnswerOutcome, ContractError, ContractVersion, ErrorCode, LocateResult, OffsetResult,
    Position, encode_answer, encode_answer_outcome, encode_error,
};
use timetravel_engine::api::{answer_any_encoded, answer_encoded};

const TA: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const TB: &str = r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100"#;
const TC: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000"#;
const TE: &str = r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100"#;
/// One beat span of 2,880,000 frames: every division up to 1,000,000 is
/// available (the cost tests).
const TW: &str = r#""tempo":{"value":"1","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
/// A dotted-quarter tempo: a counted note is 3/8 of a whole note, 48,000 frames,
/// so a whole note is 128,000 frames.
const TDOT: &str = r#""tempo":{"value":"60","note":"quarter","dotted":true},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

const MAX: &str = "170141183460469231731687303715884105727";
const ABOVE_MAX: &str = "170141183460469231731687303715884105728";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn locate_doc(timeline: &str, times: &[String], tail: &str) -> String {
    format!(
        r#"{{"version":"0.3","operation":"locate",{timeline},"times":[{}]{tail}}}"#,
        times.join(",")
    )
}

fn offset_doc(timeline: &str, items: &[String], tail: &str) -> String {
    format!(
        r#"{{"version":"0.3","operation":"offset",{timeline},"items":[{}]{tail}}}"#,
        items.join(",")
    )
}

fn frame(value: u64) -> String {
    format!(r#"{{"frame":"{value}"}}"#)
}

fn frame_rem(value: u64, numerator: u64, denominator: u64) -> String {
    format!(
        r#"{{"frame":"{value}","remainder":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
    )
}

fn seconds(numerator: &str, denominator: &str) -> String {
    format!(r#"{{"seconds":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#)
}

/// An offset item: from (bar, span, fraction) by `amount` of `unit`.
fn item(from: (i64, u64, &str, &str), amount: (&str, &str), unit: &str) -> String {
    format!(
        r#"{{"from":{{"bar":{},"span":{},"fraction":{{"numerator":"{}","denominator":"{}"}}}},"by":{{"amount":{{"numerator":"{}","denominator":"{}"}},"unit":"{unit}"}}}}"#,
        from.0, from.1, from.2, from.3, amount.0, amount.1
    )
}

fn run(text: &str) -> Result<Answer, ContractError> {
    answer_any_encoded(text.as_bytes())
}

fn located(text: &str) -> LocateResult {
    match run(text) {
        Ok(Answer::Locate(result)) => result,
        other => panic!("a locate result was expected, got {other:?} for {text}"),
    }
}

fn offset(text: &str) -> OffsetResult {
    match run(text) {
        Ok(Answer::Offset(result)) => result,
        other => panic!("an offset result was expected, got {other:?} for {text}"),
    }
}

fn refused(text: &str) -> ContractError {
    match run(text) {
        Err(error) => error,
        Ok(answer) => panic!("a refusal was expected, got {answer:?} for {text}"),
    }
}

fn v(text: &str) -> ContractVersion {
    ContractVersion::parse(text).expect("a version")
}

/// `(bar, span, "numerator/denominator")` of a position's coordinate.
fn coordinate(position: &Position) -> (i64, u64, String) {
    (
        position.coordinate.bar,
        position.coordinate.span,
        format!(
            "{}/{}",
            position.coordinate.fraction.numerator, position.coordinate.fraction.denominator
        ),
    )
}

fn coord(bar: i64, span: u64, fraction: &str) -> (i64, u64, String) {
    (bar, span, fraction.to_owned())
}

/// `frame + numerator/denominator` of a position's time, as text.
fn time_text(position: &Position) -> String {
    format!(
        "{}+{}/{}",
        position.time.frame, position.time.remainder.numerator, position.time.remainder.denominator
    )
}

fn fixtures_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn examples(folder: &str) -> Vec<(String, OperationExample)> {
    let mut paths: Vec<PathBuf> = fs::read_dir(fixtures_directory().join(folder))
        .expect("the fixture folder")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let text = fs::read_to_string(path).expect("a readable example");
            let example = parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a name")
                .to_owned();
            assert_eq!(stem, example.name);
            (stem, example)
        })
        .collect()
}

fn named_example(folder: &str, name: &str) -> OperationExample {
    examples(folder)
        .into_iter()
        .find(|(stem, _)| stem == name)
        .map(|(_, example)| example)
        .unwrap_or_else(|| panic!("no example {name} in {folder}"))
}

/// The raw case `name`: its input and the error it records.
fn raw_case(name: &str) -> (Vec<u8>, ContractError) {
    let path = fixtures_directory().join(format!("raw/{name}.json"));
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{name}: {error}"));
    let case = parse_raw_input_case(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
    (case.input.to_bytes(), case.expected)
}

fn assert_raw_case_is_refused_as_recorded(name: &str) {
    let (input, expected) = raw_case(name);
    let outcome = answer_any_encoded(&input);
    assert_eq!(outcome.as_ref().err(), Some(&expected), "{name}");
    assert_eq!(
        encode_answer_outcome(&outcome),
        encode_error(&expected),
        "{name}"
    );
}

// ---------------------------------------------------------------------------
// The recorded documents
// ---------------------------------------------------------------------------

#[test]
fn timing_every_locate_and_offset_fixture_gives_its_recorded_result_on_the_library() {
    for (folder, count, kind) in [("locate", 12, "locate"), ("offset", 9, "offset")] {
        let all = examples(folder);
        assert_eq!(all.len(), count, "{folder}");
        for (name, example) in all {
            let AnswerOutcome::Answer(expected) = &example.expected else {
                panic!("{name}: a success example expects a result");
            };
            let actual = run(&example.request).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            assert_eq!(
                encode_answer(&actual),
                encode_answer(expected),
                "{name}: the text of the answer"
            );
            assert_eq!(&actual, expected, "{name}: the answer as a value");
            let actual_kind = match &actual {
                Answer::Locate(_) => "locate",
                Answer::Offset(_) => "offset",
                _ => "another operation",
            };
            assert_eq!(actual_kind, kind, "{name}");
        }
    }
}

#[test]
fn timing_both_items_of_the_source_beyond_the_bound_case_reach_the_same_target() {
    let example = named_example("offset", "offset-source-beyond-bound-target-fits");
    let result = offset(&example.request);
    let [by_spans, by_frames] = result.points.as_slice() else {
        panic!("two items give two points");
    };
    // One span of the timeline is 6 x 10^13 frames, so -1/D span and
    // -60,000,000,000,000/D frames are the same distance, and both items land on
    // the start of bar 1,000,000.
    assert_eq!(by_spans, by_frames);
    assert_eq!(coordinate(by_spans), coord(1_000_000, 1, "0/1"));
    assert_eq!(time_text(by_spans), "239999760000000000000+0/1");
    assert_eq!(by_spans.elapsed_seconds.numerator, "239999760000000");
    assert_eq!(by_spans.elapsed_seconds.denominator, "1");
    assert!(result.unavailable_spans.is_empty());
    // The two amounts are the two units of the request, one item each.
    assert!(example.request.contains(r#""unit":"spans""#));
    assert!(example.request.contains(r#""unit":"frames""#));
}

#[test]
fn timing_the_source_alone_cannot_be_resolved_but_it_can_be_offset_from() {
    // The source coordinate of the case above: `resolve` of it is refused,
    // because its seconds need a numerator beyond 2^127 - 1 ...
    let timeline = r#""tempo":{"value":"0.000001","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000"#;
    let resolve = format!(
        r#"{{"version":"0.3","operation":"resolve",{timeline},"points":[{{"bar":1000000,"span":1,"fraction":{{"numerator":"1","denominator":"{MAX}"}}}}]}}"#
    );
    let error = refused(&resolve);
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.field.as_deref(), Some("points[0]"));
    // ... and the offset of 0 from the same coordinate is the same refusal,
    // because the unchanged source is then the (unrepresentable) target.
    let zero = offset_doc(
        timeline,
        &[item((1_000_000, 1, "1", MAX), ("0", "1"), "frames")],
        "",
    );
    let error = refused(&zero);
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.field.as_deref(), Some("items[0]"));
}

#[test]
fn timing_the_raw_cases_the_engine_decides_are_refused_at_their_items() {
    // Each of these is a valid request until the derived values are computed.
    for name in [
        "locate-bar-beyond-the-limit",
        "quantize-tick-beyond-the-bar-limit",
        "locate-output-beyond-bound",
        "locate-remainder-not-below-one",
        "locate-seconds-denominator-zero",
        "offset-before-origin",
        "offset-bar-beyond-the-limit",
        "offset-target-beyond-bound",
        "offset-unit-not-allowed",
    ] {
        assert_raw_case_is_refused_as_recorded(name);
    }
}

#[test]
fn timing_the_raw_cases_the_decoder_decides_are_still_refused_by_the_dispatcher() {
    for name in [
        "locate-item-form",
        "locate-negative-frame",
        "offset-amount-plus-sign",
        "offset-amount-negative-zero",
        "offset-missing-by",
        "locate-field-from-resolve",
        "operation-not-in-0-3",
        "operation-locate-in-0-1-request",
        "operation-offset-in-0-2-request",
        "grid-0-3-error-carries-0-3",
        "unsupported-version-0-9",
    ] {
        assert_raw_case_is_refused_as_recorded(name);
    }
}

#[test]
fn timing_the_bound_cases_name_the_limit_the_path_and_the_rule() {
    let (input, _) = raw_case("locate-output-beyond-bound");
    let error = answer_any_encoded(&input).expect_err("refused");
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.rule.as_deref(), Some("exact-value-bound"));
    assert_eq!(error.field.as_deref(), Some("times[0]"));
    assert_eq!(error.version, "0.3");
    let limit = error.limit.as_ref().expect("a limit");
    assert_eq!(limit.name, "exact-integer-magnitude");
    assert_eq!(limit.value, MAX);

    let (input, _) = raw_case("offset-target-beyond-bound");
    let error = answer_any_encoded(&input).expect_err("refused");
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.field.as_deref(), Some("items[0]"));
    assert_eq!(error.version, "0.3");
}

// ---------------------------------------------------------------------------
// Locate: coordinates
// ---------------------------------------------------------------------------

#[test]
fn timing_locate_answers_in_request_order_with_repeats_and_the_requests_version() {
    let text = locate_doc(TA, &[frame(48_000), frame(0), frame(48_000)], "");
    let result = located(&text);
    assert_eq!(result.version, "0.3");
    assert_eq!(result.located.len(), 3);
    assert_eq!(coordinate(&result.located[0].point), coord(1, 3, "0/1"));
    assert_eq!(coordinate(&result.located[1].point), coord(1, 1, "0/1"));
    assert_eq!(result.located[0], result.located[2]);
    // No divisions: no nearest tick, no residual, nothing unavailable, and the
    // point lists no division.
    for entry in &result.located {
        assert!(entry.nearest_tick.is_none() && entry.residual.is_none());
        assert!(entry.point.divisions.is_empty());
        assert!(entry.point.nearest_frame.is_none());
    }
    assert!(result.unavailable_spans.is_empty());
}

#[test]
fn timing_locate_of_no_times_is_valid_and_lists_the_unavailable_spans_of_its_divisions() {
    let result = located(&locate_doc(TA, &[], ""));
    assert!(result.located.is_empty() && result.unavailable_spans.is_empty());
    // Division 24,001 is too fine for every one-beat span of TA, and the list is
    // the grid's own for the same timeline and divisions.
    let result = located(&locate_doc(TA, &[], r#","divisions":[24001,6]"#));
    assert!(result.located.is_empty());
    let grid = answer_encoded(
        format!(r#"{{"version":"0.1",{TA},"startBar":1,"barCount":1,"divisions":[24001,6]}}"#)
            .as_bytes(),
    )
    .expect("a grid");
    assert_eq!(result.unavailable_spans.len(), 4);
    assert_eq!(result.unavailable_spans, grid.unavailable_spans);
}

#[test]
fn timing_locate_a_time_given_as_seconds_equals_the_same_time_given_as_frames() {
    // 1/10 second at 48 kHz is frame 4,800; 6/4 seconds (not in lowest terms) is
    // 3/2 seconds, frame 72,000, and its elapsed seconds come back reduced.
    let by_seconds = located(&locate_doc(
        TA,
        &[seconds("1", "10"), seconds("6", "4")],
        "",
    ));
    let by_frames = located(&locate_doc(TA, &[frame(4_800), frame(72_000)], ""));
    assert_eq!(by_seconds, by_frames);
    let second = &by_seconds.located[1].point;
    assert_eq!(second.elapsed_seconds.numerator, "3");
    assert_eq!(second.elapsed_seconds.denominator, "2");
    assert_eq!(
        coordinate(second),
        coord(1, 4, "0/1"),
        "72,000 starts span 4"
    );
}

#[test]
fn timing_locate_a_remainder_is_kept_exactly_and_seconds_beyond_one_bar_are_accepted() {
    // Frame 5 + 3/7: not on a frame, so the frame before and after are listed.
    let result = located(&locate_doc(TA, &[frame_rem(5, 3, 7)], ""));
    let point = &result.located[0].point;
    assert_eq!(time_text(point), "5+3/7");
    assert_eq!(point.frames, ["5", "6"]);
    assert_eq!(point.elapsed_seconds.numerator, "19");
    assert_eq!(point.elapsed_seconds.denominator, "168000");
    // A seconds amount of several bars: 7 seconds is 336,000 frames at 48 kHz,
    // three whole bars (288,000) and then 48,000 frames, the start of span 3.
    let result = located(&locate_doc(TA, &[seconds("7", "1")], ""));
    assert_eq!(
        coordinate(&result.located[0].point),
        coord(4, 3, "0/1"),
        "336,000 frames is bar 4, span 3"
    );
}

#[test]
fn timing_locate_the_last_nameable_bar_is_located_and_the_next_frame_is_refused() {
    // Bar 1,010,000 of TA starts at frame 1,009,999 x 96,000 = 96,959,904,000
    // and bar 1,010,001 at 96,960,000,000.
    let first = located(&locate_doc(TA, &[frame(96_959_904_000)], ""));
    assert_eq!(
        coordinate(&first.located[0].point),
        coord(1_010_000, 1, "0/1")
    );
    let last = located(&locate_doc(TA, &[frame(96_959_999_999)], ""));
    assert_eq!(
        coordinate(&last.located[0].point),
        coord(1_010_000, 4, "23999/24000")
    );
    let error = refused(&locate_doc(TA, &[frame(96_960_000_000)], ""));
    assert_eq!(
        error,
        ContractError::located_bar_limit("times[0]").at_version(&v("0.3"))
    );
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(
        error.limit.as_ref().map(|l| l.name.as_str()),
        Some("bar-number")
    );
}

#[test]
fn timing_locate_a_time_so_large_that_its_bar_is_beyond_any_integer_is_still_bar_number() {
    // 2^127 - 1 frames is a bar far above 1,010,000 on any timeline; the answer
    // is the limit, never an arithmetic fault.
    let error = refused(&locate_doc(TA, &[format!(r#"{{"frame":"{MAX}"}}"#)], ""));
    assert_eq!(
        error,
        ContractError::located_bar_limit("times[0]").at_version(&v("0.3"))
    );
    // On a timeline whose bar is a fraction of a frame, 2^127 - 1 seconds is a
    // bar number beyond 64 bits, and it is the same refusal.
    let tiny = r#""tempo":{"value":"999999","note":"thirty-second"},"meter":{"numerator":1,"denominator":32},"beatGrouping":[1],"sampleRate":1"#;
    let error = refused(&locate_doc(tiny, &[seconds(MAX, "1")], ""));
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(error.field.as_deref(), Some("times[0]"));
}

#[test]
fn timing_locate_nearest_frame_is_added_to_the_point_and_the_tick_when_asked() {
    let tail = r#","divisions":[7],"frameRounding":"nearest""#;
    let result = located(&locate_doc(TA, &[frame_rem(3_428, 1, 2)], tail));
    let entry = &result.located[0];
    // Frame 3,428 + 1/2 is exactly halfway between two frames: the later one.
    assert_eq!(entry.point.nearest_frame.as_deref(), Some("3429"));
    let tick = entry.nearest_tick.as_ref().expect("a tick");
    assert_eq!(coordinate(tick), coord(1, 1, "1/7"));
    assert_eq!(time_text(tick), "3428+4/7");
    assert_eq!(tick.nearest_frame.as_deref(), Some("3429"));
    assert_eq!(tick.divisions, [7]);
    assert!(entry.point.divisions.is_empty());
}

// ---------------------------------------------------------------------------
// Quantization
// ---------------------------------------------------------------------------

fn quantized(timeline: &str, divisions: &str, time: &str) -> (Position, Position, String) {
    let tail = format!(r#","divisions":{divisions}"#);
    let result = located(&locate_doc(timeline, &[time.to_owned()], &tail));
    let entry = result.located.into_iter().next().expect("one entry");
    let tick = entry.nearest_tick.expect("a nearest tick");
    let residual = entry.residual.expect("a residual");
    (
        entry.point,
        tick,
        format!("{}/{}", residual.numerator, residual.denominator),
    )
}

#[test]
fn timing_quantize_a_tie_goes_to_the_later_tick_and_its_residual_is_negative() {
    // TA, 5 and 6: the ticks 4,000 and 4,800; 4,400 is exactly between them.
    let (point, tick, residual) = quantized(TA, "[5,6]", &frame(4_400));
    assert_eq!(coordinate(&point), coord(1, 1, "11/60"));
    assert_eq!(coordinate(&tick), coord(1, 1, "1/5"));
    assert_eq!(time_text(&tick), "4800+0/1");
    assert_eq!(residual, "-400/1");
    // One frame either side of the tie: the nearer tick, and the sign follows.
    let (_, tick, residual) = quantized(TA, "[5,6]", &frame(4_399));
    assert_eq!(coordinate(&tick), coord(1, 1, "1/6"));
    assert_eq!(residual, "399/1");
    let (_, tick, residual) = quantized(TA, "[5,6]", &frame(4_401));
    assert_eq!(coordinate(&tick), coord(1, 1, "1/5"));
    assert_eq!(residual, "-399/1");
}

#[test]
fn timing_quantize_a_tick_quantizes_to_itself_with_residual_zero() {
    // The ticks of {5, 6} in span 1 of TA: 0, 4,000, 4,800, 8,000, 9,600, ...
    for (time, expected, divisions) in [
        (0, coord(1, 1, "0/1"), vec![5, 6]),
        (4_000, coord(1, 1, "1/6"), vec![6]),
        (9_600, coord(1, 1, "2/5"), vec![5]),
        (24_000, coord(1, 2, "0/1"), vec![5, 6]),
        (95_999, coord(1, 4, "23999/24000"), vec![24_000]),
    ] {
        let list: Vec<String> = divisions.iter().map(ToString::to_string).collect();
        let (point, tick, residual) = quantized(TA, &format!("[{}]", list.join(",")), &frame(time));
        assert_eq!(coordinate(&tick), expected, "frame {time}");
        assert_eq!(coordinate(&point), expected, "frame {time}");
        assert_eq!(point.time, tick.time);
        assert_eq!(residual, "0/1", "frame {time}");
        // The tick lists the requested divisions that reach it.
        assert!(!tick.divisions.is_empty() || time == 0);
    }
    // A tick between frames is itself: 1/7 of the first beat, 24,000/7 frames.
    let (_, tick, residual) = quantized(TA, "[7]", &frame_rem(3_428, 4, 7));
    assert_eq!(coordinate(&tick), coord(1, 1, "1/7"));
    assert_eq!(residual, "0/1");
}

#[test]
fn timing_quantize_the_nearest_tick_may_be_in_the_next_span_or_the_next_bar() {
    // Division 3: the ticks of span 1 are at 0, 8,000 and 16,000; the next span
    // starts at 24,000. Frame 23,000 is 1,000 from it and 7,000 from 16,000.
    let (point, tick, residual) = quantized(TA, "[3]", &frame(23_000));
    assert_eq!(coordinate(&point), coord(1, 1, "23/24"));
    assert_eq!(coordinate(&tick), coord(1, 2, "0/1"));
    assert_eq!(residual, "-1000/1");
    // Division 1: only span starts. Frame 95,000 is 1,000 before the bar line,
    // the next tick is the start of bar 2.
    let (_, tick, residual) = quantized(TA, "[1]", &frame(95_000));
    assert_eq!(coordinate(&tick), coord(2, 1, "0/1"));
    assert_eq!(time_text(&tick), "96000+0/1");
    assert_eq!(residual, "-1000/1");
    // And a time just after a bar line has the bar line as its nearest tick,
    // with a positive residual.
    let (_, tick, residual) = quantized(TA, "[1]", &frame(96_010));
    assert_eq!(coordinate(&tick), coord(2, 1, "0/1"));
    assert_eq!(residual, "10/1");
}

#[test]
fn timing_quantize_spans_with_no_available_division_are_skipped_in_both_directions() {
    // TC, division 30,000: available only in span 3 (36,000 frames). A time in
    // span 1 of bar 1 has no tick before it: the first tick after it.
    let (_, tick, residual) = quantized(TC, "[30000]", &frame(100));
    assert_eq!(coordinate(&tick), coord(1, 3, "0/1"));
    assert_eq!(residual, "-47900/1");
    // A time in span 1 of bar 2 (frame 84,100): the last tick of span 3 of
    // bar 1 is at 83,998 + 4/5, 101 + 1/5 frames before it, and the next is the
    // start of span 3 of bar 2 at 132,000: the earlier one is nearer.
    let (point, tick, residual) = quantized(TC, "[30000]", &frame(84_100));
    assert_eq!(coordinate(&point).0, 2);
    assert_eq!(coordinate(&tick), coord(1, 3, "29999/30000"));
    assert_eq!(time_text(&tick), "83998+4/5");
    assert_eq!(residual, "506/5");
    // The unavailable spans are listed once each, as the grid lists them.
    let result = located(&locate_doc(TC, &[frame(100)], r#","divisions":[30000]"#));
    let spans: Vec<(u64, u64)> = result
        .unavailable_spans
        .iter()
        .map(|entry| (entry.division, entry.span))
        .collect();
    assert_eq!(spans, [(30_000, 1), (30_000, 2)]);
}

#[test]
fn timing_quantize_with_no_division_available_anywhere_gives_neither_tick_nor_residual() {
    let result = located(&locate_doc(TA, &[frame(4_800)], r#","divisions":[24001]"#));
    let entry = &result.located[0];
    assert_eq!(coordinate(&entry.point), coord(1, 1, "1/5"));
    assert!(entry.point.divisions.is_empty());
    assert!(entry.nearest_tick.is_none() && entry.residual.is_none());
    assert_eq!(result.unavailable_spans.len(), 4);
    // Mixed: 24,001 is unavailable but 6 is not, so every time has a tick.
    let result = located(&locate_doc(
        TA,
        &[frame(4_800)],
        r#","divisions":[24001,6]"#,
    ));
    assert!(result.located[0].nearest_tick.is_some());
    assert_eq!(result.unavailable_spans.len(), 4);
}

#[test]
fn timing_quantize_the_true_nearest_tick_in_bar_1010001_is_the_bar_number_limit() {
    let end = 73_075_078_125_u64; // the start of bar 1,010,001 of TE
    // One frame before the end: the true nearest tick is the start of bar
    // 1,010,001, which cannot be named. It is not replaced by a farther tick.
    let error = refused(&locate_doc(TE, &[frame(end - 1)], r#","divisions":[1]"#));
    assert_eq!(
        error,
        ContractError::tick_bar_limit("times[0]").at_version(&v("0.3"))
    );
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(error.field.as_deref(), Some("times[0]"));
    assert_eq!(
        error.limit.as_ref().map(|l| l.name.as_str()),
        Some("bar-number")
    );
    // Without divisions the same time is located without error.
    let result = located(&locate_doc(TE, &[frame(end - 1)], ""));
    assert_eq!(coordinate(&result.located[0].point).0, 1_010_000);
    // 20,000 frames earlier the nearest tick is the start of span 3 of bar
    // 1,010,000, 31,007.8125 frames before the end: a valid answer.
    let (_, tick, residual) = quantized(TE, "[1]", &frame(end - 20_001));
    assert_eq!(coordinate(&tick), coord(1_010_000, 3, "0/1"));
    assert_eq!(residual, "176109/16");
}

#[test]
fn timing_quantize_a_failing_time_is_named_by_its_index_and_the_lowest_index_wins() {
    let end = 73_075_078_125_u64;
    let times = [frame(0), frame(end - 1), frame(end)];
    // Item 1 fails at its tick and item 2 at its own bar: item 1 is reported.
    let error = refused(&locate_doc(TE, &times, r#","divisions":[1]"#));
    assert_eq!(error.field.as_deref(), Some("times[1]"));
    // Without divisions, item 1 is fine and item 2 is the first failure.
    let error = refused(&locate_doc(TE, &times, ""));
    assert_eq!(error.field.as_deref(), Some("times[2]"));
    assert_eq!(
        error,
        ContractError::located_bar_limit("times[2]").at_version(&v("0.3"))
    );
}

// --- the brute-force scan -----------------------------------------------------------

/// An exact rational on 128-bit integers, enough for the timelines used here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Q {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Q {
    fn new(n: i128, d: i128) -> Self {
        assert!(d != 0);
        let g = gcd(n, d).max(1);
        let sign = if d < 0 { -1 } else { 1 };
        Self {
            n: sign * n / g,
            d: sign * d / g,
        }
    }

    fn int(n: i128) -> Self {
        Self::new(n, 1)
    }

    fn add(self, other: Self) -> Self {
        Self::new(self.n * other.d + other.n * self.d, self.d * other.d)
    }

    fn sub(self, other: Self) -> Self {
        Self::new(self.n * other.d - other.n * self.d, self.d * other.d)
    }

    fn mul(self, other: Self) -> Self {
        Self::new(self.n * other.n, self.d * other.d)
    }

    fn text(self) -> String {
        format!("{}/{}", self.n, self.d)
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Q {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.n * other.d).cmp(&(other.n * self.d))
    }
}

/// A timeline as exact span lengths, for the brute-force scan.
struct Plan {
    text: &'static str,
    spans: Vec<Q>,
}

impl Plan {
    fn bar(&self) -> Q {
        self.spans
            .iter()
            .fold(Q::int(0), |sum, span| sum.add(*span))
    }

    fn start_of(&self, index: usize) -> Q {
        self.spans[..index]
            .iter()
            .fold(Q::int(0), |sum, span| sum.add(*span))
    }

    fn time(&self, bar: i128, index: usize, fraction: Q) -> Q {
        Q::int(bar - 1)
            .mul(self.bar())
            .add(self.start_of(index))
            .add(fraction.mul(self.spans[index]))
    }
}

fn plans() -> Vec<Plan> {
    let quarter_ta = Q::int(24_000);
    let quarter_tb = Q::new(165_375, 8); // 60 x 44,100 / 128 = 20,671.875
    let eighth_tb = Q::new(165_375, 16);
    vec![
        Plan {
            text: TA,
            spans: vec![quarter_ta; 4],
        },
        Plan {
            text: TB,
            spans: vec![quarter_tb; 4],
        },
        Plan {
            text: TC,
            spans: vec![Q::int(24_000), Q::int(24_000), Q::int(36_000)],
        },
        Plan {
            text: TE,
            spans: vec![
                eighth_tb.mul(Q::int(2)),
                eighth_tb.mul(Q::int(2)),
                eighth_tb.mul(Q::int(3)),
            ],
        },
    ]
}

/// Every tick of `divisions` in bars `from..=to`, as (time, bar, span, fraction).
fn ticks(plan: &Plan, divisions: &[i128], from: i128, to: i128) -> Vec<(Q, i128, usize, Q)> {
    let mut found = Vec::new();
    for bar in from.max(1)..=to {
        for (index, length) in plan.spans.iter().enumerate() {
            for &division in divisions {
                // Available: the step is at least one frame.
                if Q::new(length.n, length.d * division) < Q::int(1) {
                    continue;
                }
                for step in 0..division {
                    let fraction = Q::new(step, division);
                    found.push((plan.time(bar, index, fraction), bar, index, fraction));
                }
            }
        }
    }
    found
}

/// The nearest tick by exact distance, the later one on a tie: the answer the
/// contract specifies, found by scanning every tick of the nearby bars.
fn brute_nearest(plan: &Plan, divisions: &[i128], time: Q) -> Option<(i128, usize, Q, Q)> {
    let bar = time.mul(Q::new(plan.bar().d, plan.bar().n));
    let bar = bar.n.div_euclid(bar.d) + 1;
    let mut best: Option<(Q, Q, i128, usize, Q)> = None; // (distance, tick time, ...)
    for (tick_time, tick_bar, index, fraction) in ticks(plan, divisions, bar - 2, bar + 2) {
        let distance = if tick_time >= time {
            tick_time.sub(time)
        } else {
            time.sub(tick_time)
        };
        let better = match &best {
            None => true,
            Some((best_distance, best_time, ..)) => {
                distance < *best_distance || (distance == *best_distance && tick_time > *best_time)
            }
        };
        if better {
            best = Some((distance, tick_time, tick_bar, index, fraction));
        }
    }
    best.map(|(_, tick_time, bar, index, fraction)| (bar, index, fraction, time.sub(tick_time)))
}

fn time_json(time: Q) -> String {
    let whole = time.n.div_euclid(time.d);
    let rest = Q::new(time.n - whole * time.d, time.d);
    if rest.n == 0 {
        format!(r#"{{"frame":"{whole}"}}"#)
    } else {
        format!(
            r#"{{"frame":"{whole}","remainder":{{"numerator":"{}","denominator":"{}"}}}}"#,
            rest.n, rest.d
        )
    }
}

#[test]
fn timing_quantize_equals_a_brute_force_scan_of_the_nearby_ticks() {
    let divisions_sets: [&[i128]; 7] = [&[1], &[2], &[3], &[5, 6], &[4], &[7], &[24, 5]];
    let mut compared = 0;
    for plan in plans() {
        let bar = plan.bar();
        // Times near the origin, near span and bar boundaries, at ties and at
        // places between frames, in bars 1 to 4.
        let mut times = vec![Q::int(0), Q::new(1, 3), Q::int(1), Q::new(1, 2)];
        for bar_number in 1..=3_i128 {
            for index in 0..plan.spans.len() {
                let start = plan.time(bar_number, index, Q::int(0));
                for offset in [
                    Q::int(-2),
                    Q::new(-1, 2),
                    Q::new(-1, 7),
                    Q::int(0),
                    Q::new(1, 7),
                    Q::int(1),
                    Q::new(11, 3),
                    Q::int(100),
                    Q::new(12_345, 7),
                ] {
                    let time = start.add(offset);
                    if time >= Q::int(0) {
                        times.push(time);
                    }
                }
            }
        }
        times.push(bar.mul(Q::int(3)).sub(Q::new(1, 2)));
        for divisions in divisions_sets {
            let list: Vec<String> = divisions.iter().map(ToString::to_string).collect();
            let tail = format!(r#","divisions":[{}]"#, list.join(","));
            // One request for all the times, so the answers also keep their order.
            let docs: Vec<String> = times.iter().map(|time| time_json(*time)).collect();
            let result = located(&locate_doc(plan.text, &docs, &tail));
            assert_eq!(result.located.len(), times.len());
            for (time, entry) in times.iter().zip(&result.located) {
                let expected = brute_nearest(&plan, divisions, *time);
                let label = format!("{} {divisions:?} at {}", plan.text, time.text());
                match (expected, &entry.nearest_tick, &entry.residual) {
                    (Some((bar, index, fraction, residual)), Some(tick), Some(got)) => {
                        assert_eq!(
                            coordinate(tick),
                            (
                                i64::try_from(bar).expect("a bar"),
                                u64::try_from(index + 1).expect("a span"),
                                fraction.text()
                            ),
                            "{label}"
                        );
                        assert_eq!(
                            format!("{}/{}", got.numerator, got.denominator),
                            residual.text(),
                            "{label}"
                        );
                        compared += 1;
                    }
                    (None, None, None) => {}
                    other => panic!("{label}: the scan and the engine disagree: {other:?}"),
                }
            }
        }
    }
    assert!(compared > 2_000, "only {compared} quantizations compared");
}

// ---------------------------------------------------------------------------
// Offset
// ---------------------------------------------------------------------------

#[test]
fn timing_offset_all_five_units_agree_where_they_describe_the_same_distance() {
    // On TA a span is 24,000 frames, half a second, a quarter of a whole note
    // and a quarter of a bar.
    let from = (1, 1, "0", "1");
    let items = [
        item(from, ("24000", "1"), "frames"),
        item(from, ("1", "2"), "seconds"),
        item(from, ("1", "4"), "whole-notes"),
        item(from, ("1", "4"), "bars"),
        item(from, ("1", "1"), "spans"),
    ];
    let result = offset(&offset_doc(TA, &items, ""));
    assert_eq!(result.version, "0.3");
    assert_eq!(result.points.len(), 5);
    for point in &result.points {
        assert_eq!(coordinate(point), coord(1, 2, "0/1"));
        assert_eq!(time_text(point), "24000+0/1");
    }
    // From the middle of span 2 (frame 36,000), by 60,000 frames: 5/4 second,
    // 5/8 of a whole note, 5/8 of a bar and two and a half spans. All land on
    // the bar line, frame 96,000.
    let from = (1, 2, "1", "2");
    let items = [
        item(from, ("60000", "1"), "frames"),
        item(from, ("5", "4"), "seconds"),
        item(from, ("5", "8"), "whole-notes"),
        item(from, ("5", "8"), "bars"),
        item(from, ("5", "2"), "spans"),
    ];
    let result = offset(&offset_doc(TA, &items, ""));
    for point in &result.points {
        assert_eq!(
            coordinate(point),
            coord(2, 1, "0/1"),
            "frame 36,000 + 60,000"
        );
        assert_eq!(time_text(point), "96000+0/1");
    }
}

#[test]
fn timing_offset_the_units_agree_on_a_dotted_tempo_and_an_uneven_meter_in_whole_notes_and_bars() {
    // Dotted quarter tempo: a whole note is 128,000 frames, so half a whole note
    // is 64,000 frames, span 3 of a bar of four 32,000-frame spans.
    let result = offset(&offset_doc(
        TDOT,
        &[
            item((1, 1, "0", "1"), ("1", "2"), "whole-notes"),
            item((1, 1, "0", "1"), ("64000", "1"), "frames"),
            item((1, 1, "0", "1"), ("2", "1"), "spans"),
            item((1, 1, "0", "1"), ("1", "2"), "bars"),
            item((1, 1, "0", "1"), ("4", "3"), "seconds"),
        ],
        "",
    ));
    for point in &result.points[..4] {
        assert_eq!(coordinate(point), coord(1, 3, "0/1"));
        assert_eq!(time_text(point), "64000+0/1");
    }
    // 4/3 second is 64,000 frames at 48 kHz too.
    assert_eq!(coordinate(&result.points[4]), coord(1, 3, "0/1"));
    // TC is 7/8 grouped 2+2+3: one whole note is 96,000 frames, a bar 84,000.
    let result = offset(&offset_doc(
        TC,
        &[
            item((1, 1, "0", "1"), ("1", "1"), "whole-notes"),
            item((1, 1, "0", "1"), ("96000", "1"), "frames"),
            item((1, 1, "0", "1"), ("8", "7"), "bars"),
        ],
        "",
    ));
    for point in &result.points {
        // Bar 2 starts at 84,000: 96,000 is 12,000 into its 24,000-frame span 1.
        assert_eq!(coordinate(point), coord(2, 1, "1/2"));
        assert_eq!(time_text(point), "96000+0/1");
    }
}

#[test]
fn timing_offset_the_dotted_eighth_over_a_beat_lands_in_the_next_span() {
    // 3/16 of a whole note is a dotted eighth, 18,000 frames at 120 BPM in 4/4.
    let result = offset(&offset_doc(
        TA,
        &[
            item((1, 1, "3", "4"), ("3", "16"), "whole-notes"),
            item((1, 1, "0", "1"), ("3", "16"), "whole-notes"),
        ],
        "",
    ));
    assert_eq!(coordinate(&result.points[0]), coord(1, 2, "1/2"));
    assert_eq!(time_text(&result.points[0]), "36000+0/1");
    assert_eq!(result.points[0].elapsed_seconds.numerator, "3");
    assert_eq!(result.points[0].elapsed_seconds.denominator, "4");
    assert_eq!(coordinate(&result.points[1]), coord(1, 1, "3/4"));
}

#[test]
fn timing_offset_spans_count_in_uneven_meter_and_keep_the_fraction() {
    // TC: spans of 24,000, 24,000 and 36,000 frames. One span from (1,3,1/2) is
    // (2,1,1/2): it moves 18,000 + 12,000 frames.
    let result = offset(&offset_doc(
        TC,
        &[
            item((1, 3, "1", "2"), ("1", "1"), "spans"),
            item((1, 1, "0", "1"), ("3", "2"), "spans"),
            item((1, 1, "0", "1"), ("7", "2"), "spans"),
            item((1, 3, "1", "2"), ("-5", "2"), "spans"),
        ],
        "",
    ));
    let times: Vec<String> = result.points.iter().map(time_text).collect();
    assert_eq!(coordinate(&result.points[0]), coord(2, 1, "1/2"));
    assert_eq!(times[0], "96000+0/1");
    assert_eq!(coordinate(&result.points[1]), coord(1, 2, "1/2"));
    assert_eq!(times[1], "36000+0/1");
    assert_eq!(coordinate(&result.points[2]), coord(2, 1, "1/2"));
    // Back two and a half spans from the middle of span 3: the start of bar 1,
    // span 1, so the origin: (1,1,0).
    assert_eq!(coordinate(&result.points[3]), coord(1, 1, "0/1"));
    assert_eq!(times[3], "0+0/1");
}

#[test]
fn timing_offset_landing_on_the_origin_is_valid_and_before_it_is_before_origin() {
    let from = (1, 2, "0", "1");
    let ok = offset(&offset_doc(
        TA,
        &[item(from, ("-24000", "1"), "frames")],
        "",
    ));
    assert_eq!(coordinate(&ok.points[0]), coord(1, 1, "0/1"));
    assert_eq!(time_text(&ok.points[0]), "0+0/1");
    // One frame more is before the start of bar 1, beat 1: never clamped, and
    // reported at the amount that moved it.
    let error = refused(&offset_doc(
        TA,
        &[item(from, ("-24001", "1"), "frames")],
        "",
    ));
    assert_eq!(
        error,
        ContractError::before_origin("items[0].by").at_version(&v("0.3"))
    );
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.rule.as_deref(), Some("before-origin"));
    assert_eq!(error.field.as_deref(), Some("items[0].by"));
    // The same in spans (one and a bit spans back from the start of span 2) and
    // in each other unit.
    for (amount, unit) in [
        (("-1001", "1000"), "spans"),
        (("-5001", "10000"), "seconds"),
        (("-1", "3"), "bars"),
        (("-1", "3"), "whole-notes"),
    ] {
        let error = refused(&offset_doc(TA, &[item(from, amount, unit)], ""));
        assert_eq!(
            error.rule.as_deref(),
            Some("before-origin"),
            "{amount:?} {unit}"
        );
        assert_eq!(error.field.as_deref(), Some("items[0].by"));
    }
}

#[test]
fn timing_offset_a_target_above_bar_1010000_is_bar_number_at_the_amount() {
    let from = (1, 1, "0", "1");
    // 1,009,999 bars is the last valid landing (a recorded fixture); one more is not.
    let ok = offset(&offset_doc(TA, &[item(from, ("1009999", "1"), "bars")], ""));
    assert_eq!(coordinate(&ok.points[0]), coord(1_010_000, 1, "0/1"));
    for (amount, unit) in [
        (("1010000", "1"), "bars"),
        (("4040000", "1"), "spans"),
        (("96960000000", "1"), "frames"),
        (("2020000", "1"), "seconds"),
        (("1010000", "1"), "whole-notes"),
    ] {
        let error = refused(&offset_doc(TA, &[item(from, amount, unit)], ""));
        assert_eq!(
            error,
            ContractError::offset_bar_limit("items[0].by").at_version(&v("0.3")),
            "{amount:?} {unit}"
        );
        assert_eq!(error.code, ErrorCode::LimitExceeded);
        assert_eq!(
            error.limit.as_ref().map(|l| l.name.as_str()),
            Some("bar-number")
        );
    }
}

#[test]
fn timing_offset_an_unrepresentable_target_is_named_at_the_item() {
    assert_raw_case_is_refused_as_recorded("offset-target-beyond-bound");
    let (input, _) = raw_case("offset-target-beyond-bound");
    let error = answer_any_encoded(&input).expect_err("refused");
    assert_eq!(error.field.as_deref(), Some("items[0]"));
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
}

#[test]
fn timing_offset_divisions_decide_each_targets_members_and_add_no_points() {
    let from = (1, 1, "0", "1");
    let items = [
        item(from, ("1", "3"), "spans"),
        item(from, ("1", "4"), "spans"),
        item(from, ("1", "5"), "spans"),
    ];
    let tail = r#","divisions":[3,4,24001],"frameRounding":"nearest""#;
    let result = offset(&offset_doc(TA, &items, tail));
    assert_eq!(result.points.len(), 3);
    assert_eq!(result.points[0].divisions, [3]);
    assert_eq!(result.points[1].divisions, [4]);
    assert!(result.points[2].divisions.is_empty());
    assert_eq!(result.points[0].nearest_frame.as_deref(), Some("8000"));
    assert_eq!(result.unavailable_spans.len(), 4);
}

#[test]
fn timing_offset_unreduced_amounts_are_accepted_and_the_target_is_reduced() {
    // -6/16 whole notes is -3/8: 36,000 frames back from the start of bar 2.
    let result = offset(&offset_doc(
        TA,
        &[item((2, 1, "0", "1"), ("-6", "16"), "whole-notes")],
        "",
    ));
    assert_eq!(coordinate(&result.points[0]), coord(1, 3, "1/2"));
    // An unreduced `from` fraction is accepted too (2/14 is 1/7).
    let result = offset(&offset_doc(
        TA,
        &[item((1, 1, "2", "14"), ("0", "7"), "frames")],
        "",
    ));
    assert_eq!(coordinate(&result.points[0]), coord(1, 1, "1/7"));
}

#[test]
fn timing_offset_of_zero_is_the_identity_in_every_unit() {
    for unit in ["frames", "seconds", "whole-notes", "bars", "spans"] {
        for timeline in [TA, TB, TC, TE] {
            let from = (7, 2, "3", "11");
            let result = offset(&offset_doc(timeline, &[item(from, ("0", "1"), unit)], ""));
            assert_eq!(
                coordinate(&result.points[0]),
                coord(7, 2, "3/11"),
                "{unit} on {timeline}"
            );
        }
    }
}

#[test]
fn timing_offset_composes_when_both_targets_are_valid_outputs() {
    // a then b equals a + b, in each unit, on an uneven meter at 128 BPM.
    for (unit, a, b) in [
        ("frames", ("12345", "7"), ("-999", "13")),
        ("seconds", ("3", "7"), ("-1", "11")),
        ("whole-notes", ("5", "8"), ("-1", "3")),
        ("bars", ("2", "3"), ("1", "5")),
        ("spans", ("7", "3"), ("-1", "2")),
    ] {
        let first = offset(&offset_doc(TE, &[item((5, 2, "1", "3"), a, unit)], ""));
        let p = &first.points[0];
        let (bar, span) = (p.coordinate.bar, p.coordinate.span);
        let numerator = p.coordinate.fraction.numerator.clone();
        let denominator = p.coordinate.fraction.denominator.clone();
        let second = offset(&offset_doc(
            TE,
            &[item((bar, span, &numerator, &denominator), b, unit)],
            "",
        ));
        // The combined amount: a/b + c/d.
        let (an, ad): (i128, i128) = (a.0.parse().expect("n"), a.1.parse().expect("d"));
        let (bn, bd): (i128, i128) = (b.0.parse().expect("n"), b.1.parse().expect("d"));
        let combined = Q::new(an, ad).add(Q::new(bn, bd));
        let (cn, cd) = (combined.n.to_string(), combined.d.to_string());
        let direct = offset(&offset_doc(
            TE,
            &[item((5, 2, "1", "3"), (&cn, &cd), unit)],
            "",
        ));
        assert_eq!(second.points[0], direct.points[0], "{unit}");
    }
}

#[test]
fn timing_offset_then_locate_returns_the_target_time_and_locate_then_offset_returns_the_coordinate()
{
    // Offset gives a target with its time; locating that time gives the target.
    let result = offset(&offset_doc(
        TE,
        &[item((3, 3, "2", "9"), ("12345", "7"), "frames")],
        "",
    ));
    let target = &result.points[0];
    let time = format!(
        r#"{{"frame":"{}","remainder":{{"numerator":"{}","denominator":"{}"}}}}"#,
        target.time.frame, target.time.remainder.numerator, target.time.remainder.denominator
    );
    let again = located(&locate_doc(TE, &[time], ""));
    assert_eq!(again.located[0].point.coordinate, target.coordinate);
    assert_eq!(again.located[0].point.time, target.time);
    // And an offset of 0 of a located coordinate is that coordinate.
    let c = &again.located[0].point.coordinate;
    let back = offset(&offset_doc(
        TE,
        &[item(
            (
                c.bar,
                c.span,
                &c.fraction.numerator,
                &c.fraction.denominator,
            ),
            ("0", "1"),
            "frames",
        )],
        "",
    ));
    assert_eq!(back.points[0].coordinate, *c);
}

// ---------------------------------------------------------------------------
// Value checks and the check order
// ---------------------------------------------------------------------------

#[test]
fn timing_locate_value_checks_name_their_own_paths() {
    let v3 = v("0.3");
    // A frame above the bound is refused at its own path, never narrowed.
    let error = refused(&locate_doc(
        TA,
        &[frame(0), format!(r#"{{"frame":"{ABOVE_MAX}"}}"#)],
        "",
    ));
    assert_eq!(
        error,
        ContractError::unrepresentable_at("times[1].frame").at_version(&v3)
    );
    // A remainder that is not below 1, then a denominator of 0, then a
    // component above the bound.
    let error = refused(&locate_doc(TA, &[frame_rem(5, 7, 7)], ""));
    assert_eq!(
        error,
        ContractError::fraction_range("times[0].remainder").at_version(&v3)
    );
    let error = refused(&locate_doc(
        TA,
        &[frame_rem(5, 0, 7), frame_rem(5, 1, 0)],
        "",
    ));
    assert_eq!(
        error,
        ContractError::denominator_positive("times[1].remainder.denominator").at_version(&v3)
    );
    let error = refused(&locate_doc(
        TA,
        &[format!(
            r#"{{"frame":"5","remainder":{{"numerator":"1","denominator":"{ABOVE_MAX}"}}}}"#
        )],
        "",
    ));
    assert_eq!(
        error,
        ContractError::unrepresentable_at("times[0].remainder.denominator").at_version(&v3)
    );
    // A seconds fraction: zero denominator and a numerator above the bound; there
    // is no upper range for seconds.
    let error = refused(&locate_doc(TA, &[seconds("1", "0")], ""));
    assert_eq!(
        error,
        ContractError::denominator_positive("times[0].seconds.denominator").at_version(&v3)
    );
    let error = refused(&locate_doc(TA, &[seconds(ABOVE_MAX, "1")], ""));
    assert_eq!(
        error,
        ContractError::unrepresentable_at("times[0].seconds.numerator").at_version(&v3)
    );
    let ok = located(&locate_doc(TA, &[seconds("5", "3")], ""));
    assert_eq!(coordinate(&ok.located[0].point), coord(1, 4, "1/3"));
}

#[test]
fn timing_offset_value_checks_name_their_own_paths() {
    let v3 = v("0.3");
    let from = (1, 1, "0", "1");
    // The unit.
    let error = refused(&offset_doc(TA, &[item(from, ("1", "1"), "beats")], ""));
    assert_eq!(
        error,
        ContractError::allowed_value("items[0].by.unit").at_version(&v3)
    );
    // The amount: a zero denominator and a numerator above the bound, signed.
    let error = refused(&offset_doc(TA, &[item(from, ("1", "0"), "frames")], ""));
    assert_eq!(
        error,
        ContractError::denominator_positive("items[0].by.amount.denominator").at_version(&v3)
    );
    for amount in [ABOVE_MAX.to_owned(), format!("-{ABOVE_MAX}")] {
        let error = refused(&offset_doc(TA, &[item(from, (&amount, "1"), "frames")], ""));
        assert_eq!(
            error,
            ContractError::unrepresentable_at("items[0].by.amount.numerator").at_version(&v3),
            "{amount}"
        );
    }
    let error = refused(&offset_doc(
        TA,
        &[item(from, ("1", ABOVE_MAX), "frames")],
        "",
    ));
    assert_eq!(
        error,
        ContractError::unrepresentable_at("items[0].by.amount.denominator").at_version(&v3)
    );
    // The `from` coordinate: bar, span (against the meter), fraction.
    let error = refused(&offset_doc(
        TA,
        &[item((1_010_001, 1, "0", "1"), ("0", "1"), "frames")],
        "",
    ));
    assert_eq!(
        error,
        ContractError::bar_number_limit("items[0].from.bar").at_version(&v3)
    );
    let error = refused(&offset_doc(
        TA,
        &[item((1, 5, "0", "1"), ("0", "1"), "frames")],
        "",
    ));
    assert_eq!(
        error,
        ContractError::span_range("items[0].from.span", 4).at_version(&v3)
    );
    let error = refused(&offset_doc(
        TA,
        &[item((1, 1, "3", "3"), ("0", "1"), "frames")],
        "",
    ));
    assert_eq!(
        error,
        ContractError::fraction_range("items[0].from.fraction").at_version(&v3)
    );
}

#[test]
fn timing_the_value_checks_of_an_item_come_in_the_contracts_order_and_item_by_item() {
    let v3 = v("0.3");
    // One item with a bad `from` bar and a bad unit: the coordinate comes first.
    let both = item((0, 1, "0", "1"), ("1", "1"), "beats");
    let error = refused(&offset_doc(TA, &[both], ""));
    assert_eq!(
        error,
        ContractError::positive_whole_number("items[0].from.bar").at_version(&v3)
    );
    // A bad amount and a bad unit: the amount comes first.
    let both = item((1, 1, "0", "1"), ("1", "0"), "beats");
    let error = refused(&offset_doc(TA, &[both], ""));
    assert_eq!(
        error.field.as_deref(),
        Some("items[0].by.amount.denominator")
    );
    // Two bad items: the lowest index is reported, whatever either one's fault.
    let bad_late = item((1, 1, "0", "1"), ("1", "1"), "beats");
    let bad_early = item((1, 9, "0", "1"), ("1", "1"), "frames");
    let error = refused(&offset_doc(
        TA,
        &[
            item((1, 1, "0", "1"), ("0", "1"), "frames"),
            bad_early,
            bad_late,
        ],
        "",
    ));
    assert_eq!(error.field.as_deref(), Some("items[1].from.span"));
}

#[test]
fn timing_the_entry_count_is_judged_before_any_entry_and_counts_times_and_items() {
    let v3 = v("0.3");
    // 10,001 times, the first of them above the bound: the count is refused
    // first, before any entry's value is judged.
    let times: Vec<String> = std::iter::once(format!(r#"{{"frame":"{ABOVE_MAX}"}}"#))
        .chain((0..10_000).map(|_| frame(0)))
        .collect();
    let error = refused(&locate_doc(TA, &times, ""));
    assert_eq!(
        error,
        ContractError::entries_per_request("times").at_version(&v3)
    );
    assert_eq!(
        error.limit.as_ref().map(|l| l.name.as_str()),
        Some("points-per-request")
    );
    // 10,000 times are accepted.
    let ok = located(&locate_doc(TA, &times[1..], ""));
    assert_eq!(ok.located.len(), 10_000);
    // The same for items on the typed path (`timing_typed.rs`). On the wire the
    // encoded byte cap binds first: an offset item is at least 142 bytes, so
    // 10,001 of them are over 1,048,576 bytes and are refused as `request-bytes`
    // before any entry is read (decision C3: the two caps are distinct).
    let items: Vec<String> = (0..10_001)
        .map(|_| item((1, 1, "0", "1"), ("0", "1"), "frames"))
        .collect();
    let error = refused(&offset_doc(TA, &items, ""));
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(
        error.limit.as_ref().map(|l| l.name.as_str()),
        Some("request-bytes")
    );
    assert_eq!(
        error.version, "0.1",
        "found before any version is identified"
    );
    // 6,000 items fit under the byte cap and are all answered.
    let ok = offset(&offset_doc(TA, &items[..6_000], ""));
    assert_eq!(ok.points.len(), 6_000);
}

#[test]
fn timing_the_timeline_fields_are_checked_before_the_operations_fields_and_divisions_last() {
    let v3 = v("0.3");
    // A bad tempo and a bad time: the tempo first.
    let doc = format!(
        r#"{{"version":"0.3","operation":"locate","tempo":{{"value":"abc","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000,"times":[{{"frame":"{ABOVE_MAX}"}}]}}"#
    );
    assert_eq!(refused(&doc), ContractError::tempo_text().at_version(&v3));
    // A bad time and a bad division: the time first.
    let doc = locate_doc(
        TA,
        &[format!(r#"{{"frame":"{ABOVE_MAX}"}}"#)],
        r#","divisions":[0]"#,
    );
    assert_eq!(
        refused(&doc),
        ContractError::unrepresentable_at("times[0].frame").at_version(&v3)
    );
    // A bad division and a bad rounding word: the division first.
    let doc = locate_doc(TA, &[frame(0)], r#","divisions":[0],"frameRounding":"up""#);
    assert_eq!(
        refused(&doc),
        ContractError::positive_whole_number("divisions[0]").at_version(&v3)
    );
    let doc = locate_doc(TA, &[frame(0)], r#","frameRounding":"up""#);
    assert_eq!(
        refused(&doc),
        ContractError::allowed_value("frameRounding").at_version(&v3)
    );
    // The same order for an offset request.
    let doc = offset_doc(
        TA,
        &[item((1, 9, "0", "1"), ("0", "1"), "frames")],
        r#","divisions":[1000001]"#,
    );
    assert_eq!(
        refused(&doc),
        ContractError::span_range("items[0].from.span", 4).at_version(&v3)
    );
    let doc = offset_doc(
        TA,
        &[item((1, 1, "0", "1"), ("0", "1"), "frames")],
        r#","divisions":[1000001]"#,
    );
    assert_eq!(error_field(&doc), "divisions[0]");
}

fn error_field(text: &str) -> String {
    refused(text).field.clone().expect("a field")
}

#[test]
fn timing_a_located_time_is_refused_by_its_bar_before_its_values_are_judged_item_by_item() {
    // Item 0 is fine, item 1 is above the bar limit, item 2 would also fail: all
    // or nothing, the lowest failing index reported.
    let error = refused(&locate_doc(
        TA,
        &[frame(1), frame(96_960_000_000), frame(96_960_000_001)],
        "",
    ));
    assert_eq!(error.field.as_deref(), Some("times[1]"));
}

// ---------------------------------------------------------------------------
// Dispatch, versions and the version an error carries
// ---------------------------------------------------------------------------

#[test]
fn timing_a_0_3_request_of_each_operation_gives_the_matching_result_kind() {
    let grid = format!(r#"{{"version":"0.3",{TA},"startBar":1,"barCount":1,"divisions":[5,6]}}"#);
    let named = format!(
        r#"{{"version":"0.3","operation":"grid",{TA},"startBar":1,"barCount":1,"divisions":[5,6]}}"#
    );
    let resolve = format!(
        r#"{{"version":"0.3","operation":"resolve",{TA},"points":[{{"bar":1,"span":1,"fraction":{{"numerator":"1","denominator":"6"}}}}]}}"#
    );
    let reexpress = format!(
        r#"{{"version":"0.3","operation":"reexpress",{TA},"points":[{{"frame":"0"}}],"sampleRates":[44100]}}"#
    );
    let kinds: Vec<(&str, &str)> = [
        (grid.as_str(), "grid"),
        (named.as_str(), "grid"),
        (resolve.as_str(), "resolve"),
        (reexpress.as_str(), "reexpress"),
    ]
    .to_vec();
    for (text, kind) in kinds {
        let answer = run(text).unwrap_or_else(|error| panic!("{kind}: {error:?}"));
        let (actual, version) = match &answer {
            Answer::Grid(result) => ("grid", result.version.as_str()),
            Answer::Resolve(result) => ("resolve", result.version.as_str()),
            Answer::Reexpress(result) => ("reexpress", result.version.as_str()),
            Answer::Locate(_)
            | Answer::Offset(_)
            | Answer::Window(_)
            | Answer::Count(_)
            | Answer::Phase(_)
            | Answer::Unphase(_)
            | Answer::Coincidence(_)
            | Answer::Pulses(_)
            | Answer::PulseCount(_) => ("other", ""),
        };
        assert_eq!((actual, version), (kind, "0.3"));
    }
    let locate = located(&locate_doc(TA, &[frame(0)], ""));
    let offset_result = offset(&offset_doc(
        TA,
        &[item((1, 1, "0", "1"), ("0", "1"), "frames")],
        "",
    ));
    assert_eq!(
        (locate.version.as_str(), offset_result.version.as_str()),
        ("0.3", "0.3")
    );
}

#[test]
fn timing_a_0_3_grid_resolve_or_reexpress_answer_is_the_0_2_answer_with_the_version_changed() {
    let bodies = [
        format!(
            r#","operation":"grid",{TA},"startBar":2,"barCount":1,"divisions":[7],"frameRounding":"nearest""#
        ),
        format!(
            r#","operation":"resolve",{TB},"points":[{{"bar":2,"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}}],"divisions":[5]"#
        ),
        format!(
            r#","operation":"reexpress",{TC},"points":[{{"frame":"1000"}}],"sampleRates":[44100,96000]"#
        ),
    ];
    for body in bodies {
        let new = run(&format!(r#"{{"version":"0.3"{body}}}"#)).expect("a 0.3 answer");
        let old = run(&format!(r#"{{"version":"0.2"{body}}}"#)).expect("a 0.2 answer");
        assert_eq!(
            encode_answer(&new),
            encode_answer(&old).replacen(r#""version":"0.2""#, r#""version":"0.3""#, 1)
        );
    }
}

#[test]
fn timing_locate_and_offset_exist_from_0_3_only() {
    let times = [frame(0)];
    let items = [item((1, 1, "0", "1"), ("0", "1"), "frames")];
    for (version, expected_rule) in [("0.2", "allowed-value"), ("0.1", "unknown-field")] {
        for (operation, field_list) in [
            ("locate", format!(r#""times":[{}]"#, times.join(","))),
            ("offset", format!(r#""items":[{}]"#, items.join(","))),
        ] {
            let doc =
                format!(r#"{{"version":"{version}","operation":"{operation}",{TA},{field_list}}}"#);
            let error = refused(&doc);
            assert_eq!(error.code, ErrorCode::InvalidField, "{version} {operation}");
            assert_eq!(error.field.as_deref(), Some("operation"));
            assert_eq!(error.rule.as_deref(), Some(expected_rule));
            assert_eq!(error.version, version);
        }
    }
    // The 0.2 message keeps its three names; the 0.3 message has five.
    let doc = format!(r#"{{"version":"0.2","operation":"locate",{TA},"times":[]}}"#);
    assert_eq!(
        refused(&doc).message,
        "Operation must be one of grid, resolve or reexpress."
    );
    let doc = format!(r#"{{"version":"0.3","operation":"phase",{TA},"times":[]}}"#);
    let error = refused(&doc);
    assert_eq!(
        error.message,
        "Operation must be one of grid, resolve, reexpress, locate or offset."
    );
    assert_eq!(error.version, "0.3");
}

#[test]
fn timing_the_grid_only_entry_refuses_locate_and_offset_with_allowed_value() {
    for doc in [
        locate_doc(TA, &[frame(0)], ""),
        offset_doc(TA, &[item((1, 1, "0", "1"), ("0", "1"), "frames")], ""),
    ] {
        let error = answer_encoded(doc.as_bytes()).expect_err("grid only");
        assert_eq!(error.code, ErrorCode::InvalidField);
        assert_eq!(error.field.as_deref(), Some("operation"));
        assert_eq!(error.rule.as_deref(), Some("allowed-value"));
    }
}

#[test]
fn timing_an_error_carries_the_identified_version_and_one_found_before_it_carries_0_1() {
    // After identification: the engine's own errors, the decoder's and the
    // grid's carry 0.3.
    for doc in [
        locate_doc(TA, &[frame(96_960_000_000)], ""),
        offset_doc(TA, &[item((1, 1, "0", "1"), ("-1", "1"), "frames")], ""),
        locate_doc(
            TA,
            &[r#"{"frame":"1","seconds":{"numerator":"1","denominator":"1"}}"#.to_owned()],
            "",
        ),
        format!(r#"{{"version":"0.3",{TA},"startBar":0,"barCount":1}}"#),
        format!(r#"{{"version":"0.3","operation":"phase",{TA}}}"#),
    ] {
        assert_eq!(refused(&doc).version, "0.3", "{doc}");
    }
    // Before identification: not JSON, a missing version, a malformed one and an
    // unsupported one.
    for doc in [
        "not json".to_owned(),
        r#"{"operation":"locate"}"#.to_owned(),
        r#"{"version":"3","operation":"locate"}"#.to_owned(),
        r#"{"version":"0.9","operation":"locate"}"#.to_owned(),
        r#"{"version":"99.0","operation":"offset"}"#.to_owned(),
    ] {
        assert_eq!(refused(&doc).version, "0.1", "{doc}");
    }
    let error = refused(r#"{"version":"0.9","operation":"locate"}"#);
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert_eq!(
        error.supported_versions.as_deref(),
        Some(
            &[
                "0.1".to_owned(),
                "0.2".to_owned(),
                "0.3".to_owned(),
                "0.4".to_owned(),
                "0.5".to_owned(),
                "0.6".to_owned(),
                "0.7".to_owned(),
                "0.8".to_owned()
            ][..]
        )
    );
}

// ---------------------------------------------------------------------------
// Cost
// ---------------------------------------------------------------------------

#[test]
fn timing_cost_ten_thousand_times_with_divisions_5_and_7_are_all_answered_in_order() {
    // The typical large request of the draft (2.10): TB, divisions [5, 7],
    // nearest, 10,000 times near ticks across 2,500 bars. Every time has a point,
    // a nearest tick and a residual, in request order.
    let times: Vec<String> = (0..10_000_u64)
        .map(|i| {
            let bar = 1 + i / 4;
            // Frame of the start of the bar (82,687.5 frames a bar), plus a quarter
            // of a span's worth of drift by index, with a thirds remainder.
            let frame = (bar - 1) * 82_687 + (bar - 1) / 2 + (i % 4) * 20_671 + i % 97;
            frame_rem(frame, i % 3, 3)
        })
        .collect();
    let started = Instant::now();
    let result = located(&locate_doc(
        TB,
        &times,
        r#","divisions":[5,7],"frameRounding":"nearest""#,
    ));
    let elapsed = started.elapsed();
    assert_eq!(result.located.len(), 10_000);
    assert!(result.unavailable_spans.is_empty());
    for (entry, time) in result.located.iter().zip(&times) {
        assert!(
            entry.nearest_tick.is_some() && entry.residual.is_some(),
            "{time}"
        );
        assert!(entry.point.nearest_frame.is_some());
    }
    // The first and last answers are the first and last times given.
    assert_eq!(coordinate(&result.located[0].point), coord(1, 1, "0/1"));
    assert!(coordinate(&result.located[9_999].point).0 >= 2_499);
    assert!(
        elapsed.as_secs() < 120,
        "10,000 times took {elapsed:?} in a debug build"
    );
}

#[test]
fn timing_cost_64_divisions_of_a_million_are_answered_without_building_a_pattern() {
    // The 64 largest allowed divisions, all available on TW (a span of 2,880,000
    // frames). As a grid request over one bar they would be about 64 x 10^6
    // ticks in each of four spans, far beyond the 200,000-position limit, so
    // building a pattern is out of the question by construction.
    let divisions: Vec<String> = (999_937..=1_000_000).map(|d: u64| d.to_string()).collect();
    assert_eq!(divisions.len(), 64);
    let list = divisions.join(",");
    let grid = answer_encoded(
        format!(r#"{{"version":"0.1",{TW},"startBar":1,"barCount":1,"divisions":[{list}]}}"#)
            .as_bytes(),
    )
    .expect_err("a grid of these divisions is over the position limit");
    assert_eq!(grid.code, ErrorCode::LimitExceeded);
    assert_eq!(
        grid.limit.as_ref().map(|l| l.name.as_str()),
        Some("positions")
    );
    // The same divisions, 1,000 times: answered, each time with a tick and a
    // residual, in time that does not depend on the size of a division.
    let times: Vec<String> = (0..1_000_u64)
        .map(|i| frame_rem(i * 11_517 + 3, i % 5, 7))
        .collect();
    let started = Instant::now();
    let result = located(&locate_doc(
        TW,
        &times,
        &format!(r#","divisions":[{list}]"#),
    ));
    let elapsed = started.elapsed();
    assert_eq!(result.located.len(), 1_000);
    assert!(result.unavailable_spans.is_empty());
    assert!(
        result
            .located
            .iter()
            .all(|entry| entry.nearest_tick.is_some())
    );
    // A generous bound, for a debug build on a slow machine; building a pattern
    // would take minutes and gigabytes.
    assert!(
        elapsed.as_secs() < 60,
        "1,000 times with 64 divisions took {elapsed:?}"
    );
    // Every residual is within half of the largest gap between neighbouring
    // ticks of the finest division (2,880,000 / 1,000,000 = 2.88 frames).
    for entry in &result.located {
        let residual = entry.residual.as_ref().expect("a residual");
        let numerator: i128 = residual.numerator.parse().expect("n");
        let denominator: i128 = residual.denominator.parse().expect("d");
        assert!(
            numerator.abs() * 2 <= 3 * denominator,
            "residual {numerator}/{denominator} is larger than the finest step"
        );
    }
}

// ---------------------------------------------------------------------------
// Never panics
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % bound as u64).expect("small")
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

fn extreme_number(rng: &mut Rng) -> String {
    let choices = [
        "0".to_owned(),
        "1".to_owned(),
        "1".to_owned(),
        "2".to_owned(),
        "3".to_owned(),
        "7".to_owned(),
        "7".to_owned(),
        "24000".to_owned(),
        "48000".to_owned(),
        "48000".to_owned(),
        "96959904000".to_owned(),
        "96960000000".to_owned(),
        "18446744073709551615".to_owned(),
        MAX.to_owned(),
        ABOVE_MAX.to_owned(),
        "340282366920938463463374607431768211455".to_owned(),
        "99999999999999999999999999999999999999999999".to_owned(),
    ];
    rng.pick(&choices).clone()
}

#[test]
fn timing_no_panic_seeded_requests_and_extreme_values_give_exactly_one_outcome() {
    let mut rng = Rng(0x4C4F_4341_5445_3033); // "LOCATE03"
    let timelines = [TA, TB, TC, TE, TW, TDOT];
    let units = ["frames", "seconds", "whole-notes", "bars", "spans", "beats"];
    let mut answered = 0_u32;
    for case in 0..600 {
        let timeline = *rng.pick(&timelines);
        let divisions = match rng.below(4) {
            0 => String::new(),
            1 => r#","divisions":[1]"#.to_owned(),
            2 => format!(
                r#","divisions":[{},{}]"#,
                rng.next() % 40 + 1,
                rng.next() % 2_000_000
            ),
            _ => r#","divisions":[24001,30000,1000000]"#.to_owned(),
        };
        let rounding = if rng.below(2) == 0 {
            ""
        } else {
            r#","frameRounding":"nearest""#
        };
        let tail = format!("{divisions}{rounding}");
        let text = if rng.below(2) == 0 {
            let times: Vec<String> = (0..=rng.below(4))
                .map(|_| match rng.below(3) {
                    0 => format!(r#"{{"frame":"{}"}}"#, extreme_number(&mut rng)),
                    1 => format!(
                        r#"{{"frame":"{}","remainder":{{"numerator":"{}","denominator":"{}"}}}}"#,
                        extreme_number(&mut rng),
                        extreme_number(&mut rng),
                        extreme_number(&mut rng)
                    ),
                    _ => seconds(&extreme_number(&mut rng), &extreme_number(&mut rng)),
                })
                .collect();
            locate_doc(timeline, &times, &tail)
        } else {
            let items: Vec<String> = (0..=rng.below(4))
                .map(|_| {
                    let sign = if rng.below(2) == 0 { "" } else { "-" };
                    let magnitude = extreme_number(&mut rng);
                    let amount = if magnitude == "0" {
                        magnitude
                    } else {
                        format!("{sign}{magnitude}")
                    };
                    // Half of the coordinates and amounts are well formed, so
                    // that some requests are answered.
                    let tame = rng.below(2) == 0;
                    let (fraction_numerator, fraction_denominator) = if tame {
                        ("0".to_owned(), "1".to_owned())
                    } else {
                        (extreme_number(&mut rng), extreme_number(&mut rng))
                    };
                    let span = if tame {
                        rng.next() % 3 + 1
                    } else {
                        rng.next() % 5
                    };
                    let amount_denominator = if tame {
                        "7".to_owned()
                    } else {
                        extreme_number(&mut rng)
                    };
                    let unit = *rng.pick(&units);
                    item(
                        (
                            i64::try_from(rng.next() % 1_010_001 + u64::from(rng.below(2) == 0))
                                .expect("a bar"),
                            span,
                            &fraction_numerator,
                            &fraction_denominator,
                        ),
                        (&amount, &amount_denominator),
                        unit,
                    )
                })
                .collect();
            offset_doc(timeline, &items, &tail)
        };
        let outcome = catch_unwind(AssertUnwindSafe(|| answer_any_encoded(text.as_bytes())));
        let outcome = outcome.unwrap_or_else(|_| panic!("case {case} panicked on {text}"));
        match outcome {
            Ok(Answer::Locate(_) | Answer::Offset(_)) => answered += 1,
            Ok(other) => panic!("case {case}: {other:?} for {text}"),
            Err(error) => {
                assert!(
                    matches!(
                        error.code,
                        ErrorCode::InvalidField
                            | ErrorCode::LimitExceeded
                            | ErrorCode::UnrepresentableValue
                    ),
                    "case {case}: {error:?} for {text}"
                );
                assert_eq!(error.version, "0.3", "case {case}: {text}");
            }
        }
    }
    assert!(
        answered > 20,
        "only {answered} of 600 requests were answered"
    );
}

#[test]
fn timing_the_same_request_gives_the_same_answer_every_time() {
    let text = locate_doc(
        TE,
        &[frame_rem(123_456, 1, 3), seconds("12345", "7"), frame(5)],
        r#","divisions":[5,7,13],"frameRounding":"nearest""#,
    );
    let first = encode_answer(&run(&text).expect("answered"));
    for _ in 0..3 {
        assert_eq!(encode_answer(&run(&text).expect("answered")), first);
    }
}
