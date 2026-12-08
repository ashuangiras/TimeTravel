//! Tests for the timeline component (BR2.2, BR2.4). Written before the behaviour.
//!
//! The timeline is built from values it is given; no test relies on a stored
//! constant such as 24,000 frames per beat.

use timetravel_contract::limits;
use timetravel_engine::exact::ExactFraction;
use timetravel_engine::input::{Field, LimitName, Limits, Rejection, Rule, WholeInput};
use timetravel_engine::timeline::{
    CountedNote, Timeline, TimelineError, check_beat_grouping, check_meter_denominator,
    check_meter_numerator, check_sample_rate, parse_tempo,
};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
}

/// The documented limits, as `EngineApi` supplies them to the engine's blocks.
fn documented() -> Limits {
    Limits {
        tempo_whole_digits: limits::TEMPO_WHOLE_DIGITS,
        tempo_decimal_digits: limits::TEMPO_DECIMAL_DIGITS,
        tempo_numerator_digits: limits::TEMPO_NUMERATOR_DIGITS,
        tempo_denominator_digits: limits::TEMPO_DENOMINATOR_DIGITS,
        sample_rate: limits::SAMPLE_RATE,
        start_bar: limits::START_BAR,
        bar_count: limits::BAR_COUNT,
        division: limits::DIVISION,
        divisions_per_request: limits::DIVISIONS_PER_REQUEST,
    }
}

fn lengths(timeline: &Timeline) -> Vec<(u32, ExactFraction)> {
    timeline
        .beat_groups()
        .iter()
        .map(|group| (group.span(), group.length_frames()))
        .collect()
}

#[test]
fn timeline_120_quarter_note_bpm_at_48_khz_gives_24000_per_beat_and_96000_per_bar() {
    let timeline = Timeline::new(
        frac(120, 1),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        48_000,
    )
    .unwrap();
    assert_eq!(
        lengths(&timeline),
        vec![
            (1, frac(24_000, 1)),
            (2, frac(24_000, 1)),
            (3, frac(24_000, 1)),
            (4, frac(24_000, 1)),
        ]
    );
    assert_eq!(timeline.bar_length_frames(), frac(96_000, 1));
    assert_eq!(timeline.sample_rate(), 48_000);
}

#[test]
fn timeline_beat_length_follows_the_tempo_and_the_sample_rate() {
    // 60 x sampleRate / tempo: a faster tempo shortens the beat, a higher
    // sample rate lengthens it, and nothing is a stored constant.
    let at = |tempo: i128, rate: u64| {
        Timeline::new(
            frac(tempo, 1),
            CountedNote::Quarter,
            false,
            4,
            4,
            &[1, 1, 1, 1],
            rate,
        )
        .unwrap()
        .bar_length_frames()
    };
    assert_eq!(at(60, 48_000), frac(192_000, 1));
    assert_eq!(at(240, 48_000), frac(48_000, 1));
    assert_eq!(at(120, 96_000), frac(192_000, 1));
}

#[test]
fn timeline_fractional_beat_lengths_stay_exact() {
    // 128 quarter-note BPM at 44.1 kHz: a beat is 20,671.875 frames and a bar
    // 82,687.5 frames (the contract's adjacent-range example).
    let timeline = Timeline::new(
        frac(128, 1),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        44_100,
    )
    .unwrap();
    assert_eq!(lengths(&timeline).first(), Some(&(1, frac(165_375, 8))));
    assert_eq!(timeline.bar_length_frames(), frac(165_375, 2));

    // A decimal tempo is an exact fraction too: 133.3 BPM is 1333/10.
    let decimal = Timeline::new(
        frac(1_333, 10),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        48_000,
    )
    .unwrap();
    assert_eq!(
        decimal.bar_length_frames(),
        frac(4 * 60 * 48_000 * 10, 1_333)
    );
}

#[test]
fn timeline_the_counted_note_and_the_dot_change_the_beat() {
    let bar = |note: CountedNote, dotted: bool| {
        Timeline::new(frac(120, 1), note, dotted, 4, 4, &[1, 1, 1, 1], 48_000)
            .unwrap()
            .bar_length_frames()
    };
    // At 120 counted notes a minute and 48 kHz, one counted note lasts 24,000
    // frames, so a whole note is 24,000 divided by the counted note's value.
    assert_eq!(bar(CountedNote::Quarter, false), frac(96_000, 1));
    assert_eq!(bar(CountedNote::Eighth, false), frac(192_000, 1));
    assert_eq!(bar(CountedNote::Half, false), frac(48_000, 1));
    assert_eq!(bar(CountedNote::Whole, false), frac(24_000, 1));
    assert_eq!(bar(CountedNote::ThirtySecond, false), frac(768_000, 1));
    // A dotted note lasts one and a half times as long, so a bar holds fewer of them.
    assert_eq!(bar(CountedNote::Quarter, true), frac(64_000, 1));
    assert_eq!(bar(CountedNote::Eighth, true), frac(128_000, 1));
}

