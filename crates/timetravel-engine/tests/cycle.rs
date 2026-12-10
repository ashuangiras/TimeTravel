//! Tests of `phase` and `unphase` (contract 0.4, sections 2.5, 2.6 and 6.2).
//!
//! Written before the behaviour. The expected numbers are the contract's own
//! (sections 2.5, 2.6 and 6.2, each checked by hand there), `BigRational`
//! formulas written here from the contract text, and the shipped `offset`,
//! which `unphase` must equal. The fixture files are run in `fixtures.rs`.

#[path = "support_0_4.rs"]
mod support;

use timetravel_contract::{ErrorCode, PhaseResult};
use timetravel_engine::api::{
    TypedCoordinate, TypedCycleLength, TypedFraction, TypedInstant, TypedMeter, TypedPhaseRequest,
    TypedSignedFraction, TypedTempo, TypedUnphaseItem, TypedUnphaseRequest, answer_phase_typed,
    answer_unphase_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

use support::{
    Lcg, TA, TB, TC, TE, TF, TG, Tl, brief, coordinate_instant, cycle_length, denom_text, floor_of,
    frac, frame_instant, frame_remainder_instant, int, numer_text, offset_of, offset_request,
    phase_of, phase_request, rat, refused, seconds_instant, time_of, unphase_item, unphase_of,
    unphase_request,
};

type Row = (String, String, String);

/// `(cycle, phase numerator, phase denominator)` of each point.
fn rows(result: &PhaseResult) -> Vec<Row> {
    result
        .points
        .iter()
        .map(|point| {
            (
                point.cycle.clone(),
                point.phase.numerator.clone(),
                point.phase.denominator.clone(),
            )
        })
        .collect()
}

fn row(cycle: &str, numerator: &str, denominator: &str) -> Row {
    (
        cycle.to_owned(),
        numerator.to_owned(),
        denominator.to_owned(),
    )
}

fn summary(result: &PhaseResult) -> Option<(String, String, String, String)> {
    result.cycle_frames.as_ref().map(|frames| {
        (
            frames.numerator.clone(),
            frames.denominator.clone(),
            result
                .loop_cycles
                .clone()
                .expect("loopCycles with cycleFrames"),
            result
                .loop_frames
                .clone()
                .expect("loopFrames with cycleFrames"),
        )
    })
}

fn summary_of(
    frames: &str,
    over: &str,
    cycles: &str,
    loop_frames: &str,
) -> Option<(String, String, String, String)> {
    Some((
        frames.to_owned(),
        over.to_owned(),
        cycles.to_owned(),
        loop_frames.to_owned(),
    ))
}

// ---------------------------------------------------------------------------
// phase: PH1 to PH7
// ---------------------------------------------------------------------------

#[test]
fn phase_ph1_a_three_beat_cycle_in_4_4() {
    let request = phase_request(
        &TA,
        &cycle_length(3, 1, "spans"),
        None,
        &[
            coordinate_instant(1, 1, 0, 1),
            coordinate_instant(1, 4, 0, 1),
            coordinate_instant(2, 2, 1, 2),
        ],
    );
    let result = phase_of(&request);
    assert_eq!(summary(&result), summary_of("72000", "1", "1", "72000"));
    assert_eq!(
        rows(&result),
        [row("0", "0", "1"), row("1", "0", "1"), row("1", "5", "6")]
    );
    assert_eq!(result.version, "0.4");
}

#[test]
fn phase_ph2_a_cycle_that_is_not_a_whole_number_of_frames() {
    let request = phase_request(
        &TB,
        &cycle_length(1, 1000, "seconds"),
        None,
        &[coordinate_instant(1, 1, 1, 5)],
    );
    let result = phase_of(&request);
    assert_eq!(summary(&result), summary_of("441", "10", "10", "441"));
    assert_eq!(rows(&result), [row("93", "3", "4")]);
}

#[test]
fn phase_ph3_a_dotted_quarter_over_7_8_and_with_an_anchor() {
    let cycle = cycle_length(3, 8, "whole-notes");
    let plain = phase_of(&phase_request(
        &TC,
        &cycle,
        None,
        &[
            coordinate_instant(2, 1, 0, 1),
            coordinate_instant(4, 1, 0, 1),
        ],
    ));
    assert_eq!(summary(&plain), summary_of("36000", "1", "1", "36000"));
    assert_eq!(rows(&plain), [row("2", "1", "3"), row("7", "0", "1")]);
    // PH3b: the anchor is (1,2,0), frame 24,000; the origin is 2/3 of a cycle before it.
    let anchored = phase_of(&phase_request(
        &TC,
        &cycle,
        Some(&coordinate_instant(1, 2, 0, 1)),
        &[
            coordinate_instant(2, 1, 0, 1),
            coordinate_instant(4, 1, 0, 1),
            coordinate_instant(1, 1, 0, 1),
        ],
    ));
    assert_eq!(
        rows(&anchored),
        [row("1", "2", "3"), row("6", "1", "3"), row("-1", "1", "3")]
    );
}

#[test]
fn phase_ph4_a_span_cycle_over_an_uneven_meter_counts_spans_and_has_no_summary() {
    let result = phase_of(&phase_request(
        &TC,
        &cycle_length(1, 1, "spans"),
        None,
        &[coordinate_instant(1, 3, 1, 2)],
    ));
    assert_eq!(summary(&result), None);
    assert!(result.loop_cycles.is_none() && result.loop_frames.is_none());
    assert_eq!(rows(&result), [row("2", "1", "2")]);
}

#[test]
fn phase_ph4b_a_constant_two_span_cycle_in_2_3_2_3_is_not_reported_in_frames() {
    let instants = [
        coordinate_instant(1, 2, 0, 1),
        coordinate_instant(1, 3, 0, 1),
        coordinate_instant(1, 4, 1, 2),
        coordinate_instant(2, 1, 0, 1),
    ];
    let spans = phase_of(&phase_request(
        &TG,
        &cycle_length(2, 1, "spans"),
        None,
        &instants,
    ));
    assert_eq!(summary(&spans), None, "none of the three supported cases");
    assert_eq!(
        rows(&spans),
        [
            row("0", "1", "2"),
            row("1", "0", "1"),
            row("1", "3", "4"),
            row("2", "0", "1")
        ]
    );
    // The same instants against 60,000 frames (every two-span cycle is that long
    // from any anchor): the summary is reported and the phases are elapsed-time ones.
    let frames = phase_of(&phase_request(
        &TG,
        &cycle_length(60_000, 1, "frames"),
        None,
        &instants,
    ));
    assert_eq!(summary(&frames), summary_of("60000", "1", "1", "60000"));
    assert_eq!(
        rows(&frames),
        [
            row("0", "2", "5"),
            row("1", "0", "1"),
            row("1", "7", "10"),
            row("2", "0", "1")
        ]
    );
}

#[test]
fn phase_ph5_a_span_cycle_counts_spans_and_a_bar_cycle_counts_time() {
    let points = [
        coordinate_instant(1, 3, 1, 2),
        coordinate_instant(2, 1, 0, 1),
        coordinate_instant(2, 3, 0, 1),
    ];
    let spans = phase_of(&phase_request(
        &TC,
        &cycle_length(3, 1, "spans"),
        None,
        &points,
    ));
    // Three spans are a whole bar of TC, so the summary is reported.
    assert_eq!(summary(&spans), summary_of("84000", "1", "1", "84000"));
    assert_eq!(
        rows(&spans),
        [row("0", "5", "6"), row("1", "0", "1"), row("1", "2", "3")]
    );
    // One bar: the same first instant is 66,000 of 84,000 frames in.
    let bars = phase_of(&phase_request(
        &TC,
        &cycle_length(1, 1, "bars"),
        None,
        &points,
    ));
    assert_eq!(rows(&bars)[0], row("0", "11", "14"));
    assert_eq!(summary(&bars), summary_of("84000", "1", "1", "84000"));
}

#[test]
fn phase_ph6_a_loop_of_82687_and_a_half_frames_keeps_every_phase_exact() {
    let frames = [
        frame_instant("0"),
        frame_instant("82687"),
        frame_instant("82688"),
        frame_instant("165374"),
        frame_instant("165375"),
        frame_instant("165376"),
        frame_remainder_instant("82687", 1, 2),
    ];
    let result = phase_of(&phase_request(
        &TB,
        &cycle_length(1, 1, "bars"),
        None,
        &frames,
    ));
    assert_eq!(summary(&result), summary_of("165375", "2", "2", "165375"));
    assert_eq!(
        rows(&result),
        [
            row("0", "0", "1"),
            row("0", "165374", "165375"),
            row("1", "1", "165375"),
            row("1", "165373", "165375"),
            row("2", "0", "1"),
            row("2", "2", "165375"),
            row("1", "0", "1"),
        ]
    );
    let coordinates: Vec<(i64, u64, String, String)> = result
        .points
        .iter()
        .map(|p| {
            (
                p.coordinate.bar,
                p.coordinate.span,
                p.coordinate.fraction.numerator.clone(),
                p.coordinate.fraction.denominator.clone(),
            )
        })
        .collect();
    assert_eq!(
        coordinates[1],
        (1, 4, "165371".to_owned(), "165375".to_owned())
    );
    assert_eq!(coordinates[2], (2, 1, "4".to_owned(), "165375".to_owned()));
    assert_eq!(coordinates[4], (3, 1, "0".to_owned(), "1".to_owned()));
    assert_eq!(coordinates[6], (2, 1, "0".to_owned(), "1".to_owned()));
}

#[test]
fn phase_ph7_a_boundary_belongs_to_the_later_cycle_and_the_phase_is_never_one() {
    let result = phase_of(&phase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        None,
        &[
            frame_instant("95999"),
            frame_instant("96000"),
            frame_instant("96001"),
        ],
    ));
    assert_eq!(
        rows(&result),
        [
            row("0", "95999", "96000"),
            row("1", "0", "1"),
            row("1", "1", "96000")
        ]
    );
    // PH7b: instants before the anchor have negative cycle indices and a phase in [0, 1).
    let negative = phase_of(&phase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        Some(&coordinate_instant(2, 1, 0, 1)),
        &[
            frame_instant("0"),
            frame_instant("48000"),
            frame_instant("96000"),
            frame_instant("192000"),
        ],
    ));
    assert_eq!(
        rows(&negative),
        [
            row("-1", "0", "1"),
            row("-1", "1", "2"),
            row("0", "0", "1"),
            row("1", "0", "1")
        ]
    );
}

