//! Tests of the `coincidence` operation (contract 0.4, section 2.7 and 6.3).
//!
//! Written before the behaviour. The expected numbers are the contract's own,
//! a brute-force search for the period over exact rationals written here, the
//! `phase` operation (every cycle must be at phase 0 at every point) and the
//! shipped `offset`. The fixture files are run in `fixtures.rs`.

#[path = "support_0_4.rs"]
mod support;

use timetravel_contract::{CoincidenceResult, DurationUnit, ErrorCode, Fraction};
use timetravel_engine::api::{
    TypedCoincidenceRequest, TypedCoordinate, TypedCycleLength, TypedFraction, TypedInstant,
    TypedMeter, TypedTempo, answer_coincidence_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

use support::{
    Lcg, TA, TB, TC, TG, Tl, brief, coincidence_of, coincidence_request, coordinate_instant,
    cycle_length, denom_text, frame_instant, int, numer_text, offset_of, offset_request, phase_of,
    phase_request, rat, refused, time_of,
};

fn fraction_of(value: &Option<Fraction>) -> Option<(String, String)> {
    value
        .as_ref()
        .map(|f| (f.numerator.clone(), f.denominator.clone()))
}

fn pair(numerator: &str, denominator: &str) -> Option<(String, String)> {
    Some((numerator.to_owned(), denominator.to_owned()))
}

fn frames(result: &CoincidenceResult) -> Vec<String> {
    result.points.iter().map(|p| p.time.frame.clone()).collect()
}

fn coordinates(result: &CoincidenceResult) -> Vec<(i64, u64)> {
    result
        .points
        .iter()
        .map(|p| (p.coordinate.bar, p.coordinate.span))
        .collect()
}

// ---------------------------------------------------------------------------
// CO1 to CO6 and the cases around them
// ---------------------------------------------------------------------------

#[test]
fn coincidence_co1_three_against_four_meets_every_bar() {
    let result = coincidence_of(&coincidence_request(
        &TA,
        &[cycle_length(1, 3, "bars"), cycle_length(1, 4, "bars")],
        None,
        Some(3),
        &[],
    ));
    assert_eq!(fraction_of(&result.period_frames), pair("96000", "1"));
    assert_eq!(fraction_of(&result.period_seconds), pair("2", "1"));
    assert_eq!(result.period_spans, None, "the cycles are not in spans");
    assert_eq!(frames(&result), ["0", "96000", "192000"]);
    assert_eq!(coordinates(&result), [(1, 1), (2, 1), (3, 1)]);
    assert!(result.unavailable_spans.is_empty());
}

#[test]
fn coincidence_co2_two_thirds_and_three_quarters_of_a_bar_meet_every_six_bars() {
    let result = coincidence_of(&coincidence_request(
        &TA,
        &[cycle_length(2, 3, "bars"), cycle_length(3, 4, "bars")],
        None,
        None,
        &[],
    ));
    assert_eq!(fraction_of(&result.period_frames), pair("576000", "1"));
    assert_eq!(fraction_of(&result.period_seconds), pair("12", "1"));
    assert_eq!(
        frames(&result),
        ["0", "576000", "1152000"],
        "the default count is 3"
    );
    assert_eq!(coordinates(&result), [(1, 1), (7, 1), (13, 1)]);
}

#[test]
fn coincidence_co3_a_half_second_and_a_beat_at_128_bpm_meet_every_four_bars() {
    let result = coincidence_of(&coincidence_request(
        &TB,
        &[cycle_length(1, 2, "seconds"), cycle_length(1, 1, "spans")],
        None,
        None,
        &[],
    ));
    assert_eq!(fraction_of(&result.period_frames), pair("330750", "1"));
    assert_eq!(fraction_of(&result.period_seconds), pair("15", "2"));
    assert_eq!(coordinates(&result), [(1, 1), (5, 1), (9, 1)]);
    assert_eq!(frames(&result), ["0", "330750", "661500"]);
}

#[test]
fn coincidence_co4_a_period_between_frames_is_exact() {
    let result = coincidence_of(&support::coincidence_request(
        &TB,
        &[cycle_length(3, 1, "spans"), cycle_length(1, 1, "bars")],
        None,
        None,
        &[],
    ));
    assert_eq!(fraction_of(&result.period_frames), pair("496125", "2"));
    assert_eq!(fraction_of(&result.period_seconds), pair("45", "8"));
    assert_eq!(coordinates(&result), [(1, 1), (4, 1), (7, 1)]);
    let middle = &result.points[1];
    assert_eq!(middle.time.frame, "248062");
    assert_eq!(middle.frames, ["248062", "248063"]);
    assert_eq!(time_of(middle), rat(496_125, 2));
}

#[test]
fn coincidence_co5_spans_in_7_8_that_make_whole_bars_report_the_frames_too() {
    let result = coincidence_of(&coincidence_request(
        &TC,
        &[cycle_length(2, 1, "spans"), cycle_length(3, 1, "spans")],
        None,
        None,
        &[],
    ));
    assert_eq!(fraction_of(&result.period_spans), pair("6", "1"));
    assert_eq!(fraction_of(&result.period_frames), pair("168000", "1"));
    assert_eq!(fraction_of(&result.period_seconds), pair("7", "2"));
    assert_eq!(coordinates(&result), [(1, 1), (3, 1), (5, 1)]);
    assert_eq!(frames(&result), ["0", "168000", "336000"]);
}

#[test]
fn coincidence_co6_spans_in_7_8_that_are_not_whole_bars_report_no_frames() {
    let result = coincidence_of(&coincidence_request(
        &TC,
        &[cycle_length(2, 1, "spans"), cycle_length(4, 1, "spans")],
        None,
        Some(3),
        &[],
    ));
    assert_eq!(fraction_of(&result.period_spans), pair("4", "1"));
    assert_eq!(result.period_frames, None);
    assert_eq!(result.period_seconds, None);
    assert_eq!(coordinates(&result), [(1, 1), (2, 2), (3, 3)]);
    assert_eq!(frames(&result), ["0", "108000", "216000"]);
}

#[test]
fn coincidence_a_count_of_zero_returns_the_period_alone() {
    let result = coincidence_of(&coincidence_request(
        &TA,
        &[cycle_length(1, 3, "bars"), cycle_length(1, 4, "bars")],
        None,
        Some(0),
        &[],
    ));
    assert_eq!(fraction_of(&result.period_frames), pair("96000", "1"));
    assert!(result.points.is_empty());
}

#[test]
fn coincidence_all_cycles_start_at_the_anchor_which_is_the_first_occurrence() {
    let result = coincidence_of(&coincidence_request(
        &TA,
        &[
            cycle_length(8_000, 1, "frames"),
            cycle_length(12_000, 1, "frames"),
        ],
        Some(&coordinate_instant(1, 2, 0, 1)),
        None,
        &[],
    ));
    assert_eq!(fraction_of(&result.period_frames), pair("24000", "1"));
    assert_eq!(frames(&result), ["24000", "48000", "72000"]);
    assert_eq!(coordinates(&result), [(1, 2), (1, 3), (1, 4)]);
}

#[test]
fn coincidence_a_period_longer_than_the_timeline_is_still_reported_with_count_0_and_1() {
    // A cycle of 2,000,000 bars of TA: 192,000,000,000 frames, past the 1,010,000-bar timeline.
    let cycle = [cycle_length(2_000_000, 1, "bars")];
    let none = coincidence_of(&coincidence_request(&TA, &cycle, None, Some(0), &[]));
    assert_eq!(fraction_of(&none.period_frames), pair("192000000000", "1"));
    assert_eq!(fraction_of(&none.period_seconds), pair("4000000", "1"));
    assert!(
        none.points.is_empty(),
        "the period alone, though the next occurrence is outside"
    );
    let one = coincidence_of(&coincidence_request(&TA, &cycle, None, Some(1), &[]));
    assert_eq!(one.period_frames, none.period_frames);
    assert_eq!(frames(&one), ["0"], "the anchor is the first occurrence");
    let error = refused(&coincidence_request(&TA, &cycle, None, Some(2), &[]));
    assert_eq!(brief(&error), "limit-exceeded count bar-number");
    assert_eq!(
        error.message,
        "Count reaches a point in a bar above 1010000."
    );
}

#[test]
fn coincidence_co_e6_the_last_point_inside_the_timeline_is_valid() {
    // 2,000-bar cycles of TA: point 505 is in bar 1,010,001, so count 505 is the largest.
    let cycle = [cycle_length(2_000, 1, "bars")];
    let valid = coincidence_of(&coincidence_request(&TA, &cycle, None, Some(505), &[]));
    assert_eq!(valid.points.len(), 505);
    assert_eq!(valid.points[504].coordinate.bar, 1_008_001);
    let error = refused(&coincidence_request(&TA, &cycle, None, Some(506), &[]));
    assert_eq!(brief(&error), "limit-exceeded count bar-number");
}

#[test]
fn coincidence_spans_and_time_may_mix_when_the_spans_are_all_equal() {
    let result = coincidence_of(&coincidence_request(
        &TA,
        &[cycle_length(1, 1, "spans"), cycle_length(1, 2, "seconds")],
        None,
        None,
        &[],
    ));
    assert_eq!(fraction_of(&result.period_frames), pair("24000", "1"));
    assert_eq!(fraction_of(&result.period_seconds), pair("1", "2"));
    assert_eq!(result.period_spans, None, "not every cycle is in spans");
    assert_eq!(coordinates(&result), [(1, 1), (1, 2), (1, 3)]);
}

#[test]
fn coincidence_all_spans_in_an_even_grouping_report_the_period_in_spans_and_frames() {
    let result = coincidence_of(&coincidence_request(
        &TA,
        &[cycle_length(2, 1, "spans"), cycle_length(3, 1, "spans")],
        None,
        Some(2),
        &[],
    ));
    assert_eq!(fraction_of(&result.period_spans), pair("6", "1"));
    assert_eq!(fraction_of(&result.period_frames), pair("144000", "1"));
    assert_eq!(coordinates(&result), [(1, 1), (2, 3)]);
}

#[test]
fn coincidence_divisions_decide_each_points_divisions_and_the_full_unavailable_list() {
    let result = coincidence_of(&coincidence_request(
        &TA,
        &[cycle_length(1, 1, "bars")],
        None,
        Some(2),
        &[5, 24_001],
    ));
    assert!(result.points.iter().all(|p| p.divisions == [5]));
    let listed: Vec<(u64, u64)> = result
        .unavailable_spans
        .iter()
        .map(|e| (e.division, e.span))
        .collect();
    assert_eq!(listed, [(24_001, 1), (24_001, 2), (24_001, 3), (24_001, 4)]);
}

// ---------------------------------------------------------------------------
// unit-mix: a 0.4 scope choice, raised at the first entry whose kind differs
// ---------------------------------------------------------------------------

#[test]
fn coincidence_unit_mix_is_refused_at_the_first_entry_whose_kind_differs_from_the_first() {
    let spans = |n| cycle_length(n, 1, "spans");
    let seconds = || cycle_length(1, 2, "seconds");
    let bars = || cycle_length(1, 1, "bars");
    let cases: [(Vec<String>, &str); 5] = [
        (vec![spans(1), seconds()], "cycleLengths[1].unit"),
        (vec![seconds(), seconds(), spans(2)], "cycleLengths[2].unit"),
        (vec![spans(1), spans(2), bars()], "cycleLengths[2].unit"),
        (vec![spans(1), seconds(), spans(3)], "cycleLengths[1].unit"),
        (vec![bars(), spans(3), seconds()], "cycleLengths[1].unit"),
    ];
    for (cycles, field) in cases {
        let error = refused(&coincidence_request(&TC, &cycles, None, None, &[]));
        assert_eq!(brief(&error), format!("invalid-field {field} unit-mix"));
    }
    let error = refused(&coincidence_request(
        &TC,
        &[spans(1), seconds()],
        None,
        None,
        &[],
    ));
    assert_eq!(
        error.message,
        "Cycle lengths[1] unit cannot mix spans with another unit when the beat spans are not all equal."
    );
    // The unequal grouping 2+3+2+3 mixes no better.
    let error = refused(&coincidence_request(
        &TG,
        &[spans(1), bars()],
        None,
        None,
        &[],
    ));
    assert_eq!(brief(&error), "invalid-field cycleLengths[1].unit unit-mix");
    // All spans, or no span at all, never mix.
    assert!(
        coincidence_of(&coincidence_request(
            &TC,
            &[spans(2), spans(3)],
            None,
            None,
            &[]
        ))
        .points
        .len()
            == 3
    );
    assert!(
        coincidence_of(&coincidence_request(
            &TC,
            &[seconds(), bars()],
            None,
            None,
            &[]
        ))
        .points
        .len()
            == 3
    );
    // Equal spans never mix either way (the grouping 1+1+1+1).
    assert!(
        coincidence_of(&coincidence_request(
            &TA,
            &[spans(1), seconds()],
            None,
            None,
            &[]
        ))
        .points
        .len()
            == 3
    );
}

#[test]
fn coincidence_unit_mix_is_judged_after_each_entrys_own_value_checks_and_before_the_anchor() {
    let spans = cycle_length(1, 1, "spans");
    // An entry that fails its own checks is reported first, wherever it is.
    let error = refused(&coincidence_request(
        &TC,
        &[spans.clone(), cycle_length(0, 1, "seconds")],
        None,
        None,
        &[],
    ));
    assert_eq!(
        brief(&error),
        "invalid-field cycleLengths[1].amount greater-than-zero"
    );
    let error = refused(&coincidence_request(
        &TC,
        &[spans.clone(), cycle_length(1, 1, "beats")],
        None,
        None,
        &[],
    ));
    assert_eq!(
        brief(&error),
        "invalid-field cycleLengths[1].unit allowed-value"
    );
    // unit-mix comes before the anchor's own checks...
    let error = refused(&coincidence_request(
        &TC,
        &[spans.clone(), cycle_length(1, 2, "seconds")],
        Some(&coordinate_instant(1_010_001, 1, 0, 1)),
        None,
        &[],
    ));
    assert_eq!(brief(&error), "invalid-field cycleLengths[1].unit unit-mix");
    // ...and the counts (cycles-per-request, the empty list, `count`) come before the entries.
    let error = refused(&coincidence_request(
        &TC,
        &[spans.clone(), cycle_length(1, 2, "seconds")],
        None,
        Some(1_001),
        &[],
    ));
    assert_eq!(brief(&error), "limit-exceeded count coincidence-count");
    let many: Vec<String> = (0..17).map(|_| cycle_length(0, 1, "frames")).collect();
    let error = refused(&coincidence_request(&TA, &many, None, None, &[]));
    assert_eq!(
        brief(&error),
        "limit-exceeded cycleLengths cycles-per-request"
    );
}

// ---------------------------------------------------------------------------
// Counts, limits and bounds
// ---------------------------------------------------------------------------

#[test]
fn coincidence_the_counts_and_the_limits() {
    let one = [cycle_length(1, 1, "bars")];
    let error = refused(&coincidence_request(&TA, &[], None, None, &[]));
    assert_eq!(brief(&error), "invalid-field cycleLengths allowed-range");
    let sixteen: Vec<String> = (1..=16).map(|n| cycle_length(n, 1, "frames")).collect();
    assert!(
        coincidence_of(&coincidence_request(&TA, &sixteen, None, Some(1), &[]))
            .period_frames
            .is_some()
    );
    let seventeen: Vec<String> = (1..=17).map(|n| cycle_length(n, 1, "frames")).collect();
    let error = refused(&coincidence_request(&TA, &seventeen, None, None, &[]));
    assert_eq!(
        brief(&error),
        "limit-exceeded cycleLengths cycles-per-request"
    );
    assert_eq!(error.limit.as_ref().map(|l| l.value.as_str()), Some("16"));
    let error = refused(&coincidence_request(&TA, &one, None, Some(1_001), &[]));
    assert_eq!(brief(&error), "limit-exceeded count coincidence-count");
    assert_eq!(error.limit.as_ref().map(|l| l.value.as_str()), Some("1000"));
    let error = refused(&coincidence_request(&TA, &one, None, Some(-1), &[]));
    assert_eq!(brief(&error), "invalid-field count allowed-range");
    assert_eq!(error.message, "Count must be from 0 to 1000.");
    // 1,000 points: the largest count.
    let thousand = coincidence_of(&coincidence_request(&TA, &one, None, Some(1_000), &[]));
    assert_eq!(thousand.points.len(), 1_000);
    assert_eq!(thousand.points[999].coordinate.bar, 1_000);
}

#[test]
fn coincidence_a_period_beyond_the_bound_is_unrepresentable_at_the_cycle_lengths() {
    // Two primes of about 10^20: the period is about 10^40, above 2^127 - 1.
    let big = |n: &str| {
        format!(r#"{{"amount":{{"numerator":"{n}","denominator":"1"}},"unit":"frames"}}"#)
    };
    let cycles = [big("100000000000000000039"), big("100000000000000000129")];
    let error = refused(&coincidence_request(&TA, &cycles, None, Some(0), &[]));
    assert_eq!(
        brief(&error),
        "unrepresentable-value cycleLengths exact-value-bound"
    );
    // Every cycle alone is a valid period.
    let alone = coincidence_of(&coincidence_request(&TA, &cycles[..1], None, Some(1), &[]));
    assert_eq!(
        fraction_of(&alone.period_frames),
        pair("100000000000000000039", "1")
    );
}

#[test]
fn coincidence_the_period_is_a_required_output_even_when_a_point_would_be_refused() {
    // The period is judged before the points: here it is the period that is too large.
    let big =
        r#"{"amount":{"numerator":"100000000000000000039","denominator":"1"},"unit":"frames"}"#;
    let big2 =
        r#"{"amount":{"numerator":"100000000000000000129","denominator":"1"},"unit":"frames"}"#;
    let error = refused(&coincidence_request(
        &TA,
        &[big.to_owned(), big2.to_owned()],
        None,
        Some(5),
        &[],
    ));
    assert_eq!(
        brief(&error),
        "unrepresentable-value cycleLengths exact-value-bound"
    );
}

#[test]
fn coincidence_an_anchor_in_a_bar_above_the_last_is_refused_at_the_anchor() {
    let one = [cycle_length(1, 1, "bars")];
    let error = refused(&coincidence_request(
        &TA,
        &one,
        Some(&coordinate_instant(1_010_001, 1, 0, 1)),
        None,
        &[],
    ));
    assert_eq!(
        brief(&error),
        "limit-exceeded anchor.coordinate.bar bar-number"
    );
    let error = refused(&coincidence_request(
        &TA,
        &one,
        Some(&frame_instant("96960000000")),
        Some(0),
        &[],
    ));
    assert_eq!(brief(&error), "limit-exceeded anchor bar-number");
}

#[test]
fn coincidence_judges_an_invalid_anchor_before_an_invalid_period() {
    // Contract 2.8, step 7: the anchor first, then the period, then the points. Both
    // are invalid here: two cycles whose period is about 10^40 frames.
    let big = |n: &str| {
        format!(r#"{{"amount":{{"numerator":"{n}","denominator":"1"}},"unit":"frames"}}"#)
    };
    let cycles = [big("100000000000000000039"), big("100000000000000000129")];
    let error = refused(&coincidence_request(
        &TA,
        &cycles,
        Some(&frame_instant("96960000000")),
        Some(0),
        &[],
    ));
    assert_eq!(brief(&error), "limit-exceeded anchor bar-number");
    let error = refused(&coincidence_request(
        &TA,
        &cycles,
        Some(&coordinate_instant(1_010_001, 1, 0, 1)),
        Some(0),
        &[],
    ));
    assert_eq!(
        brief(&error),
        "limit-exceeded anchor.coordinate.bar bar-number"
    );
    // With a valid anchor the same cycles are refused at the cycle lengths.
    let error = refused(&coincidence_request(&TA, &cycles, None, Some(0), &[]));
    assert_eq!(
        brief(&error),
        "unrepresentable-value cycleLengths exact-value-bound"
    );
}

#[test]
fn coincidence_exists_from_0_4_only() {
    let text = coincidence_request(&TA, &[cycle_length(1, 1, "bars")], None, None, &[]);
    for (version, message) in [
        (
            "0.3",
            "Operation must be one of grid, resolve, reexpress, locate or offset.",
        ),
        (
            "0.2",
            "Operation must be one of grid, resolve or reexpress.",
        ),
    ] {
        let error = refused(&text.replacen("\"0.4\"", &format!("\"{version}\""), 1));
        assert_eq!(brief(&error), "invalid-field operation allowed-value");
        assert_eq!(error.version, version);
        assert_eq!(error.message, message);
    }
    let error = refused(&text.replacen("\"0.4\"", "\"0.1\"", 1));
    assert_eq!(brief(&error), "invalid-field operation unknown-field");
    let error = refused(&text.replace("coincidence", "ramp"));
    assert_eq!(
        error.message,
        "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count."
    );
}

// ---------------------------------------------------------------------------
// The properties: the period is the least one, every cycle is at phase 0 at every
// point, and every point is `offset` of the anchor by k x period
// ---------------------------------------------------------------------------

/// A cycle length in frames: an amount of a time unit (or of `spans` on a
/// timeline whose spans are equal), as an exact fraction.
fn frames_of(tl: &Tl, amount: (i128, i128), unit: &str) -> num_rational::BigRational {
    let unit_frames = if unit == "spans" {
        tl.span_len(0)
    } else {
        tl.unit_frames(unit).expect("a time unit")
    };
    rat(amount.0, amount.1) * unit_frames
}

/// The least positive multiple of `values[0]` that is a whole multiple of every
/// value, found by trying 1, 2, 3, ... times the first.
fn brute_period(values: &[num_rational::BigRational]) -> num_rational::BigRational {
    for k in 1..300_000_i128 {
        let candidate = values[0].clone() * int(k);
        if values
            .iter()
            .all(|v| (candidate.clone() / v.clone()).is_integer())
        {
            return candidate;
        }
    }
    panic!("no period found");
}

#[test]
fn coincidence_property_the_period_is_the_least_and_every_cycle_is_at_phase_zero_at_every_point() {
    let mut random = Lcg(0xC0_1C_1D);
    let units = ["frames", "seconds", "whole-notes", "bars", "spans"];
    for tl in [&TA, &TB] {
        for case in 0..10 {
            let how_many = 2 + random.below(3) as usize;
            let mut cycles = Vec::new();
            let mut values = Vec::new();
            for _ in 0..how_many {
                let unit = *random.pick(&units);
                if unit == "spans" && !tl.equal_spans() {
                    continue;
                }
                let amount = (
                    i128::from(random.below(6)) + 1,
                    i128::from(random.below(5)) + 1,
                );
                // Keep the frames of `seconds` and `frames` cycles small enough to search.
                let amount = if unit == "frames" {
                    (amount.0 * 500, amount.1)
                } else {
                    amount
                };
                cycles.push((amount, unit));
                values.push(frames_of(tl, amount, unit));
            }
            if cycles.is_empty() {
                continue;
            }
            let wire: Vec<String> = cycles
                .iter()
                .map(|(amount, unit)| cycle_length(amount.0, amount.1, unit))
                .collect();
            let anchor_bar = i64::try_from(random.below(4) + 1).expect("a bar");
            let anchor = coordinate_instant(anchor_bar, 1, 0, 1);
            let result =
                coincidence_of(&coincidence_request(tl, &wire, Some(&anchor), Some(4), &[]));
            let expected = brute_period(&values);
            assert_eq!(
                fraction_of(&result.period_frames),
                Some((numer_text(&expected), denom_text(&expected))),
                "{} case {case} {cycles:?}",
                tl.name
            );
            // Every cycle is at phase 0 at every point (checked with `phase`).
            for ((amount, unit), _) in cycles.iter().zip(&values) {
                let instants: Vec<String> = result
                    .points
                    .iter()
                    .map(|p| {
                        support::frame_remainder_instant(
                            &p.time.frame,
                            p.time.remainder.numerator.parse().expect("small"),
                            p.time.remainder.denominator.parse().expect("small"),
                        )
                    })
                    .collect();
                let phased = phase_of(&phase_request(
                    tl,
                    &cycle_length(amount.0, amount.1, unit),
                    Some(&anchor),
                    &instants,
                ));
                for (k, point) in phased.points.iter().enumerate() {
                    assert_eq!(
                        (
                            point.phase.numerator.as_str(),
                            point.phase.denominator.as_str()
                        ),
                        ("0", "1"),
                        "{} case {case} cycle {amount:?} {unit} point {k}",
                        tl.name
                    );
                }
            }
            // Every point is `offset` of the anchor by k x period frames.
            for (k, point) in result.points.iter().enumerate() {
                let moved = &expected * int(k as i128);
                let offset = offset_of(&offset_request(
                    tl,
                    (anchor_bar, 1, 0, 1),
                    (
                        numer_text(&moved).parse().expect("small"),
                        denom_text(&moved).parse().expect("small"),
                    ),
                    "frames",
                ));
                assert_eq!(
                    point, &offset.points[0],
                    "{} case {case} point {k}",
                    tl.name
                );
            }
        }
    }
}

#[test]
fn coincidence_property_all_spans_in_an_uneven_meter_work_in_span_counts() {
    let mut random = Lcg(0x5A_55);
    for tl in [&TC, &TG] {
        for case in 0..8 {
            let how_many = 2 + random.below(2) as usize;
            let amounts: Vec<(i128, i128)> = (0..how_many)
                .map(|_| {
                    (
                        i128::from(random.below(7)) + 1,
                        i128::from(random.below(3)) + 1,
                    )
                })
                .collect();
            let wire: Vec<String> = amounts
                .iter()
                .map(|(n, d)| cycle_length(*n, *d, "spans"))
                .collect();
            let values: Vec<num_rational::BigRational> =
                amounts.iter().map(|(n, d)| rat(*n, *d)).collect();
            let expected = brute_period(&values);
            let result = coincidence_of(&coincidence_request(tl, &wire, None, Some(4), &[]));
            assert_eq!(
                fraction_of(&result.period_spans),
                Some((numer_text(&expected), denom_text(&expected))),
                "{} case {case} {amounts:?}",
                tl.name
            );
            // The frames are reported exactly when the period is a whole number of bars.
            let per_bar = int(tl.spans() as i128);
            let whole_bars = (expected.clone() / per_bar).is_integer();
            assert_eq!(
                result.period_frames.is_some(),
                whole_bars,
                "{} case {case}",
                tl.name
            );
            // The points are the anchor's span count plus k periods.
            for (k, point) in result.points.iter().enumerate() {
                let count = expected.clone() * int(k as i128);
                let (bar, span, fraction) = tl.coordinate_of_count(&count);
                assert_eq!(
                    (point.coordinate.bar, point.coordinate.span),
                    (
                        i64::try_from(bar).expect("a bar"),
                        u64::try_from(span).expect("a span")
                    ),
                    "{} case {case} point {k}",
                    tl.name
                );
                assert_eq!(point.coordinate.fraction.numerator, numer_text(&fraction));
                assert_eq!(time_of(point), tl.time(bar, span, &fraction));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The typed entry
// ---------------------------------------------------------------------------

#[test]
fn coincidence_the_typed_entry_answers_what_the_decoded_one_answers() {
    let request = TypedCoincidenceRequest {
        version: "0.4".to_owned(),
        changes: Vec::new(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        cycle_lengths: vec![
            TypedCycleLength {
                amount: TypedFraction {
                    numerator: 1,
                    denominator: 3,
                },
                unit: DurationUnit::Bars,
            },
            TypedCycleLength {
                amount: TypedFraction {
                    numerator: 1,
                    denominator: 4,
                },
                unit: DurationUnit::Bars,
            },
        ],
        anchor: TypedInstant::Coordinate(TypedCoordinate {
            bar: 1,
            span: 1,
            fraction: TypedFraction {
                numerator: 0,
                denominator: 1,
            },
        }),
        count: 3,
        divisions: vec![],
        frame_rounding: FrameRounding::Off,
    };
    let typed = answer_coincidence_typed(&request).expect("a valid request");
    let decoded = coincidence_of(&coincidence_request(
        &TA,
        &[cycle_length(1, 3, "bars"), cycle_length(1, 4, "bars")],
        Some(&coordinate_instant(1, 1, 0, 1)),
        Some(3),
        &[],
    ));
    assert_eq!(typed, decoded);
    let mut mixed = request;
    mixed.beat_grouping = vec![2, 2, 3];
    mixed.meter = TypedMeter {
        numerator: 7,
        denominator: 8,
    };
    mixed.cycle_lengths[1].unit = DurationUnit::Spans;
    let error = answer_coincidence_typed(&mixed).expect_err("a mix of spans and bars");
    assert_eq!(brief(&error), "invalid-field cycleLengths[1].unit unit-mix");
    mixed.version = "0.3".to_owned();
    assert_eq!(
        answer_coincidence_typed(&mixed)
            .expect_err("not in 0.3")
            .code,
        ErrorCode::InvalidField
    );
}
