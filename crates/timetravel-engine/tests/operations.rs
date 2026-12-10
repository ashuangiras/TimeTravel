//! Tests for the 0.2 operations through `EngineApi` (contract 0.2): the
//! dispatcher, `resolve` and `reexpress`, the value checks of their fields in
//! the contract's order, exact results (the wide-intermediate case RS5 and the
//! two bound cases, decisions D4, D5, R1 and R3), the typed entries and the
//! version an error carries (D2).
//!
//! Written before the behaviour: until the entries exist this file does not
//! compile, which is the red state. The recorded documents are checked in
//! `fixtures.rs`, the inverse pairs in `inverse.rs`.

use std::fs;
use std::path::Path;

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{
    Answer, ContractError, ContractVersion, ErrorCode, GridResult, Outcome, ReexpressResult,
    ResolveResult, decode_any_request, encode_answer, encode_answer_outcome, encode_result, limits,
};
use timetravel_engine::api::{
    TypedCoordinate, TypedFraction, TypedMeter, TypedPoint, TypedReexpressRequest,
    TypedResolveRequest, TypedTempo, answer_any, answer_any_encoded, answer_encoded,
    answer_reexpress, answer_reexpress_typed, answer_resolve, answer_resolve_typed, answer_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;
const MAX: &str = "170141183460469231731687303715884105727";
const ABOVE_MAX: &str = "170141183460469231731687303715884105728";

fn point(bar: i64, span: u64, numerator: &str, denominator: &str) -> String {
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
    )
}

fn resolve_with(timeline: &str, points: &[String], tail: &str) -> String {
    format!(
        r#"{{"version":"0.2","operation":"resolve",{timeline},"points":[{}]{tail}}}"#,
        points.join(",")
    )
}

fn resolve_doc(points: &[String], tail: &str) -> String {
    resolve_with(TIMELINE, points, tail)
}

fn reexpress_doc(points: &[String], rates: &str, tail: &str) -> String {
    format!(
        r#"{{"version":"0.2","operation":"reexpress",{TIMELINE},"points":[{}],"sampleRates":{rates}{tail}}}"#,
        points.join(",")
    )
}