#[test]
fn phase_an_instant_is_a_coordinate_a_frame_or_seconds_and_all_three_agree() {
    // Bar 2 of TB: coordinate (2,1,0), frame 82,687 + 1/2, and 15/8 seconds.
    let forms = [
        coordinate_instant(2, 1, 0, 1),
        frame_remainder_instant("82687", 1, 2),
        seconds_instant(15, 8),
    ];
    let results: Vec<PhaseResult> = forms
        .iter()
        .map(|form| {
            phase_of(&phase_request(
                &TB,
                &cycle_length(1, 1, "bars"),
                None,
                std::slice::from_ref(form),
            ))
        })
        .collect();
    assert_eq!(results[0], results[1]);
    assert_eq!(results[1], results[2]);
    assert_eq!(rows(&results[0]), [row("1", "0", "1")]);
    // The same three forms as the anchor.
    let anchored: Vec<PhaseResult> = forms
        .iter()
        .map(|form| {
            phase_of(&phase_request(
                &TB,
                &cycle_length(1, 1, "bars"),
                Some(form),
                &[frame_instant("165375")],
            ))
        })
        .collect();
    assert_eq!(anchored[0], anchored[1]);
    assert_eq!(anchored[1], anchored[2]);
    assert_eq!(rows(&anchored[0]), [row("1", "0", "1")]);
    // Seconds on a whole-note cycle: frame 22,050 is 4/15 of 82,687.5 frames.
    let seconds = phase_of(&phase_request(
        &TB,
        &cycle_length(1, 1, "whole-notes"),
        None,
        &[seconds_instant(1, 2)],
    ));
    assert_eq!(rows(&seconds), [row("0", "4", "15")]);
    let point = &seconds.points[0].coordinate;
    assert_eq!(
        (
            point.bar,
            point.span,
            point.fraction.numerator.as_str(),
            point.fraction.denominator.as_str()
        ),
        (1, 2, "1", "15")
    );
}