#[test]
fn timeline_beat_groups_split_the_bar_by_the_grouping() {
    // 6/8 grouped 3+3, counting a dotted quarter at 100 a minute: a dotted
    // quarter is 28,800 frames and each group of three eighths is one of them.
    let six_eight = Timeline::new(
        frac(100, 1),
        CountedNote::Quarter,
        true,
        6,
        8,
        &[3, 3],
        48_000,
    )
    .unwrap();
    assert_eq!(
        lengths(&six_eight),
        vec![(1, frac(28_800, 1)), (2, frac(28_800, 1))]
    );
    assert_eq!(six_eight.bar_length_frames(), frac(57_600, 1));

    // 7/8 grouped 2+2+3 at 120 eighth notes a minute: an eighth is 24,000 frames.
    let seven_eight = Timeline::new(
        frac(120, 1),
        CountedNote::Eighth,
        false,
        7,
        8,
        &[2, 2, 3],
        48_000,
    )
    .unwrap();
    assert_eq!(
        lengths(&seven_eight),
        vec![
            (1, frac(48_000, 1)),
            (2, frac(48_000, 1)),
            (3, frac(72_000, 1))
        ]
    );
    assert_eq!(seven_eight.bar_length_frames(), frac(168_000, 1));
}

#[test]
fn timeline_refuses_inputs_that_cannot_form_a_timeline() {
    let build = |tempo: ExactFraction, rate: u64, numerator: u32, grouping: &[u32]| {
        Timeline::new(
            tempo,
            CountedNote::Quarter,
            false,
            numerator,
            4,
            grouping,
            rate,
        )
        .map(|_| ())
    };
    assert_eq!(
        build(frac(0, 1), 48_000, 4, &[1, 1, 1, 1]),
        Err(TimelineError::NonPositiveTempo)
    );
    assert_eq!(
        build(frac(-120, 1), 48_000, 4, &[1, 1, 1, 1]),
        Err(TimelineError::NonPositiveTempo)
    );
    assert_eq!(
        build(frac(120, 1), 0, 4, &[1, 1, 1, 1]),
        Err(TimelineError::ZeroSampleRate)
    );
    assert_eq!(
        build(frac(120, 1), 48_000, 4, &[1, 1, 1]),
        Err(TimelineError::InvalidGrouping)
    );
    assert_eq!(
        build(frac(120, 1), 48_000, 4, &[]),
        Err(TimelineError::InvalidGrouping)
    );
    assert_eq!(
        build(frac(120, 1), 48_000, 4, &[0, 4]),
        Err(TimelineError::InvalidGrouping)
    );
    assert_eq!(
        build(frac(120, 1), 48_000, 0, &[]),
        Err(TimelineError::InvalidGrouping)
    );
}

// ---------------------------------------------------------------------------
// U2 Step 6 (BR1.2 to BR1.5, BR2.1 to BR2.4): every valid timeline, and the
// typed failure of every field the timeline owns. Written before the checks.
// ---------------------------------------------------------------------------

fn tempo_rule(rule: Rule) -> Result<ExactFraction, TimelineError> {
    Err(TimelineError::Rejected(Rejection::rule(
        Field::TempoValue,
        rule,
    )))
}

fn tempo_limit(limit: LimitName) -> Result<ExactFraction, TimelineError> {
    Err(TimelineError::Rejected(Rejection::limit(
        Field::TempoValue,
        limit,
    )))
}

fn tempo(text: &str) -> Result<ExactFraction, TimelineError> {
    parse_tempo(text, &documented())
}