fn frame_point(frame: &str) -> String {
    format!(r#"{{"frame":"{frame}"}}"#)
}

fn run(text: &str) -> Result<Answer, ContractError> {
    answer_any_encoded(text.as_bytes())
}

fn resolved(text: &str) -> ResolveResult {
    match run(text) {
        Ok(Answer::Resolve(result)) => result,
        other => panic!("a resolve result was expected, got {other:?} for {text}"),
    }
}

fn reexpressed(text: &str) -> ReexpressResult {
    match run(text) {
        Ok(Answer::Reexpress(result)) => result,
        other => panic!("a reexpress result was expected, got {other:?} for {text}"),
    }
}

fn refused(text: &str) -> ContractError {
    match run(text) {
        Err(error) => error,
        Ok(answer) => panic!("a refusal was expected, got {answer:?} for {text}"),
    }
}

/// The error the contract's constructors give, as an identified 0.2 request
/// gets it (D2). (`ContractVersion::latest()` is 0.3 from contract 0.3.)
fn at_0_2(error: ContractError) -> ContractError {
    error.at_version(&ContractVersion::parse("0.2").expect("0.2"))
}

// ---------------------------------------------------------------------------
// Dispatch
// ---------------------------------------------------------------------------

#[test]
fn ops_dispatch_gives_the_matching_kind_and_the_requests_version() {
    let one_bar = |extra: &str| {
        format!(
            r#"{{"version":"0.2"{extra},{TIMELINE},"startBar":1,"barCount":1,"divisions":[5,6]}}"#
        )
    };
    // A 0.2 grid request, with `operation` omitted or named, is a grid result
    // whose only difference from the 0.1 answer is the version.
    let omitted = run(&one_bar("")).expect("answered");
    let named = run(&one_bar(r#","operation":"grid""#)).expect("answered");
    assert_eq!(omitted, named);
    let Answer::Grid(grid) = omitted else {
        panic!("a grid result");
    };
    assert_eq!(grid.version, "0.2");
    let old = answer_encoded(
        one_bar("")
            .replace(r#""version":"0.2""#, r#""version":"0.1""#)
            .as_bytes(),
    )
    .expect("the 0.1 request");
    assert_eq!(
        GridResult {
            version: "0.1".to_owned(),
            ..grid
        },
        old
    );

    let resolve = resolved(&resolve_doc(&[point(1, 1, "1", "6")], ""));
    assert_eq!(resolve.version, "0.2");
    let reexpress = reexpressed(&reexpress_doc(&[frame_point("0")], "[48000]", ""));
    assert_eq!(reexpress.version, "0.2");
}

#[test]
fn ops_answer_encoded_keeps_refusing_the_new_operations() {
    for operation in ["resolve", "reexpress"] {
        let text =
            format!(r#"{{"version":"0.2","operation":"{operation}",{TIMELINE},"points":[]}}"#);
        let error = answer_encoded(text.as_bytes()).expect_err("grid only");
        assert_eq!(error.code, ErrorCode::InvalidField);
        assert_eq!(error.field.as_deref(), Some("operation"));
        assert_eq!(error.rule.as_deref(), Some("allowed-value"));
    }
}

#[test]
fn ops_a_0_1_request_answers_byte_identically_through_the_dispatcher() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/grid/one-bar-divisions-5-6.json");
    let fixture =
        parse_grid_fixture(&fs::read_to_string(path).expect("the fixture")).expect("parse");
    let Outcome::GridResult(expected) = &fixture.expected else {
        panic!("a result");
    };
    let answer = answer_any_encoded(fixture.request.as_bytes());
    let text = encode_answer_outcome(&answer);
    assert_eq!(text, encode_result(expected));
    assert!(text.starts_with(r#"{"kind":"grid-result","version":"0.1","#));
    // The old entry and the new one write the same bytes.
    let old = answer_encoded(fixture.request.as_bytes());
    assert_eq!(text, timetravel_contract::encode_outcome(&old));
}

// ---------------------------------------------------------------------------
// Resolve: exact values
// ---------------------------------------------------------------------------

#[test]
fn ops_rs5_a_wide_intermediate_is_answered_because_every_reduced_output_fits() {
    // Bar 1,000,000 at 0.000001 BPM and 1 MHz, fraction 1/(10^19 + 51): the time
    // as one fraction has a 40-digit numerator, beyond 2^127 - 1.
    let timeline = r#""tempo":{"value":"0.000001","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000"#;
    let text = resolve_with(
        timeline,
        &[point(1_000_000, 1, "1", "10000000000000000051")],
        "",
    );
    let result = resolved(&text);
    let [position] = result.points.as_slice() else {
        panic!("one point");
    };
    assert_eq!(position.time.frame, "239999760000000000000");
    assert_eq!(position.time.remainder.numerator, "60000000000000");
    assert_eq!(position.time.remainder.denominator, "10000000000000000051");
    assert_eq!(
        position.elapsed_seconds.numerator,
        "2399997600000000012239987820000000"
    );
    assert_eq!(position.elapsed_seconds.denominator, "10000000000000000051");
    assert_eq!(
        position.frames,
        ["239999760000000000000", "239999760000000000001"]
    );
    assert!(position.divisions.is_empty());
    assert_eq!(position.nearest_frame, None);
    assert!(result.unavailable_spans.is_empty());
}

#[test]
fn ops_an_output_beyond_the_bound_refuses_the_whole_request_and_names_the_point() {
    let timeline = r#""tempo":{"value":"0.000001","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1000000"#;
    let first = point(1, 1, "0", "1");
    let second = point(1_000_000, 1, "1", MAX);
    // Point 0 alone is answered...
    let alone = resolve_with(timeline, std::slice::from_ref(&first), "");
    assert_eq!(resolved(&alone).points.len(), 1);
    // ...and with point 1, whose seconds need a 53-digit numerator, nothing is
    // returned for it: one error naming the point (D4, D5).
    let error = refused(&resolve_with(timeline, &[first, second], ""));
    assert_eq!(
        error,
        at_0_2(ContractError::unrepresentable_at("points[1]"))
    );
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.rule.as_deref(), Some("exact-value-bound"));
    assert_eq!(error.field.as_deref(), Some("points[1]"));
    let limit = error.limit.as_ref().expect("the limit is named");
    assert_eq!(limit.name, "exact-integer-magnitude");
    assert_eq!(limit.value, MAX);
}

#[test]
fn ops_an_input_component_beyond_the_bound_is_refused_at_its_own_path() {
    // R1: refused even when the fraction would reduce to fit.
    let error = refused(&resolve_doc(&[point(1, 1, "1", ABOVE_MAX)], ""));
    assert_eq!(
        error,
        at_0_2(ContractError::unrepresentable_at(
            "points[0].fraction.denominator"
        ))
    );
    let error = refused(&resolve_doc(&[point(1, 1, ABOVE_MAX, ABOVE_MAX)], ""));
    assert_eq!(
        error.field.as_deref(),
        Some("points[0].fraction.numerator"),
        "the numerator is judged before the denominator"
    );
    // The numerator's bound is judged before a zero denominator.
    let error = refused(&resolve_doc(&[point(1, 1, ABOVE_MAX, "0")], ""));
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    // Exactly at the bound is accepted: with one frame a quarter note (60 BPM at
    // 1 Hz) the point 1/(2^127 - 1) of a span is that fraction of a frame.
    let at_one_hertz = r#""tempo":{"value":"60","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":1"#;
    let result = resolved(&resolve_with(at_one_hertz, &[point(1, 1, "1", MAX)], ""));
    let [position] = result.points.as_slice() else {
        panic!("one point");
    };
    assert_eq!(position.time.frame, "0");
    assert_eq!(position.time.remainder.denominator, MAX);
    assert_eq!(position.elapsed_seconds.denominator, MAX);
    assert_eq!(position.frames, ["0", "1"]);
}

#[test]
fn ops_an_unreduced_fraction_is_accepted_and_returned_reduced() {
    let result = resolved(&resolve_doc(
        &[point(1, 1, "2", "14"), point(1, 1, "0", "5")],
        "",
    ));
    let fractions: Vec<(&str, &str)> = result
        .points
        .iter()
        .map(|p| {
            (
                p.coordinate.fraction.numerator.as_str(),
                p.coordinate.fraction.denominator.as_str(),
            )
        })
        .collect();
    assert_eq!(fractions, [("1", "7"), ("0", "1")]);
    // The same time as the reduced spelling.
    let reduced = resolved(&resolve_doc(&[point(1, 1, "1", "7")], ""));
    assert_eq!(result.points[0], reduced.points[0]);
}

// ---------------------------------------------------------------------------
// Resolve: membership, rounding, order
// ---------------------------------------------------------------------------

#[test]
fn ops_resolve_divisions_are_the_requested_available_ones_that_reach_the_point() {
    let points = [
        point(1, 1, "1", "6"),
        point(1, 1, "1", "5"),
        point(1, 1, "0", "1"),
        point(1, 1, "1", "2"),
        point(1, 1, "2", "6"),
        point(1, 1, "1", "30"),
        point(1, 1, "3", "5"),
        point(1, 1, "5", "6"),
    ];
    // Repeats and any order: the list is a set, ascending.
    let result = resolved(&resolve_doc(&points, r#","divisions":[6,5,6]"#));
    let found: Vec<(&str, &[u64])> = result
        .points
        .iter()
        .map(|p| (p.time.frame.as_str(), p.divisions.as_slice()))
        .collect();
    let expected: [(&str, &[u64]); 8] = [
        ("4000", &[6]),
        ("4800", &[5]),
        ("0", &[5, 6]),
        ("12000", &[6]),
        ("8000", &[6]),
        ("800", &[]),
        ("14400", &[5]),
        ("20000", &[6]),
    ];
    assert_eq!(found, expected);
    // No divisions: `divisions` is always present, empty (R3).
    let result = resolved(&resolve_doc(&points, ""));
    assert!(result.points.iter().all(|p| p.divisions.is_empty()));
}

#[test]
fn ops_resolve_unavailable_divisions_are_listed_once_per_span_and_never_members() {
    let result = resolved(&resolve_doc(
        &[point(1, 2, "0", "1")],
        r#","divisions":[6,24001]"#,
    ));
    assert_eq!(result.points[0].divisions, [6]);
    let listed: Vec<(u64, u64, &str, &str)> = result
        .unavailable_spans
        .iter()
        .map(|entry| {
            (
                entry.division,
                entry.span,
                entry.frames_per_step.numerator.as_str(),
                entry.frames_per_step.denominator.as_str(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            (24_001, 1, "24000", "24001"),
            (24_001, 2, "24000", "24001"),
            (24_001, 3, "24000", "24001"),
            (24_001, 4, "24000", "24001"),
        ]
    );
    // A point of the grid for a division that is unavailable is not a member even
    // when the fraction names it: 1/24001 is reached by no available division.
    let result = resolved(&resolve_doc(
        &[point(1, 1, "1", "24001")],
        r#","divisions":[24001]"#,
    ));
    assert!(result.points[0].divisions.is_empty());
}

#[test]
fn ops_resolve_nearest_frame_is_present_only_when_asked() {
    let points = [point(1, 1, "1", "7"), point(1, 1, "0", "1")];
    let plain = resolved(&resolve_doc(&points, r#","divisions":[7]"#));
    let rounded = resolved(&resolve_doc(
        &points,
        r#","divisions":[7],"frameRounding":"nearest""#,
    ));
    // One seventh of a beat: frame 3,428 and 4/7 of a frame; nearest is 3,429.
    assert_eq!(plain.points[0].time.frame, "3428");
    assert_eq!(plain.points[0].time.remainder.numerator, "4");
    assert_eq!(plain.points[0].time.remainder.denominator, "7");
    assert_eq!(plain.points[0].frames, ["3428", "3429"]);
    assert_eq!(plain.points[0].nearest_frame, None);
    assert_eq!(rounded.points[0].nearest_frame.as_deref(), Some("3429"));
    assert_eq!(rounded.points[1].nearest_frame.as_deref(), Some("0"));
    // Nothing else changes.
    let mut stripped = rounded.clone();
    for p in &mut stripped.points {
        p.nearest_frame = None;
    }
    assert_eq!(stripped, plain);
}

#[test]
fn ops_resolve_answers_every_point_in_request_order_with_repeats() {
    let points = [
        point(2, 1, "0", "1"),
        point(1, 1, "0", "1"),
        point(2, 1, "0", "1"),
    ];
    let result = resolved(&resolve_doc(&points, ""));
    let frames: Vec<&str> = result
        .points
        .iter()
        .map(|p| p.time.frame.as_str())
        .collect();
    assert_eq!(frames, ["96000", "0", "96000"]);
    let bars: Vec<i64> = result.points.iter().map(|p| p.coordinate.bar).collect();
    assert_eq!(bars, [2, 1, 2]);
}

#[test]
fn ops_resolve_with_no_points_is_valid_and_keeps_the_unavailable_spans() {
    let result = resolved(&resolve_doc(&[], ""));
    assert!(result.points.is_empty());
    assert!(result.unavailable_spans.is_empty());
    let result = resolved(&resolve_doc(&[], r#","divisions":[24001]"#));
    assert!(result.points.is_empty());
    assert_eq!(result.unavailable_spans.len(), 4);
}

#[test]
fn ops_resolving_the_coordinate_of_a_grid_position_gives_that_position() {
    // 7/8 grouped 2+2+3 at 133.3 BPM and 44.1 kHz: lengths with denominators, a
    // division that is unavailable in every span, rounding on.
    let divisions = "[2,3,5,7,16,30000]";
    for start_bar in [3_u64, 1_000_000] {
        let grid_text = format!(
            r#"{{"version":"0.1","tempo":{{"value":"133.3","note":"quarter"}},"meter":{{"numerator":7,"denominator":8}},"beatGrouping":[2,2,3],"sampleRate":44100,"startBar":{start_bar},"barCount":2,"divisions":{divisions},"frameRounding":"nearest"}}"#
        );
        let grid = answer_encoded(grid_text.as_bytes()).expect("a grid");
        assert!(grid.positions.len() > 100);
        let points: Vec<String> = grid
            .positions
            .iter()
            .map(|p| {
                point(
                    p.coordinate.bar,
                    p.coordinate.span,
                    &p.coordinate.fraction.numerator,
                    &p.coordinate.fraction.denominator,
                )
            })
            .collect();
        let timeline = r#""tempo":{"value":"133.3","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100"#;
        let tail = format!(r#","divisions":{divisions},"frameRounding":"nearest""#);
        let result = resolved(&resolve_with(timeline, &points, &tail));
        assert_eq!(result.points.len(), grid.positions.len());
        for (resolved_point, position) in result.points.iter().zip(&grid.positions) {
            assert_eq!(resolved_point, position, "bar {start_bar}");
        }
        assert_eq!(result.unavailable_spans, grid.unavailable_spans);
        assert!(!result.unavailable_spans.is_empty());
    }
}

// ---------------------------------------------------------------------------
// Resolve: the value checks, in the contract's order
// ---------------------------------------------------------------------------

#[test]
fn ops_the_point_count_is_checked_before_any_entry_is_judged() {
    // 10,001 points, generated and never stored, the first of which is invalid
    // (bar 0): the count limit is reported, not the entry.
    let mut points = vec![point(0, 1, "0", "1")];
    points.extend((1..=10_000).map(|_| point(1, 1, "0", "1")));
    assert_eq!(points.len(), limits::POINTS_PER_REQUEST + 1);
    let error = refused(&resolve_doc(&points, ""));
    assert_eq!(error, at_0_2(ContractError::points_per_request()));
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(error.field.as_deref(), Some("points"));
    let limit = error.limit.as_ref().expect("a limit");
    assert_eq!(
        (limit.name.as_str(), limit.value.as_str()),
        ("points-per-request", "10000")
    );
    // The same request with 10,000 points: the first is judged, as before.
    points.pop();
    assert_eq!(
        refused(&resolve_doc(&points, "")),
        at_0_2(ContractError::positive_whole_number("points[0].bar"))
    );
    // And 10,000 valid points are answered, one result each.
    let valid: Vec<String> = (0..10_000).map(|_| point(1, 1, "0", "1")).collect();
    assert_eq!(resolved(&resolve_doc(&valid, "")).points.len(), 10_000);
}

#[test]
fn ops_bar_and_span_are_judged_in_order_and_at_their_boundaries() {
    let bar = |text: &str| refused(&resolve_doc(&[text.to_owned()], ""));
    // The bar: below 1 is positive-whole-number, above 1,010,000 is a limit.
    assert_eq!(
        bar(&point(0, 1, "0", "1")),
        at_0_2(ContractError::positive_whole_number("points[0].bar"))
    );
    assert_eq!(
        bar(&point(1_010_001, 1, "0", "1")),
        at_0_2(ContractError::bar_number_limit("points[0].bar"))
    );
    // The first value at the limit is answered.
    let at_limit = resolved(&resolve_doc(&[point(1_010_000, 1, "0", "1")], ""));
    assert_eq!(at_limit.points[0].coordinate.bar, 1_010_000);
    assert_eq!(at_limit.points[0].time.frame, "96959904000");
    // The span: below 1 is positive-whole-number, above the spans of a bar a range.
    assert_eq!(
        bar(&point(1, 0, "0", "1")),
        at_0_2(ContractError::positive_whole_number("points[0].span"))
    );
    assert_eq!(
        bar(&point(1, 5, "0", "1")),
        at_0_2(ContractError::span_range("points[0].span", 4))
    );
    // Within one point the bar is judged before the span, the span before the
    // fraction.
    assert_eq!(
        bar(&point(0, 9, "1", "0")).field.as_deref(),
        Some("points[0].bar")
    );
    assert_eq!(
        bar(&point(1, 9, "1", "0")).field.as_deref(),
        Some("points[0].span")
    );
}

#[test]
fn ops_a_fraction_is_below_one_and_has_a_positive_denominator() {
    let fraction = |n: &str, d: &str| refused(&resolve_doc(&[point(1, 1, n, d)], ""));
    assert_eq!(
        fraction("0", "0"),
        at_0_2(ContractError::denominator_positive(
            "points[0].fraction.denominator"
        ))
    );
    assert_eq!(
        fraction("1", "1"),
        at_0_2(ContractError::fraction_range("points[0].fraction"))
    );
    assert_eq!(
        fraction("15", "14").field.as_deref(),
        Some("points[0].fraction")
    );
    // 13/14 is below 1 and is answered.
    assert_eq!(
        resolved(&resolve_doc(&[point(1, 1, "13", "14")], ""))
            .points
            .len(),
        1
    );
}

#[test]
fn ops_the_first_failing_point_is_reported_whole_point_by_whole_point() {
    // Points 1 and 2 both have value faults: the lower index is reported.
    let error = refused(&resolve_doc(
        &[
            point(1, 1, "0", "1"),
            point(1, 9, "0", "1"),
            point(1, 1, "1", "0"),
        ],
        "",
    ));
    assert_eq!(error.field.as_deref(), Some("points[1].span"));
    // A later part of an earlier point precedes an earlier part of a later point.
    let error = refused(&resolve_doc(
        &[point(1, 1, "1", "1"), point(0, 1, "0", "1")],
        "",
    ));
    assert_eq!(error.field.as_deref(), Some("points[0].fraction"));
    // The points are judged before the divisions and the divisions before the
    // rounding word.
    let error = refused(&resolve_doc(
        &[point(0, 1, "0", "1")],
        r#","divisions":[0],"frameRounding":"floor""#,
    ));
    assert_eq!(error.field.as_deref(), Some("points[0].bar"));
    let error = refused(&resolve_doc(
        &[point(1, 1, "0", "1")],
        r#","divisions":[0],"frameRounding":"floor""#,
    ));
    assert_eq!(error.field.as_deref(), Some("divisions[0]"));
    let error = refused(&resolve_doc(
        &[point(1, 1, "0", "1")],
        r#","divisions":[5],"frameRounding":"floor""#,
    ));
    assert_eq!(error.field.as_deref(), Some("frameRounding"));
}

#[test]
fn ops_the_timeline_fields_are_judged_before_the_points() {
    let text = format!(
        r#"{{"version":"0.2","operation":"resolve","tempo":{{"value":"abc","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000,"points":[{}]}}"#,
        point(0, 0, "1", "0")
    );
    let error = refused(&text);
    assert_eq!(error.field.as_deref(), Some("tempo.value"));
    assert_eq!(error.rule.as_deref(), Some("tempo-text"));
    assert_eq!(error.version, "0.2");
}

// ---------------------------------------------------------------------------
// Reexpress
// ---------------------------------------------------------------------------

#[test]
fn ops_reexpress_a_frame_input_needs_no_bar_check_and_converts_exactly() {
    // 24,000 frames at 48 kHz is half a second; at the other rates 4,000 at
    // 8 kHz, 22,050 at 44.1 kHz and 48,000 at 96 kHz.
    let result = reexpressed(&reexpress_doc(
        &[frame_point("24000")],
        "[8000,44100,96000]",
        "",
    ));
    let [one] = result.points.as_slice() else {
        panic!("one point");
    };
    assert_eq!(one.elapsed_seconds.numerator, "1");
    assert_eq!(one.elapsed_seconds.denominator, "2");
    let at: Vec<(u64, &str, &str)> = one
        .at_rates
        .iter()
        .map(|e| {
            (
                e.sample_rate,
                e.time.frame.as_str(),
                e.time.remainder.numerator.as_str(),
            )
        })
        .collect();
    assert_eq!(
        at,
        [
            (8000, "4000", "0"),
            (44100, "22050", "0"),
            (96000, "48000", "0")
        ]
    );
    // A frame far beyond any bar the engine would draw is fine: no bar is named.
    let far = reexpressed(&reexpress_doc(
        &[frame_point("99999999999999")],
        "[48000]",
        "",
    ));
    assert_eq!(far.points[0].at_rates[0].time.frame, "99999999999999");
}

#[test]
fn ops_reexpress_a_frame_with_a_remainder_keeps_it_exact_at_every_rate() {
    let text = reexpress_doc(
        &[r#"{"frame":"100","remainder":{"numerator":"3","denominator":"7"}}"#.to_owned()],
        "[48000,44100]",
        r#","frameRounding":"nearest""#,
    );
    let result = reexpressed(&text);
    let point = &result.points[0];
    // (100 + 3/7)/48,000 = 703/336,000 seconds.
    assert_eq!(point.elapsed_seconds.numerator, "703");
    assert_eq!(point.elapsed_seconds.denominator, "336000");
    // At its own rate it comes back exactly.
    let own = &point.at_rates[0];
    assert_eq!(own.sample_rate, 48_000);
    assert_eq!(own.time.frame, "100");
    assert_eq!(own.time.remainder.numerator, "3");
    assert_eq!(own.time.remainder.denominator, "7");
    assert_eq!(own.frames, ["100", "101"]);
    assert_eq!(own.nearest_frame.as_deref(), Some("100"));
    // At 44.1 kHz: 92 and 43/160 of a frame.
    let other = &point.at_rates[1];
    assert_eq!(other.time.frame, "92");
    assert_eq!(other.time.remainder.numerator, "43");
    assert_eq!(other.time.remainder.denominator, "160");
    assert_eq!(other.frames, ["92", "93"]);
    assert_eq!(other.nearest_frame.as_deref(), Some("92"));
}

#[test]
fn ops_reexpress_a_repeated_rate_is_answered_again_in_the_requests_order() {
    let result = reexpressed(&reexpress_doc(
        &[frame_point("48000"), point_form(1, 2, "1", "3")],
        "[44100,48000,44100]",
        "",
    ));
    for point in &result.points {
        let rates: Vec<u64> = point.at_rates.iter().map(|e| e.sample_rate).collect();
        assert_eq!(rates, [44_100, 48_000, 44_100]);
        assert_eq!(point.at_rates[0], point.at_rates[2]);
    }
    // 48,000 frames at 48 kHz is 1 s: 44,100 frames at 44.1 kHz.
    assert_eq!(result.points[0].at_rates[0].time.frame, "44100");
}

fn point_form(bar: i64, span: u64, numerator: &str, denominator: &str) -> String {
    format!(
        r#"{{"coordinate":{}}}"#,
        point(bar, span, numerator, denominator)
    )
}

#[test]
fn ops_reexpress_a_coordinate_at_the_requests_own_rate_equals_the_resolved_time() {
    let coordinate = point(3, 2, "1", "7");
    let resolve = resolved(&resolve_doc(std::slice::from_ref(&coordinate), ""));
    let reexpress = reexpressed(&reexpress_doc(
        &[format!(r#"{{"coordinate":{coordinate}}}"#)],
        "[48000]",
        "",
    ));
    assert_eq!(reexpress.points[0].at_rates[0].time, resolve.points[0].time);
    assert_eq!(
        reexpress.points[0].elapsed_seconds,
        resolve.points[0].elapsed_seconds
    );
    assert_eq!(
        reexpress.points[0].at_rates[0].frames,
        resolve.points[0].frames
    );
    // The point is valid in its form: a coordinate point is checked as in resolve.
    let error = refused(&reexpress_doc(&[point_form(1, 5, "0", "1")], "[48000]", ""));
    assert_eq!(
        error,
        at_0_2(ContractError::span_range("points[0].coordinate.span", 4))
    );
}

#[test]
fn ops_reexpress_with_no_points_is_valid() {
    let result = reexpressed(&reexpress_doc(&[], "[48000]", ""));
    assert!(result.points.is_empty());
    assert_eq!(result.version, "0.2");
}

#[test]
fn ops_reexpress_ten_thousand_points_at_eight_rates_answer_in_order() {
    // The largest request the contract allows by count, from valid inputs only:
    // bars 1 to 2,500, every span, fractions of fifths and sevenths below 1.
    let coordinate = |i: u64| {
        let (numerator, denominator) = if i.is_multiple_of(2) {
            (1 + i % 4, 5)
        } else {
            (1 + i % 6, 7)
        };
        point(
            i64::try_from(1 + i / 4).expect("a bar"),
            1 + i % 4,
            &numerator.to_string(),
            &denominator.to_string(),
        )
    };
    let coordinates: Vec<String> = (0..10_000).map(coordinate).collect();
    let forms: Vec<String> = coordinates
        .iter()
        .map(|c| format!(r#"{{"coordinate":{c}}}"#))
        .collect();
    let rates = [
        8_000, 11_025, 16_000, 22_050, 32_000, 44_100, 48_000, 96_000,
    ];
    let text = reexpress_doc(
        &forms,
        "[8000,11025,16000,22050,32000,44100,48000,96000]",
        r#","frameRounding":"nearest""#,
    );
    assert!(text.len() < limits::REQUEST_BYTES, "{} bytes", text.len());
    let result = reexpressed(&text);
    assert_eq!(result.points.len(), 10_000);
    // The same coordinates resolved: at the request's own rate (48 kHz, the
    // seventh entry) the time is the resolved time, point by point.
    let resolve = resolved(&resolve_doc(&coordinates, ""));
    for (index, (point, resolved)) in result.points.iter().zip(&resolve.points).enumerate() {
        let answered: Vec<u64> = point.at_rates.iter().map(|e| e.sample_rate).collect();
        assert_eq!(answered, rates, "point {index}");
        assert_eq!(point.at_rates[6].time, resolved.time, "point {index}");
        assert_eq!(point.elapsed_seconds, resolved.elapsed_seconds);
        assert!(point.at_rates.iter().all(|e| e.nearest_frame.is_some()));
    }
}

#[test]
fn ops_reexpress_the_rates_are_counted_then_checked_one_by_one() {
    let with_rates = |rates: &str| refused(&reexpress_doc(&[frame_point("0")], rates, ""));
    // Empty is a range fault (R3).
    assert_eq!(
        with_rates("[]"),
        at_0_2(ContractError::empty_sample_rates())
    );
    // Nine rates are refused by count before the first (zero) is judged.
    assert_eq!(
        with_rates("[0,1,2,3,4,5,6,7,8]"),
        at_0_2(ContractError::sample_rates_per_request())
    );
    // Eight rates, one of them at the limit, are answered.
    let eight = reexpressed(&reexpress_doc(
        &[frame_point("0")],
        "[1,2,3,4,5,6,7,1000000]",
        "",
    ));
    assert_eq!(eight.points[0].at_rates.len(), 8);
    // An entry below 1 and one above 1,000,000, in order, with the path.
    assert_eq!(
        with_rates("[48000,0]"),
        at_0_2(ContractError::positive_whole_number("sampleRates[1]"))
    );
    assert_eq!(
        with_rates("[1000001,0]"),
        at_0_2(ContractError::sample_rate_limit_at("sampleRates[0]"))
    );
}

#[test]
fn ops_reexpress_a_frame_at_the_bound_is_accepted_and_beyond_it_is_refused() {
    // The frame 2^127 - 1 at its own rate comes back; at twice the rate it needs
    // 2^128 - 2 and the request is refused at the point.
    let at_bound = reexpressed(&reexpress_doc(&[frame_point(MAX)], "[48000]", ""));
    assert_eq!(at_bound.points[0].at_rates[0].time.frame, MAX);
    let error = refused(&reexpress_doc(&[frame_point(MAX)], "[96000]", ""));
    assert_eq!(
        error,
        at_0_2(ContractError::unrepresentable_at("points[0]"))
    );
    // One beyond the bound is refused at the frame's own path (R1).
    let error = refused(&reexpress_doc(&[frame_point(ABOVE_MAX)], "[48000]", ""));
    assert_eq!(
        error,
        at_0_2(ContractError::unrepresentable_at("points[0].frame"))
    );
    // A remainder is checked like a fraction.
    let with_remainder = |n: &str, d: &str| {
        refused(&reexpress_doc(
            &[format!(
                r#"{{"frame":"1","remainder":{{"numerator":"{n}","denominator":"{d}"}}}}"#
            )],
            "[48000]",
            "",
        ))
    };
    assert_eq!(
        with_remainder("1", "1"),
        at_0_2(ContractError::fraction_range("points[0].remainder"))
    );
    assert_eq!(
        with_remainder("0", "0"),
        at_0_2(ContractError::denominator_positive(
            "points[0].remainder.denominator"
        ))
    );
    assert_eq!(
        with_remainder("1", ABOVE_MAX),
        at_0_2(ContractError::unrepresentable_at(
            "points[0].remainder.denominator"
        ))
    );
}

// ---------------------------------------------------------------------------
// The version an error carries (D2)
// ---------------------------------------------------------------------------

#[test]
fn ops_an_error_carries_the_version_the_decoder_identified_and_otherwise_0_1() {
    let one_bar = |version: &str, start_bar: &str| {
        format!(
            r#"{{"version":"{version}",{TIMELINE},"startBar":{start_bar},"barCount":1,"divisions":[5,6]}}"#
        )
    };
    // Found after the version was identified: the request's own version.
    assert_eq!(refused(&one_bar("0.2", "0")).version, "0.2");
    assert_eq!(refused(&one_bar("0.1", "0")).version, "0.1");
    assert_eq!(
        refused(&resolve_doc(&[point(0, 1, "0", "1")], "")).version,
        "0.2"
    );
    assert_eq!(
        refused(&reexpress_doc(&[frame_point("0")], "[]", "")).version,
        "0.2"
    );
    // A request answered later in the path: the grid's size guard and a limit.
    assert_eq!(
        refused(&one_bar("0.2", "1000001")).version,
        "0.2",
        "a limit found by EngineApi"
    );
    // Found before it: 0.1, whatever the request named.
    assert_eq!(refused(&one_bar("0.9", "1")).version, "0.1");
    assert_eq!(refused(&one_bar("99", "1")).version, "0.1");
    assert_eq!(refused("{not json").version, "0.1");
    assert_eq!(
        refused(r#"{"version":"0.2","version":"0.2"}"#).version,
        "0.1"
    );
    assert_eq!(refused("").version, "0.1");
    // The typed entry follows the same rule.
    let typed = timetravel_engine::api::TypedGridRequest {
        version: "0.2".to_owned(),
        changes: Vec::new(),
        tempo: typed_tempo(),
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        start_bar: 0,
        bar_count: 1,
        divisions: vec![5, 6],
        frame_rounding: FrameRounding::Off,
    };
    assert_eq!(
        answer_typed(&typed).expect_err("start bar 0").version,
        "0.2"
    );
}

// ---------------------------------------------------------------------------
// The typed entries
// ---------------------------------------------------------------------------

fn typed_tempo() -> TypedTempo {
    TypedTempo {
        value: "128".to_owned(),
        note: CountedNote::Quarter,
        dotted: false,
    }
}

fn typed_resolve() -> TypedResolveRequest {
    let coordinate = |bar, span, numerator, denominator| TypedCoordinate {
        bar,
        span,
        fraction: TypedFraction {
            numerator,
            denominator,
        },
    };
    TypedResolveRequest {
        version: "0.2".to_owned(),
        changes: Vec::new(),
        tempo: typed_tempo(),
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 44_100,
        points: vec![
            coordinate(3, 2, 1, 7),
            coordinate(1, 1, 0, 1),
            coordinate(2, 4, 5, 6),
            coordinate(3, 2, 2, 14),
        ],
        divisions: vec![7, 6],
        frame_rounding: FrameRounding::Nearest,
    }
}

const ENCODED_RESOLVE: &str = r#"{"version":"0.2","operation":"resolve","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100,"points":[{"bar":3,"span":2,"fraction":{"numerator":"1","denominator":"7"}},{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},{"bar":2,"span":4,"fraction":{"numerator":"5","denominator":"6"}},{"bar":3,"span":2,"fraction":{"numerator":"2","denominator":"14"}}],"divisions":[7,6],"frameRounding":"nearest"}"#;

fn typed_reexpress() -> TypedReexpressRequest {
    TypedReexpressRequest {
        version: "0.2".to_owned(),
        changes: Vec::new(),
        tempo: typed_tempo(),
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 44_100,
        points: vec![
            TypedPoint::Coordinate(TypedCoordinate {
                bar: 2,
                span: 3,
                fraction: TypedFraction {
                    numerator: 2,
                    denominator: 5,
                },
            }),
            TypedPoint::Frame {
                frame: 123_456,
                remainder: Some(TypedFraction {
                    numerator: 3,
                    denominator: 7,
                }),
            },
            TypedPoint::Frame {
                frame: 0,
                remainder: None,
            },
        ],
        sample_rates: vec![8_000, 44_100, 44_100, 96_000],
        frame_rounding: FrameRounding::Off,
    }
}

const ENCODED_REEXPRESS: &str = r#"{"version":"0.2","operation":"reexpress","tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100,"points":[{"coordinate":{"bar":2,"span":3,"fraction":{"numerator":"2","denominator":"5"}}},{"frame":"123456","remainder":{"numerator":"3","denominator":"7"}},{"frame":"0"}],"sampleRates":[8000,44100,44100,96000]}"#;

#[test]
fn ops_the_typed_entries_give_the_results_of_the_encoded_ones() {
    let encoded = answer_any_encoded(ENCODED_RESOLVE.as_bytes()).expect("answered");
    let typed = answer_resolve_typed(&typed_resolve()).expect("answered");
    assert_eq!(Answer::Resolve(typed), encoded);
    // And the decoded entries agree too.
    let decoded = decode_any_request(ENCODED_RESOLVE.as_bytes()).expect("decodes");
    assert_eq!(answer_any(&decoded), Ok(encoded.clone()));
    let timetravel_contract::AnyRequest::Resolve(request) = decoded else {
        panic!("a resolve request");
    };
    assert_eq!(answer_resolve(&request).map(Answer::Resolve), Ok(encoded));

    let encoded = answer_any_encoded(ENCODED_REEXPRESS.as_bytes()).expect("answered");
    let typed = answer_reexpress_typed(&typed_reexpress()).expect("answered");
    assert_eq!(Answer::Reexpress(typed), encoded);
    let decoded = decode_any_request(ENCODED_REEXPRESS.as_bytes()).expect("decodes");
    assert_eq!(answer_any(&decoded), Ok(encoded.clone()));
    let timetravel_contract::AnyRequest::Reexpress(request) = decoded else {
        panic!("a reexpress request");
    };
    assert_eq!(
        answer_reexpress(&request).map(Answer::Reexpress),
        Ok(encoded)
    );
}

#[test]
fn ops_the_typed_entries_refuse_what_the_encoded_ones_refuse() {
    // The version first: a malformed one, an unsupported one and 0.1.
    let mut request = typed_resolve();
    request.version = "99".to_owned();
    assert_eq!(
        answer_resolve_typed(&request)
            .expect_err("refused")
            .rule
            .as_deref(),
        Some("version-format")
    );
    request.version = "0.9".to_owned();
    assert_eq!(
        answer_resolve_typed(&request).expect_err("refused").code,
        ErrorCode::UnsupportedVersion
    );
    // The operations do not exist in 0.1: `operation` is a field 0.1 does not define.
    request.version = "0.1".to_owned();
    let error = answer_resolve_typed(&request).expect_err("refused");
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.field.as_deref(), Some("operation"));
    assert_eq!(error.rule.as_deref(), Some("unknown-field"));
    assert_eq!(error.version, "0.1");
    let mut request = typed_reexpress();
    request.version = "0.1".to_owned();
    assert_eq!(
        answer_reexpress_typed(&request)
            .expect_err("refused")
            .rule
            .as_deref(),
        Some("unknown-field")
    );

    // A component of a bounded type that is beyond 2^127 - 1 is refused at its path.
    let mut request = typed_resolve();
    request.points[1].fraction.denominator = u128::MAX;
    let error = answer_resolve_typed(&request).expect_err("refused");
    assert_eq!(
        error,
        at_0_2(ContractError::unrepresentable_at(
            "points[1].fraction.denominator"
        ))
    );
    // A frame is signed from 0.6, and -2^127 is the one value of the typed frame whose
    // magnitude is beyond 2^127 - 1: the same refusal, at the frame, as on the wire.
    let mut request = typed_reexpress();
    request.version = "0.6".to_owned();
    request.points[2] = TypedPoint::Frame {
        frame: i128::MIN,
        remainder: None,
    };
    let error = answer_reexpress_typed(&request).expect_err("refused");
    assert_eq!(
        error,
        ContractError::unrepresentable_at("points[2].frame")
            .at_version(&ContractVersion::parse("0.6").expect("0.6"))
    );
    // Before 0.6 the same typed value is refused for its sign, as the wire's `-170141183460469231731687303715884105728` is.
    request.version = "0.2".to_owned();
    assert_eq!(
        answer_reexpress_typed(&request).expect_err("refused"),
        at_0_2(ContractError::decimal_text("points[2].frame"))
    );
    // The counts and the values are the encoded ones.
    let mut request = typed_reexpress();
    request.sample_rates = vec![1; 9];
    assert_eq!(
        answer_reexpress_typed(&request).expect_err("refused"),
        at_0_2(ContractError::sample_rates_per_request())
    );
    let mut request = typed_resolve();
    request.points[0].span = 5;
    assert_eq!(
        answer_resolve_typed(&request).expect_err("refused"),
        at_0_2(ContractError::span_range("points[0].span", 4))
    );
}

#[test]
fn ops_answers_write_the_same_text_on_every_entry() {
    let from_bytes = encode_answer_outcome(&answer_any_encoded(ENCODED_RESOLVE.as_bytes()));
    let typed = answer_resolve_typed(&typed_resolve()).map(Answer::Resolve);
    assert_eq!(from_bytes, encode_answer_outcome(&typed));
    assert!(from_bytes.starts_with(r#"{"kind":"resolve-result","version":"0.2","points":["#));
    let again = encode_answer(&typed.expect("answered"));
    assert_eq!(from_bytes, again);
}