#[test]
fn phase_an_empty_list_of_points_answers_with_the_summary_alone() {
    let result = phase_of(&phase_request(&TA, &cycle_length(1, 1, "bars"), None, &[]));
    assert!(result.points.is_empty());
    assert_eq!(summary(&result), summary_of("96000", "1", "1", "96000"));
}

// ---------------------------------------------------------------------------
// The metadata conditions (the supported cases, and only them)
// ---------------------------------------------------------------------------

#[test]
fn phase_the_cycle_summary_is_present_in_the_supported_cases_and_absent_otherwise() {
    // (timeline, amount, unit, present): the three supported cases of contract 2.5.
    let cases: [(&Tl, i128, i128, &str, bool); 14] = [
        // 1. a time unit: always.
        (&TG, 60_000, 1, "frames", true),
        (&TG, 1, 2, "seconds", true),
        (&TG, 3, 8, "whole-notes", true),
        (&TG, 1, 3, "bars", true),
        // 2. spans with all spans equal.
        (&TA, 3, 1, "spans", true),
        (&TA, 1, 2, "spans", true),
        (&TB, 7, 1, "spans", true),
        // 3. spans with a whole multiple of the spans in a bar.
        (&TC, 3, 1, "spans", true),
        (&TC, 6, 1, "spans", true),
        (&TG, 8, 1, "spans", true),
        // None of the three: unequal spans and not a whole number of bars.
        (&TC, 1, 1, "spans", false),
        (&TC, 2, 1, "spans", false),
        (&TG, 2, 1, "spans", false),
        (&TC, 3, 2, "spans", false),
    ];
    for (tl, numerator, denominator, unit, present) in cases {
        let result = phase_of(&phase_request(
            tl,
            &cycle_length(numerator, denominator, unit),
            None,
            &[],
        ));
        assert_eq!(
            result.cycle_frames.is_some(),
            present,
            "{} {numerator}/{denominator} {unit}",
            tl.name
        );
        assert_eq!(result.loop_cycles.is_some(), present);
        assert_eq!(result.loop_frames.is_some(), present);
    }
}

#[test]
fn phase_the_summary_is_the_length_in_frames_with_its_denominator_and_numerator() {
    // TB: 1/7 of a bar is 165,375/14 = 23,625/2 frames.
    let result = phase_of(&phase_request(&TB, &cycle_length(1, 7, "bars"), None, &[]));
    let frames = result.cycle_frames.expect("a summary");
    assert_eq!(
        (frames.numerator.as_str(), frames.denominator.as_str()),
        ("23625", "2")
    );
    assert_eq!(result.loop_cycles.as_deref(), Some("2"));
    assert_eq!(result.loop_frames.as_deref(), Some("23625"));
}

#[test]
fn phase_a_summary_beyond_the_bound_is_refused_at_the_cycle_length_before_any_point() {
    let big = "170141183460469231731687303715884105727";
    // (2^127 - 1) whole notes of TA, 96,000 frames each: the length in frames is beyond the bound.
    let request = format!(
        r#"{{"version":"0.4","operation":"phase",{},"cycleLength":{{"amount":{{"numerator":"{big}","denominator":"1"}},"unit":"whole-notes"}},"points":[{{"frame":"73075078125"}}]}}"#,
        TA.json
    );
    // Even though the point is also bad (TA's timeline ends well before it is a
    // problem for TE, so use a frame beyond bar 1,010,000 of TA).
    let beyond = request.replace("73075078125", "96960000000");
    assert_eq!(
        brief(&refused(&beyond)),
        "unrepresentable-value cycleLength exact-value-bound"
    );
    // Not in the supported cases there is no summary, so no refusal: TC, a span
    // cycle of 2^127 - 1 spans (not a whole number of bars).
    let unsupported = format!(
        r#"{{"version":"0.4","operation":"phase",{},"cycleLength":{{"amount":{{"numerator":"{big}","denominator":"1"}},"unit":"spans"}},"points":[]}}"#,
        TC.json
    );
    let result = phase_of(&unsupported);
    assert_eq!(summary(&result), None);
}