#[test]
fn timeline_tempo_text_is_read_as_an_exact_fraction() {
    assert_eq!(tempo("120"), Ok(frac(120, 1)));
    assert_eq!(tempo("133.3"), Ok(frac(1_333, 10)), "S4: exactly 1333/10");
    assert_eq!(
        tempo("0120"),
        Ok(frac(120, 1)),
        "leading zeros within 6 digits"
    );
    assert_eq!(tempo("000120"), Ok(frac(120, 1)));
    assert_eq!(tempo("120.000000"), Ok(frac(120, 1)));
    assert_eq!(tempo("0.5"), Ok(frac(1, 2)));
    assert_eq!(
        tempo("0.000001"),
        Ok(frac(1, 1_000_000)),
        "the slowest tempo"
    );
    assert_eq!(
        tempo("999999.999999"),
        Ok(frac(999_999_999_999, 1_000_000)),
        "the largest accepted spelling"
    );
    assert_eq!(tempo("20"), Ok(frac(20, 1)));
    assert_eq!(tempo("400.5"), Ok(frac(801, 2)));
}

#[test]
fn timeline_tempo_text_that_is_not_digits_is_refused_as_tempo_text() {
    for text in [
        "",
        "abc",
        "-120",
        "+120",
        "1e2",
        "1E2",
        " 120",
        "120 ",
        ".5",
        "5.",
        ".",
        "1.2.3",
        "1,5",
        "12 0",
        "0x10",
        "\u{0661}\u{0662}\u{0660}",
        "120\n",
        "NaN",
        "inf",
    ] {
        assert_eq!(tempo(text), tempo_rule(Rule::TempoText), "{text:?}");
    }
}

#[test]
fn timeline_tempo_digits_are_counted_as_supplied() {
    // 6 whole digits accepted, 7 refused, before any normalizing.
    assert_eq!(tempo("999999"), Ok(frac(999_999, 1)));
    assert_eq!(tempo("1000000"), tempo_limit(LimitName::TempoWholeDigits));
    // "0000000120" reads as 120 but has 10 whole digits as supplied.
    assert_eq!(
        tempo("0000000120"),
        tempo_limit(LimitName::TempoWholeDigits)
    );
    assert_eq!(tempo("0000120"), tempo_limit(LimitName::TempoWholeDigits));
    // 6 decimal digits accepted, 7 refused.
    assert_eq!(tempo("1.123456"), Ok(frac(1_123_456, 1_000_000)));
    assert_eq!(
        tempo("1.1234567"),
        tempo_limit(LimitName::TempoDecimalDigits)
    );
    assert_eq!(
        tempo("120.0000000"),
        tempo_limit(LimitName::TempoDecimalDigits),
        "trailing zeros count as supplied"
    );
}

#[test]
fn timeline_a_zero_tempo_is_refused_after_the_digit_limits() {
    assert_eq!(tempo("0"), tempo_rule(Rule::GreaterThanZero));
    assert_eq!(tempo("000"), tempo_rule(Rule::GreaterThanZero));
    assert_eq!(tempo("0.0"), tempo_rule(Rule::GreaterThanZero));
    assert_eq!(tempo("000000.000000"), tempo_rule(Rule::GreaterThanZero));
    // S16: 0.0000000 has 7 decimal digits, so the limit is judged before zero.
    assert_eq!(
        tempo("0.0000000"),
        tempo_limit(LimitName::TempoDecimalDigits)
    );
    assert_eq!(tempo("0000000"), tempo_limit(LimitName::TempoWholeDigits));
}

#[test]
fn timeline_tempo_checks_run_in_the_fixed_order() {
    // Text before limits, whole digits before decimal digits, limits before zero.
    assert_eq!(tempo("1234567x"), tempo_rule(Rule::TempoText));
    assert_eq!(
        tempo("1234567.1234567"),
        tempo_limit(LimitName::TempoWholeDigits)
    );
    assert_eq!(
        tempo("0000000.0000000"),
        tempo_limit(LimitName::TempoWholeDigits)
    );
}

#[test]
fn timeline_tempo_digit_limits_are_the_ones_supplied() {
    let narrow = Limits {
        tempo_whole_digits: 2,
        tempo_decimal_digits: 1,
        ..documented()
    };
    assert_eq!(parse_tempo("12.3", &narrow), Ok(frac(123, 10)));
    assert_eq!(
        parse_tempo("123", &narrow),
        Err(TimelineError::Rejected(Rejection::limit(
            Field::TempoValue,
            LimitName::TempoWholeDigits
        )))
    );
    assert_eq!(
        parse_tempo("1.23", &narrow),
        Err(TimelineError::Rejected(Rejection::limit(
            Field::TempoValue,
            LimitName::TempoDecimalDigits
        )))
    );
}

fn numerator(value: WholeInput) -> Result<u32, Rejection> {
    check_meter_numerator(value)
}