// ---------------------------------------------------------------------------
// phase: bounds and errors
// ---------------------------------------------------------------------------

#[test]
fn phase_the_derived_values_are_checked_in_the_contracts_order() {
    let one_bar = cycle_length(1, 1, "bars");
    // An instant in a bar above 1,010,000: a coordinate at its own path, a frame
    // or seconds at the instant.
    let error = refused(&phase_request(
        &TA,
        &one_bar,
        None,
        &[coordinate_instant(1_010_001, 1, 0, 1)],
    ));
    assert_eq!(
        brief(&error),
        "limit-exceeded points[0].coordinate.bar bar-number"
    );
    let error = refused(&phase_request(
        &TA,
        &one_bar,
        None,
        &[frame_instant("96960000000")],
    ));
    assert_eq!(brief(&error), "limit-exceeded points[0] bar-number");
    assert_eq!(error.message, "Points[0] is in a bar above 1010000.");
    let error = refused(&phase_request(
        &TA,
        &one_bar,
        None,
        &[seconds_instant(2_020_000, 1)],
    ));
    assert_eq!(brief(&error), "limit-exceeded points[0] bar-number");
    // The anchor is judged before the points.
    let error = refused(&phase_request(
        &TA,
        &one_bar,
        Some(&frame_instant("96960000000")),
        &[frame_instant("96960000000")],
    ));
    assert_eq!(brief(&error), "limit-exceeded anchor bar-number");
    let error = refused(&phase_request(
        &TA,
        &one_bar,
        Some(&coordinate_instant(1_010_001, 1, 0, 1)),
        &[],
    ));
    assert_eq!(
        brief(&error),
        "limit-exceeded anchor.coordinate.bar bar-number"
    );
    // The first failing point in order is reported.
    let error = refused(&phase_request(
        &TA,
        &one_bar,
        None,
        &[
            frame_instant("0"),
            frame_instant("96960000000"),
            frame_instant("96960000001"),
        ],
    ));
    assert_eq!(brief(&error), "limit-exceeded points[1] bar-number");
    // The last instant of the timeline is valid.
    let last = phase_of(&phase_request(
        &TA,
        &one_bar,
        None,
        &[frame_instant("96959999999")],
    ));
    assert_eq!(last.points[0].coordinate.bar, 1_010_000);
}

#[test]
fn phase_and_unphase_judge_an_invalid_anchor_before_an_invalid_cycle_summary() {
    // Contract 2.8, step 7: the anchor is judged first, then the cycle summary, then
    // each point or item. Both the anchor and the summary are invalid here: a cycle
    // of 2^127 - 1 whole notes has a length in frames beyond the bound.
    let big = "170141183460469231731687303715884105727";
    let huge =
        format!(r#"{{"amount":{{"numerator":"{big}","denominator":"1"}},"unit":"whole-notes"}}"#);
    let beyond_frame = frame_instant("96960000000");
    let beyond_coordinate = coordinate_instant(1_010_001, 1, 0, 1);
    for (anchor, expected) in [
        (&beyond_frame, "limit-exceeded anchor bar-number"),
        (
            &beyond_coordinate,
            "limit-exceeded anchor.coordinate.bar bar-number",
        ),
    ] {
        let phase = phase_request(&TA, &huge, Some(anchor), &[frame_instant("0")]);
        assert_eq!(brief(&refused(&phase)), expected);
        let unphase = unphase_request(
            &TA,
            &huge,
            Some(anchor),
            &[unphase_item(0, 0, 1)],
            &[],
            false,
        );
        assert_eq!(brief(&refused(&unphase)), expected);
    }
    // With a valid anchor the same cycle is refused at the cycle length.
    let phase = phase_request(&TA, &huge, None, &[frame_instant("0")]);
    assert_eq!(
        brief(&refused(&phase)),
        "unrepresentable-value cycleLength exact-value-bound"
    );
    let unphase = unphase_request(&TA, &huge, None, &[unphase_item(0, 0, 1)], &[], false);
    assert_eq!(
        brief(&refused(&unphase)),
        "unrepresentable-value cycleLength exact-value-bound"
    );
}

#[test]
fn phase_a_cycle_index_beyond_the_bound_is_unrepresentable_at_the_point() {
    let tiny = "170141183460469231731687303715884105727";
    let request = format!(
        r#"{{"version":"0.4","operation":"phase",{},"cycleLength":{{"amount":{{"numerator":"1","denominator":"{tiny}"}},"unit":"frames"}},"points":[{{"frame":"0"}},{{"frame":"96000"}}]}}"#,
        TA.json
    );
    let error = refused(&request);
    assert_eq!(
        brief(&error),
        "unrepresentable-value points[1] exact-value-bound"
    );
}

#[test]
fn phase_the_cycle_length_is_checked_before_the_anchor_and_the_points() {
    let points = [frame_instant("0")];
    let error = refused(&phase_request(
        &TA,
        &cycle_length(0, 1, "bars"),
        None,
        &points,
    ));
    assert_eq!(
        brief(&error),
        "invalid-field cycleLength.amount greater-than-zero"
    );
    assert_eq!(
        error.message,
        "Cycle length amount must be greater than zero."
    );
    let error = refused(&phase_request(
        &TA,
        &cycle_length(1, 0, "bars"),
        None,
        &points,
    ));
    assert_eq!(
        brief(&error),
        "invalid-field cycleLength.amount.denominator positive-whole-number"
    );
    let error = refused(&phase_request(
        &TA,
        &cycle_length(1, 1, "beats"),
        None,
        &points,
    ));
    assert_eq!(
        brief(&error),
        "invalid-field cycleLength.unit allowed-value"
    );
    // A bad cycle length is found before a bad anchor and a bad point.
    let error = refused(&phase_request(
        &TA,
        &cycle_length(0, 1, "bars"),
        Some(&coordinate_instant(1_010_001, 1, 0, 1)),
        &[coordinate_instant(1, 9, 0, 1)],
    ));
    assert_eq!(
        brief(&error),
        "invalid-field cycleLength.amount greater-than-zero"
    );
    // The span of an instant is judged against the beat spans of a bar.
    let error = refused(&phase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        None,
        &[coordinate_instant(1, 5, 0, 1)],
    ));
    assert_eq!(
        brief(&error),
        "invalid-field points[0].coordinate.span allowed-range"
    );
    // The fraction of a coordinate is below 1.
    let error = refused(&phase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        None,
        &[coordinate_instant(1, 1, 1, 1)],
    ));
    assert_eq!(
        brief(&error),
        "invalid-field points[0].coordinate.fraction allowed-range"
    );
}