#[test]
fn timeline_meter_numerators_from_1_to_32_are_accepted() {
    for value in 1..=32_u64 {
        assert_eq!(numerator(WholeInput::Value(value)), Ok(value as u32));
    }
    let refused = Err(Rejection::rule(Field::MeterNumerator, Rule::AllowedRange));
    for value in [
        WholeInput::Value(0),
        WholeInput::Value(33),
        WholeInput::Value(64),
        WholeInput::Value(u64::MAX),
        WholeInput::Negative,
        WholeInput::TooLarge,
    ] {
        assert_eq!(numerator(value), refused, "{value:?}");
    }
}

#[test]
fn timeline_meter_denominators_must_be_a_note_value() {
    for value in [1_u64, 2, 4, 8, 16, 32] {
        assert_eq!(
            check_meter_denominator(WholeInput::Value(value)),
            Ok(value as u32)
        );
    }
    let refused = Err(Rejection::rule(Field::MeterDenominator, Rule::AllowedValue));
    for value in [
        WholeInput::Value(0),
        WholeInput::Value(3),
        WholeInput::Value(5),
        WholeInput::Value(6),
        WholeInput::Value(7),
        WholeInput::Value(12),
        WholeInput::Value(31),
        WholeInput::Value(33),
        WholeInput::Value(64),
        WholeInput::Negative,
        WholeInput::TooLarge,
    ] {
        assert_eq!(check_meter_denominator(value), refused, "{value:?}");
    }
}

fn values(list: &[u64]) -> Vec<WholeInput> {
    list.iter().copied().map(WholeInput::Value).collect()
}

fn grouping_rule(field: Field, rule: Rule) -> Result<Vec<u32>, Rejection> {
    Err(Rejection::rule(field, rule))
}

#[test]
fn timeline_valid_beat_groupings_are_returned_in_order() {
    assert_eq!(
        check_beat_grouping(&values(&[1, 1, 1, 1]), 4),
        Ok(vec![1, 1, 1, 1])
    );
    assert_eq!(
        check_beat_grouping(&values(&[2, 2, 3]), 7),
        Ok(vec![2, 2, 3])
    );
    assert_eq!(check_beat_grouping(&values(&[3, 3]), 6), Ok(vec![3, 3]));
    assert_eq!(check_beat_grouping(&values(&[32]), 32), Ok(vec![32]));
    assert_eq!(check_beat_grouping(&values(&[1; 32]), 32), Ok(vec![1; 32]));
    assert_eq!(check_beat_grouping(&values(&[1]), 1), Ok(vec![1]));
}

#[test]
fn timeline_beat_grouping_entries_are_checked_before_the_sum() {
    // S16: [0, 3] in 4/4 fails at beatGrouping[0], not with grouping-sum.
    assert_eq!(
        check_beat_grouping(&values(&[0, 3]), 4),
        grouping_rule(Field::BeatGroupingEntry(0), Rule::PositiveWholeNumber)
    );
    assert_eq!(
        check_beat_grouping(&values(&[1, 0]), 4),
        grouping_rule(Field::BeatGroupingEntry(1), Rule::PositiveWholeNumber)
    );
    assert_eq!(
        check_beat_grouping(&[WholeInput::Value(2), WholeInput::Negative], 4),
        grouping_rule(Field::BeatGroupingEntry(1), Rule::PositiveWholeNumber)
    );
    // 3 is already above the numerator 2, but the zero entry after it is found
    // first because every entry is checked before the sum is compared.
    assert_eq!(
        check_beat_grouping(&values(&[3, 0]), 2),
        grouping_rule(Field::BeatGroupingEntry(1), Rule::PositiveWholeNumber)
    );
}

#[test]
fn timeline_a_beat_grouping_that_does_not_add_up_is_a_grouping_sum_failure() {
    let sum = |entries: &[u64], numerator: u32| check_beat_grouping(&values(entries), numerator);
    let failed = grouping_rule(Field::BeatGrouping, Rule::GroupingSum);
    assert_eq!(sum(&[], 4), failed, "an empty list");
    assert_eq!(sum(&[1, 1, 1], 4), failed, "S16: too short");
    assert_eq!(sum(&[1, 1, 1, 2], 4), failed, "S16: 1+1+1+2 adds up to 5");
    assert_eq!(sum(&[2, 3], 4), failed);
    assert_eq!(sum(&[5], 4), failed, "one entry above the numerator");
    assert_eq!(sum(&[1; 5], 4), failed);
    assert_eq!(
        sum(&[1; 33], 32),
        failed,
        "a list longer than the numerator"
    );
    assert_eq!(sum(&[1; 10_000], 32), failed);
}