#[test]
fn phase_the_count_of_points_is_checked_as_supplied_before_any_point() {
    let one_bar = cycle_length(1, 1, "bars");
    let at_limit: Vec<String> = (0..10_000).map(|_| frame_instant("0")).collect();
    assert_eq!(
        phase_of(&phase_request(&TA, &one_bar, None, &at_limit))
            .points
            .len(),
        10_000
    );
    // 10,001 entries, the first of which is also bad: the count is judged first.
    let mut beyond: Vec<String> = vec![frame_instant("96960000000")];
    beyond.extend((0..10_000).map(|_| frame_instant("0")));
    let error = refused(&phase_request(&TA, &one_bar, None, &beyond));
    assert_eq!(brief(&error), "limit-exceeded points points-per-request");
}

// ---------------------------------------------------------------------------
// unphase: UP1 to UP4 and the errors
// ---------------------------------------------------------------------------

#[test]
fn unphase_up1_the_loop_does_not_drift_up_to_the_last_bar() {
    let cycles = [0_i128, 1, 2, 3, 10, 1_000, 1_009_999];
    let items: Vec<String> = cycles
        .iter()
        .map(|cycle| unphase_item(*cycle, 0, 1))
        .collect();
    let result = unphase_of(&unphase_request(
        &TB,
        &cycle_length(1, 1, "bars"),
        None,
        &items,
        &[],
        true,
    ));
    assert_eq!(
        result
            .cycle_frames
            .as_ref()
            .map(|f| (f.numerator.as_str(), f.denominator.as_str())),
        Some(("165375", "2"))
    );
    assert_eq!(result.loop_cycles.as_deref(), Some("2"));
    assert_eq!(result.loop_frames.as_deref(), Some("165375"));
    for (position, cycle) in result.points.iter().zip(cycles) {
        // Position k of a 1-bar cycle is k x 165,375/2 frames exactly.
        assert_eq!(time_of(position), rat(165_375 * cycle, 2), "cycle {cycle}");
        assert_eq!(
            position.coordinate.bar,
            i64::try_from(cycle + 1).expect("a bar")
        );
        assert_eq!(
            (
                position.coordinate.span,
                position.coordinate.fraction.numerator.as_str()
            ),
            (1, "0")
        );
    }
    let last = result.points.last().expect("a point");
    assert_eq!(last.time.frame, "83514292312");
    assert_eq!(last.nearest_frame.as_deref(), Some("83514292313"));
    assert_eq!(last.coordinate.bar, 1_010_000);
    // A loop rounded to 82,688 frames would be 504,999.5 frames late there.
    assert_eq!(
        rat(82_688, 1) * int(1_009_999) - time_of(last),
        rat(1_009_999, 2)
    );
}

#[test]
fn unphase_up4_two_span_cycles_in_2_2_3_are_48000_60000_and_60000_frames_long() {
    let items = [
        unphase_item(0, 1, 2),
        unphase_item(1, 0, 1),
        unphase_item(1, 1, 2),
        unphase_item(2, 0, 1),
        unphase_item(3, 0, 1),
        unphase_item(4, 0, 1),
    ];
    let result = unphase_of(&unphase_request(
        &TC,
        &cycle_length(2, 1, "spans"),
        None,
        &items,
        &[],
        false,
    ));
    assert!(
        result.cycle_frames.is_none(),
        "a 2-span cycle has no cycleFrames"
    );
    let frames: Vec<&str> = result
        .points
        .iter()
        .map(|p| p.time.frame.as_str())
        .collect();
    assert_eq!(
        frames,
        ["24000", "48000", "84000", "108000", "168000", "216000"]
    );
    let coordinates: Vec<(i64, u64)> = result
        .points
        .iter()
        .map(|p| (p.coordinate.bar, p.coordinate.span))
        .collect();
    assert_eq!(
        coordinates,
        [(1, 2), (1, 3), (2, 1), (2, 2), (3, 1), (3, 3)]
    );
    assert!(
        result
            .points
            .iter()
            .all(|p| p.coordinate.fraction.numerator == "0")
    );
}