#[test]
fn timeline_the_grouping_sum_is_compared_and_never_added_so_it_cannot_overflow() {
    let failed = grouping_rule(Field::BeatGrouping, Rule::GroupingSum);
    // Two typed entries of the largest 64-bit value would overflow a 64-bit sum.
    assert_eq!(
        check_beat_grouping(&values(&[u64::MAX, u64::MAX]), 32),
        failed
    );
    assert_eq!(check_beat_grouping(&values(&[u64::MAX, 1]), 32), failed);
    assert_eq!(check_beat_grouping(&values(&[1, u64::MAX]), 32), failed);
    // A decoded entry beyond any native type is compared too.
    assert_eq!(check_beat_grouping(&[WholeInput::TooLarge], 4), failed);
    assert_eq!(
        check_beat_grouping(&[WholeInput::TooLarge, WholeInput::TooLarge], 4),
        failed
    );
    // The entry rule still wins over an oversized entry earlier in the list.
    assert_eq!(
        check_beat_grouping(&[WholeInput::TooLarge, WholeInput::Value(0)], 4),
        grouping_rule(Field::BeatGroupingEntry(1), Rule::PositiveWholeNumber)
    );
}

#[test]
fn timeline_sample_rates_from_1_to_the_limit_are_accepted() {
    let rate = |value: WholeInput| check_sample_rate(value, &documented());
    for value in [
        1_u64, 22_050, 44_100, 48_000, 88_200, 96_000, 192_000, 1_000_000,
    ] {
        assert_eq!(rate(WholeInput::Value(value)), Ok(value));
    }
    let below = Err(Rejection::rule(
        Field::SampleRate,
        Rule::PositiveWholeNumber,
    ));
    assert_eq!(rate(WholeInput::Value(0)), below);
    assert_eq!(rate(WholeInput::Negative), below);
    let above = Err(Rejection::limit(Field::SampleRate, LimitName::SampleRate));
    assert_eq!(rate(WholeInput::Value(1_000_001)), above);
    assert_eq!(rate(WholeInput::Value(u64::MAX)), above);
    assert_eq!(
        rate(WholeInput::TooLarge),
        above,
        "99999999999999999999999 is limit-exceeded, not an overflow"
    );
}

#[test]
fn timeline_every_counted_note_with_one_dot_changes_the_bar_exactly() {
    // 120 counted notes a minute, 4/4, 48 kHz: a bar lasts 24,000 / value frames,
    // where value is 1/n of a whole note, or 3/(2n) when dotted.
    let bar = |note: CountedNote, dotted: bool| {
        Timeline::new(frac(120, 1), note, dotted, 4, 4, &[1, 1, 1, 1], 48_000)
            .unwrap()
            .bar_length_frames()
    };
    for (note, per_whole) in [
        (CountedNote::Whole, 1),
        (CountedNote::Half, 2),
        (CountedNote::Quarter, 4),
        (CountedNote::Eighth, 8),
        (CountedNote::Sixteenth, 16),
        (CountedNote::ThirtySecond, 32),
    ] {
        assert_eq!(bar(note, false), frac(24_000 * per_whole, 1), "{note:?}");
        assert_eq!(
            bar(note, true),
            frac(16_000 * per_whole, 1),
            "dotted {note:?}"
        );
    }
}

#[test]
fn timeline_every_meter_from_1_over_1_to_32_over_32_builds_exactly() {
    // 120 quarter notes a minute at 48 kHz: one denominator note lasts
    // 96,000 / denominator frames, and a bar is numerator of them.
    for numerator in 1..=32_u32 {
        for denominator in [1_u32, 2, 4, 8, 16, 32] {
            let beats = vec![1_u32; numerator as usize];
            let timeline = Timeline::new(
                frac(120, 1),
                CountedNote::Quarter,
                false,
                numerator,
                denominator,
                &beats,
                48_000,
            )
            .unwrap();
            let note = frac(96_000, i128::from(denominator));
            assert_eq!(
                timeline.bar_length_frames(),
                frac(96_000 * i128::from(numerator), i128::from(denominator)),
                "{numerator}/{denominator}"
            );
            assert_eq!(timeline.beat_groups().len(), numerator as usize);
            for group in timeline.beat_groups() {
                assert_eq!(group.length_frames(), note);
            }
        }
    }
}