#[test]
fn unphase_a_negative_cycle_index_is_valid_while_the_position_is_inside_the_timeline() {
    let anchor = coordinate_instant(2, 1, 0, 1);
    let result = unphase_of(&unphase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        Some(&anchor),
        &[unphase_item(-1, 1, 2)],
        &[],
        false,
    ));
    assert_eq!(result.points[0].time.frame, "48000");
    assert_eq!(
        (
            result.points[0].coordinate.bar,
            result.points[0].coordinate.span
        ),
        (1, 3)
    );
    // Exactly the origin is valid.
    let origin = unphase_of(&unphase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        Some(&anchor),
        &[unphase_item(-1, 0, 1)],
        &[],
        false,
    ));
    assert_eq!(origin.points[0].time.frame, "0");
    // Before it is `before-origin`, at the cycle index, never clamped.
    let error = refused(&unphase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        None,
        &[unphase_item(-1, 1, 2)],
        &[],
        false,
    ));
    assert_eq!(brief(&error), "invalid-field items[0].cycle before-origin");
    assert_eq!(
        error.message,
        "Items[0] cycle lands before the start of bar 1."
    );
}

#[test]
fn unphase_a_phase_of_one_is_refused_and_a_position_in_bar_1010001_is_a_bar_limit() {
    let one_bar = cycle_length(1, 1, "bars");
    let error = refused(&unphase_request(
        &TA,
        &one_bar,
        None,
        &[unphase_item(0, 1, 1)],
        &[],
        false,
    ));
    assert_eq!(brief(&error), "invalid-field items[0].phase allowed-range");
    assert_eq!(
        error.message,
        "Items[0] phase must be at least 0 and less than 1."
    );
    let error = refused(&unphase_request(
        &TA,
        &one_bar,
        None,
        &[unphase_item(1_010_000, 0, 1)],
        &[],
        false,
    ));
    assert_eq!(brief(&error), "limit-exceeded items[0].cycle bar-number");
    assert_eq!(
        error.message,
        "Items[0] cycle lands in a bar above 1010000."
    );
    // Cycle 1,009,999 is valid; the first item in order that fails is reported.
    let error = refused(&unphase_request(
        &TA,
        &one_bar,
        None,
        &[
            unphase_item(1_009_999, 0, 1),
            unphase_item(1_010_000, 0, 1),
            unphase_item(-1, 0, 1),
        ],
        &[],
        false,
    ));
    assert_eq!(brief(&error), "limit-exceeded items[1].cycle bar-number");
}

#[test]
fn unphase_a_required_output_beyond_the_bound_is_unrepresentable_at_the_item() {
    // A cycle of 1/(2^127 - 1) frames and a phase of 1/(2^127 - 3): the time is
    // 1/((2^127 - 1)(2^127 - 3)) of a frame, whose reduced remainder is beyond the bound.
    let p1 = "170141183460469231731687303715884105727";
    let p2 = "170141183460469231731687303715884105725";
    let request = format!(
        r#"{{"version":"0.4","operation":"unphase",{},"cycleLength":{{"amount":{{"numerator":"1","denominator":"{p1}"}},"unit":"frames"}},"items":[{{"cycle":"0","phase":{{"numerator":"0","denominator":"1"}}}},{{"cycle":"0","phase":{{"numerator":"1","denominator":"{p2}"}}}}]}}"#,
        TA.json
    );
    let error = refused(&request);
    assert_eq!(
        brief(&error),
        "unrepresentable-value items[1] exact-value-bound"
    );
}