#[test]
fn timeline_groupings_give_spans_in_order_whose_lengths_add_up_to_the_bar() {
    let spans =
        |tempo: ExactFraction, note: CountedNote, dotted: bool, n: u32, d: u32, g: &[u32]| {
            let timeline = Timeline::new(tempo, note, dotted, n, d, g, 48_000).unwrap();
            let lengths: Vec<ExactFraction> = timeline
                .beat_groups()
                .iter()
                .map(|group| group.length_frames())
                .collect();
            let numbers: Vec<u32> = timeline.beat_groups().iter().map(|g| g.span()).collect();
            let mut total = frac(0, 1);
            for length in &lengths {
                total = total.checked_add(*length).unwrap();
            }
            assert_eq!(total, timeline.bar_length_frames(), "spans tile the bar");
            (numbers, lengths)
        };
    // S6: 6/8 grouped 3+3 at 40 dotted-quarter BPM: u = 24,000 frames per eighth.
    let (numbers, lengths) = spans(frac(40, 1), CountedNote::Quarter, true, 6, 8, &[3, 3]);
    assert_eq!(numbers, vec![1, 2]);
    assert_eq!(lengths, vec![frac(72_000, 1), frac(72_000, 1)]);
    // S7: 7/8 grouped 2+2+3 at 120 quarter-note BPM: spans of 24,000, 24,000, 36,000.
    let (_, lengths) = spans(frac(120, 1), CountedNote::Quarter, false, 7, 8, &[2, 2, 3]);
    assert_eq!(
        lengths,
        vec![frac(24_000, 1), frac(24_000, 1), frac(36_000, 1)]
    );
    // 5/4 as 3+2 and as 2+3 differ in the order of the spans.
    let (_, three_two) = spans(frac(120, 1), CountedNote::Quarter, false, 5, 4, &[3, 2]);
    let (_, two_three) = spans(frac(120, 1), CountedNote::Quarter, false, 5, 4, &[2, 3]);
    assert_eq!(three_two, vec![frac(72_000, 1), frac(48_000, 1)]);
    assert_eq!(two_three, vec![frac(48_000, 1), frac(72_000, 1)]);
    // 9/8 as 2+2+2+3, with a fractional tempo.
    let (numbers, lengths) = spans(
        frac(1_333, 10),
        CountedNote::Quarter,
        false,
        9,
        8,
        &[2, 2, 2, 3],
    );
    assert_eq!(numbers, vec![1, 2, 3, 4]);
    assert_eq!(lengths.first(), Some(&frac(2 * 2_880_000 * 10, 1_333 * 2)));
}

#[test]
fn timeline_tempo_and_sample_rate_extremes_stay_exact() {
    let bar = |tempo: ExactFraction, rate: u64| {
        Timeline::new(
            tempo,
            CountedNote::Quarter,
            false,
            4,
            4,
            &[1, 1, 1, 1],
            rate,
        )
        .unwrap()
        .bar_length_frames()
    };
    // 4 x 60 x rate / tempo.
    assert_eq!(bar(frac(20, 1), 44_100), frac(529_200, 1));
    assert_eq!(bar(frac(400, 1), 44_100), frac(26_460, 1));
    assert_eq!(bar(frac(120, 1), 192_000), frac(384_000, 1));
    assert_eq!(bar(frac(120, 1), 88_200), frac(176_400, 1));
    assert_eq!(
        bar(frac(1, 1_000_000), 1_000_000),
        frac(240_000_000_000_000, 1)
    );
    // The slowest tempo, the highest rate and the smallest counted note give
    // the longest bar the limits allow: 32/1 counting thirty-second notes.
    let longest = Timeline::new(
        frac(1, 1_000_000),
        CountedNote::ThirtySecond,
        false,
        32,
        1,
        &[1; 32],
        1_000_000,
    )
    .unwrap();
    assert_eq!(longest.bar_length_frames(), frac(61_440_000_000_000_000, 1));
}

#[test]
fn timeline_is_built_from_the_values_it_is_given_for_any_numerator_up_to_32() {
    // The same validated inputs always give the same timeline (BR2.4).
    let build = || {
        Timeline::new(
            frac(1_333, 10),
            CountedNote::Eighth,
            true,
            11,
            16,
            &[4, 4, 3],
            96_000,
        )
        .unwrap()
    };
    assert_eq!(build(), build());
    assert_eq!(build().sample_rate(), 96_000);
}