#[test]
fn unphase_checks_its_shapes_values_and_counts_in_the_contracts_order() {
    let one_bar = cycle_length(1, 1, "bars");
    // The count of items is judged as supplied, before any entry.
    let mut items: Vec<String> = vec![unphase_item(-5, 0, 1)];
    items.extend((0..10_000).map(|_| unphase_item(0, 0, 1)));
    let error = refused(&unphase_request(&TA, &one_bar, None, &items, &[], false));
    assert_eq!(brief(&error), "limit-exceeded items points-per-request");
    // A phase numerator beyond the bound is unrepresentable at its own path.
    let big = "170141183460469231731687303715884105728";
    let request = unphase_request(&TA, &one_bar, None, &[unphase_item(0, 0, 1)], &[], false)
        .replace(
            r#""numerator":"0","denominator":"1"}}"#,
            &format!(r#""numerator":"{big}","denominator":"1"}}}}"#),
        );
    let error = refused(&request);
    assert_eq!(
        brief(&error),
        "unrepresentable-value items[0].phase.numerator exact-value-bound"
    );
    // A bad frame rounding word is found after the items.
    let request = unphase_request(&TA, &one_bar, None, &[unphase_item(0, 0, 1)], &[], true)
        .replace(r#""frameRounding":"nearest""#, r#""frameRounding":"floor""#);
    assert_eq!(
        brief(&refused(&request)),
        "invalid-field frameRounding allowed-value"
    );
    // `divisions` decide each point's divisions and the (full) unavailable list.
    let result = unphase_of(&unphase_request(
        &TC,
        &cycle_length(1, 1, "bars"),
        None,
        &[unphase_item(1, 0, 1)],
        &[2, 30_000],
        false,
    ));
    assert_eq!(result.points[0].divisions, [2]);
    let listed: Vec<(u64, u64)> = result
        .unavailable_spans
        .iter()
        .map(|e| (e.division, e.span))
        .collect();
    assert_eq!(
        listed,
        [(30_000, 1), (30_000, 2)],
        "the whole list, as `offset` has it"
    );
}

// ---------------------------------------------------------------------------
// The properties: inverse both ways, and unphase = offset of the anchor
// ---------------------------------------------------------------------------

/// A cycle length under test: its wire form and its parts.
struct Cycle {
    tl: &'static Tl,
    amount: (i128, i128),
    unit: &'static str,
}

fn cycles() -> Vec<Cycle> {
    vec![
        Cycle {
            tl: &TA,
            amount: (1, 3),
            unit: "bars",
        },
        Cycle {
            tl: &TA,
            amount: (3, 1),
            unit: "spans",
        },
        Cycle {
            tl: &TB,
            amount: (3, 7),
            unit: "whole-notes",
        },
        Cycle {
            tl: &TB,
            amount: (1, 1000),
            unit: "seconds",
        },
        Cycle {
            tl: &TC,
            amount: (2, 1),
            unit: "spans",
        },
        Cycle {
            tl: &TC,
            amount: (5, 3),
            unit: "bars",
        },
        Cycle {
            tl: &TG,
            amount: (2, 1),
            unit: "spans",
        },
        Cycle {
            tl: &TG,
            amount: (60_000, 1),
            unit: "frames",
        },
        Cycle {
            tl: &TE,
            amount: (7, 2),
            unit: "spans",
        },
        Cycle {
            tl: &TF,
            amount: (11, 5),
            unit: "bars",
        },
    ]
}

/// A random anchor: its coordinate and its wire form.
fn random_anchor(random: &mut Lcg, tl: &Tl) -> (i64, u64, i128, i128, String) {
    let bar = i64::try_from(random.below(3) + 1).expect("a bar");
    let span = random.below(tl.spans() as u64) + 1;
    let denominator = i128::from(random.below(7)) + 1;
    let numerator = i128::from(random.below(u64::try_from(denominator).expect("small")));
    let reduced = rat(numerator, denominator);
    let (n, d) = (
        numer_text(&reduced).parse().expect("small"),
        denom_text(&reduced).parse().expect("small"),
    );
    (bar, span, n, d, coordinate_instant(bar, span, n, d))
}

#[test]
fn unphase_property_phase_of_unphase_returns_the_cycle_and_the_phase() {
    let mut random = Lcg(0x1A_7E_55);
    for cycle in cycles() {
        let tl = cycle.tl;
        let length = cycle_length(cycle.amount.0, cycle.amount.1, cycle.unit);
        for case in 0..8 {
            let (.., anchor) = random_anchor(&mut random, tl);
            let index = i128::from(random.below(30));
            let denominator = i128::from(random.below(12)) + 1;
            let numerator = i128::from(random.below(u64::try_from(denominator).expect("small")));
            let item = unphase_item(index, numerator, denominator);
            let moved = unphase_of(&unphase_request(
                tl,
                &length,
                Some(&anchor),
                &[item],
                &[],
                false,
            ));
            // Phase the position back, as a coordinate (exact for every unit).
            let at = &moved.points[0];
            let back = phase_of(&phase_request(
                tl,
                &length,
                Some(&anchor),
                &[coordinate_instant(
                    at.coordinate.bar,
                    at.coordinate.span,
                    at.coordinate.fraction.numerator.parse().expect("small"),
                    at.coordinate.fraction.denominator.parse().expect("small"),
                )],
            ));
            let reduced = rat(numerator, denominator);
            assert_eq!(
                rows(&back),
                [row(
                    &index.to_string(),
                    &numer_text(&reduced),
                    &denom_text(&reduced)
                )],
                "{} {:?} case {case}",
                tl.name,
                cycle.amount
            );
        }
    }
}

#[test]
fn unphase_property_unphase_of_phase_returns_the_instant() {
    let mut random = Lcg(0x0B_AC_4F);
    for cycle in cycles() {
        let tl = cycle.tl;
        let length = cycle_length(cycle.amount.0, cycle.amount.1, cycle.unit);
        for case in 0..8 {
            let (.., anchor) = random_anchor(&mut random, tl);
            // A random time, a whole frame and a remainder, in the first 200 bars.
            let frame = i128::from(random.below(15_000_000));
            let denominator = i128::from(random.below(9)) + 1;
            let numerator = i128::from(random.below(u64::try_from(denominator).expect("small")));
            let instant = frame_remainder_instant(&frame.to_string(), numerator, denominator);
            let phased = phase_of(&phase_request(
                tl,
                &length,
                Some(&anchor),
                std::slice::from_ref(&instant),
            ));
            let point = &phased.points[0];
            let item = format!(
                r#"{{"cycle":"{}","phase":{}}}"#,
                point.cycle,
                frac(
                    point.phase.numerator.parse().expect("small"),
                    point.phase.denominator.parse().expect("small")
                )
            );
            let moved = unphase_of(&unphase_request(
                tl,
                &length,
                Some(&anchor),
                &[item],
                &[],
                false,
            ));
            assert_eq!(
                time_of(&moved.points[0]),
                int(frame) + rat(numerator, denominator),
                "{} {:?} case {case}",
                tl.name,
                cycle.amount
            );
        }
    }
}

#[test]
fn unphase_property_equals_offset_of_the_anchor_by_cycle_plus_phase_times_length() {
    let mut random = Lcg(0xFF_5E_70);
    for cycle in cycles() {
        let tl = cycle.tl;
        let length = cycle_length(cycle.amount.0, cycle.amount.1, cycle.unit);
        for case in 0..8 {
            let (bar, span, n, d, anchor) = random_anchor(&mut random, tl);
            let index = i128::from(random.below(25));
            let phase_d = i128::from(random.below(9)) + 1;
            let phase_n = i128::from(random.below(u64::try_from(phase_d).expect("small")));
            let moved = unphase_of(&unphase_request(
                tl,
                &length,
                Some(&anchor),
                &[unphase_item(index, phase_n, phase_d)],
                &[3, 5],
                true,
            ));
            // (cycle + phase) x length as one fraction.
            let total =
                (rat(index, 1) + rat(phase_n, phase_d)) * rat(cycle.amount.0, cycle.amount.1);
            let offset = offset_of(&offset_request(
                tl,
                (bar, span, n, d),
                (
                    numer_text(&total).parse().expect("small"),
                    denom_text(&total).parse().expect("small"),
                ),
                cycle.unit,
            ));
            // The offset request carries no rounding and no divisions; compare the position
            // without them.
            let mut got = moved.points[0].clone();
            got.nearest_frame = None;
            got.divisions = Vec::new();
            assert_eq!(
                got, offset.points[0],
                "{} {:?} case {case}",
                tl.name, cycle.amount
            );
        }
    }
}

#[test]
fn phase_span_progress_differs_from_elapsed_time_progress_by_design() {
    // TC: the instant (1,3,1/2) is 66,000 of 84,000 frames into the bar and 5/6 of three spans.
    let spans = phase_of(&phase_request(
        &TC,
        &cycle_length(3, 1, "spans"),
        None,
        &[coordinate_instant(1, 3, 1, 2)],
    ));
    let time = phase_of(&phase_request(
        &TC,
        &cycle_length(84_000, 1, "frames"),
        None,
        &[coordinate_instant(1, 3, 1, 2)],
    ));
    assert_eq!(rows(&spans), [row("0", "5", "6")]);
    assert_eq!(rows(&time), [row("0", "11", "14")]);
    // And the frames of the spans cycles do not repeat evenly: 2-span cycles of TC.
    let starts = unphase_of(&unphase_request(
        &TC,
        &cycle_length(2, 1, "spans"),
        None,
        &(0..6).map(|k| unphase_item(k, 0, 1)).collect::<Vec<_>>(),
        &[],
        false,
    ));
    let frames: Vec<i128> = starts
        .points
        .iter()
        .map(|p| floor_of(&time_of(p)))
        .collect();
    let lengths: Vec<i128> = frames.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert_eq!(lengths, [48_000, 60_000, 60_000, 48_000, 60_000]);
}

// ---------------------------------------------------------------------------
// The typed entries
// ---------------------------------------------------------------------------

fn typed_meter_tempo() -> (TypedTempo, TypedMeter) {
    (
        TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        TypedMeter {
            numerator: 4,
            denominator: 4,
        },
    )
}

#[test]
fn phase_and_unphase_the_typed_entries_answer_what_the_decoded_ones_answer() {
    use timetravel_contract::DurationUnit;
    let (tempo, meter) = typed_meter_tempo();
    let origin = TypedInstant::Coordinate(TypedCoordinate {
        bar: 1,
        span: 1,
        fraction: TypedFraction {
            numerator: 0,
            denominator: 1,
        },
    });
    let phase = TypedPhaseRequest {
        version: "0.4".to_owned(),
        changes: Vec::new(),
        tempo: tempo.clone(),
        meter,
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        cycle_length: TypedCycleLength {
            amount: TypedFraction {
                numerator: 3,
                denominator: 1,
            },
            unit: DurationUnit::Spans,
        },
        anchor: origin,
        points: vec![
            TypedInstant::Frame {
                frame: 120_000,
                remainder: Some(TypedFraction {
                    numerator: 1,
                    denominator: 2,
                }),
            },
            TypedInstant::Seconds(TypedSignedFraction {
                numerator: 5,
                denominator: 2,
            }),
        ],
    };
    let typed = answer_phase_typed(&phase).expect("a valid request");
    let decoded = phase_of(&phase_request(
        &TA,
        &cycle_length(3, 1, "spans"),
        None,
        &[
            frame_remainder_instant("120000", 1, 2),
            seconds_instant(5, 2),
        ],
    ));
    assert_eq!(typed, decoded);

    let unphase = TypedUnphaseRequest {
        version: "0.4".to_owned(),
        changes: Vec::new(),
        tempo,
        meter,
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        cycle_length: TypedCycleLength {
            amount: TypedFraction {
                numerator: 1,
                denominator: 1,
            },
            unit: DurationUnit::Bars,
        },
        anchor: TypedInstant::Frame {
            frame: 0,
            remainder: None,
        },
        items: vec![
            TypedUnphaseItem {
                cycle: 3,
                phase: TypedFraction {
                    numerator: 1,
                    denominator: 4,
                },
            },
            TypedUnphaseItem {
                cycle: 0,
                phase: TypedFraction {
                    numerator: 0,
                    denominator: 1,
                },
            },
        ],
        divisions: vec![5],
        frame_rounding: FrameRounding::Nearest,
    };
    let typed = answer_unphase_typed(&unphase).expect("a valid request");
    let decoded = unphase_of(&unphase_request(
        &TA,
        &cycle_length(1, 1, "bars"),
        Some(&frame_instant("0")),
        &[unphase_item(3, 1, 4), unphase_item(0, 0, 1)],
        &[5],
        true,
    ));
    assert_eq!(typed, decoded);
    // The same refusals from the same code, and the same version gate.
    let mut bad = unphase;
    bad.items[1].cycle = -1;
    let error = answer_unphase_typed(&bad).expect_err("before the origin");
    assert_eq!(brief(&error), "invalid-field items[1].cycle before-origin");
    bad.version = "0.3".to_owned();
    let error = answer_unphase_typed(&bad).expect_err("not in 0.3");
    assert_eq!(
        (error.code, error.version.as_str()),
        (ErrorCode::InvalidField, "0.3")
    );
    bad.version = "0.9".to_owned();
    assert_eq!(
        answer_unphase_typed(&bad).expect_err("unsupported").code,
        ErrorCode::UnsupportedVersion
    );
}
