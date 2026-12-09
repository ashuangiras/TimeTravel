//! Tests for the range resolver (BR3.1, BR3.2, BR2.4). Written before the behaviour.

use timetravel_contract::limits;
use timetravel_engine::exact::ExactFraction;
use timetravel_engine::input::{Field, LimitName, Limits, Rejection, Rule, WholeInput};
use timetravel_engine::range::{BarRange, RangeError, check_bar_count, check_start_bar, resolve};
use timetravel_engine::timeline::{CountedNote, Timeline};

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

fn reference_timeline() -> Timeline {
    Timeline::new(
        frac(120, 1),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        48_000,
    )
    .unwrap()
}

fn bpm_128_at_44_1_khz() -> Timeline {
    Timeline::new(
        frac(128, 1),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        44_100,
    )
    .unwrap()
}

fn frames(range: &BarRange) -> (i128, i128, i128) {
    (
        range.first_frame(),
        range.end_frame_exclusive(),
        range.frame_count(),
    )
}

#[test]
fn range_one_bar_at_the_reference_settings_is_frames_0_to_95999() {
    let range = resolve(&reference_timeline(), 1, 1).unwrap();
    assert_eq!(frames(&range), (0, 96_000, 96_000));
    assert_eq!((range.start_bar(), range.bar_count()), (1, 1));
    assert_eq!(range.bars().len(), 1);
}

#[test]
fn range_two_bars_are_frames_0_to_191999() {
    let range = resolve(&reference_timeline(), 1, 2).unwrap();
    assert_eq!(frames(&range), (0, 192_000, 192_000));
    let bars = range.bars();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[1].bar(), 2);
    assert_eq!(bars[1].start().frame(), 96_000);
    assert_eq!(bars[1].end().frame(), 192_000);
}

#[test]
fn range_a_later_start_bar_begins_at_its_exact_offset() {
    let range = resolve(&reference_timeline(), 5, 4).unwrap();
    // Bars 5 to 8 are frames 384,000 to 767,999 (contract fixtures list).
    assert_eq!(frames(&range), (384_000, 768_000, 384_000));
    assert_eq!(range.bars().first().map(|bar| bar.bar()), Some(5));
}

#[test]
fn range_the_boundary_between_frames_is_the_adjacent_range_example() {
    // 128 quarter-note BPM, 4/4, 44.1 kHz: bar 2 begins at 82,687.5 frames.
    let timeline = bpm_128_at_44_1_khz();
    let bar_1 = resolve(&timeline, 1, 1).unwrap();
    let bar_2 = resolve(&timeline, 2, 1).unwrap();
    // Bar 1 is frames 0 to 82,687 and bar 2 starts at frame 82,688.
    assert_eq!(bar_1.first_frame(), 0);
    assert_eq!(bar_1.end_frame_exclusive(), 82_688);
    assert_eq!(bar_2.first_frame(), 82_688);
    assert_eq!(bar_2.end_frame_exclusive(), 165_375);
    assert_eq!(bar_2.end_frame_exclusive() - 1, 165_374);
    assert_eq!(bar_1.end_frame_exclusive(), bar_2.first_frame());

    // The ruler keeps the exact boundary: bar 1 ends at 82,687 and a half.
    let boundary = bar_1.bars()[0].end();
    assert_eq!(boundary.frame(), 82_687);
    assert_eq!(boundary.remainder(), frac(1, 2));
    assert_eq!(boundary.nearest_frame(), Ok(82_688));
    assert_eq!(bar_2.bars()[0].start(), boundary);
}

#[test]
fn range_the_ruler_lists_every_beat_span_with_its_start_and_end() {
    let range = resolve(&reference_timeline(), 1, 2).unwrap();
    let first_bar = &range.bars()[0];
    let spans: Vec<(u32, i128, i128)> = first_bar
        .beat_spans()
        .iter()
        .map(|span| (span.span(), span.start().frame(), span.end().frame()))
        .collect();
    assert_eq!(
        spans,
        vec![
            (1, 0, 24_000),
            (2, 24_000, 48_000),
            (3, 48_000, 72_000),
            (4, 72_000, 96_000)
        ]
    );
    let second_bar = &range.bars()[1];
    let last_span = second_bar.beat_spans().last().unwrap();
    assert_eq!(last_span.bar(), 2);
    assert_eq!(last_span.start().frame(), 168_000);
    assert_eq!(last_span.end(), second_bar.end());
    assert_eq!(last_span.length_frames(), frac(24_000, 1));
    assert_eq!(last_span.start_exact(), frac(168_000, 1));
}

#[test]
fn range_uneven_groupings_place_spans_exactly() {
    // 7/8 grouped 2+2+3 at 120 eighth notes a minute and 48 kHz.
    let timeline = Timeline::new(
        frac(120, 1),
        CountedNote::Eighth,
        false,
        7,
        8,
        &[2, 2, 3],
        48_000,
    )
    .unwrap();
    let range = resolve(&timeline, 1, 2).unwrap();
    let starts: Vec<i128> = range
        .bars()
        .iter()
        .flat_map(|bar| bar.beat_spans().iter().map(|span| span.start().frame()))
        .collect();
    assert_eq!(starts, vec![0, 48_000, 96_000, 168_000, 216_000, 264_000]);
    assert_eq!(range.end_frame_exclusive(), 336_000);
}

#[test]
fn range_refuses_a_zero_bar_count_accepts_bar_0_and_reports_overflow() {
    let timeline = reference_timeline();
    // Bar 0 is the bar before bar 1 (contract 0.6; the contract's own checks refuse it
    // before 0.6), so a range may start there: it ends where bar 1 starts.
    let before = resolve(&timeline, 0, 1).expect("a range at bar 0");
    assert_eq!(before.start_bar(), 0);
    assert_eq!(before.end_frame_exclusive(), 0);
    assert_eq!(before.first_frame(), -before.frame_count());
    assert_eq!(resolve(&timeline, 1, 0).err(), Some(RangeError::ZeroBar));

    // A timeline so long that bar numbers near u64::MAX pass the 127-bit bound.
    let enormous = Timeline::new(
        frac(1, 1_000_000_000_000_000_000_000_000_000_000),
        CountedNote::Quarter,
        false,
        4,
        4,
        &[1, 1, 1, 1],
        48_000,
    )
    .unwrap();
    assert!(matches!(
        resolve(&enormous, i64::MAX, 1),
        Err(RangeError::Exact(_))
    ));
}

/// A tiny deterministic generator, so the property test needs no extra crate.
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
}

fn random_timeline(rng: &mut Xorshift) -> Timeline {
    let tempo = frac(i128::from(400 + rng.below(2_600)), 10);
    let rate = [22_050, 44_100, 48_000, 88_200, 96_000][rng.below(5) as usize];
    let note = [
        CountedNote::Quarter,
        CountedNote::Eighth,
        CountedNote::Half,
        CountedNote::Sixteenth,
    ][rng.below(4) as usize];
    let (numerator, grouping): (u32, &[u32]) = match rng.below(4) {
        0 => (4, &[1, 1, 1, 1]),
        1 => (7, &[2, 2, 3]),
        2 => (6, &[3, 3]),
        _ => (3, &[1, 1, 1]),
    };
    Timeline::new(
        tempo,
        note,
        rng.below(2) == 1,
        numerator,
        [4, 8, 16][rng.below(3) as usize],
        grouping,
        rate,
    )
    .unwrap()
}

#[test]
fn range_property_adjacent_ranges_leave_no_gap_and_no_overlap() {
    // Beyond U1's two cases (BR2.4): fractional beat lengths and other bar counts.
    let mut rng = Xorshift(0xD1B5_4A32_D192_ED03);
    for _ in 0..400 {
        let timeline = random_timeline(&mut rng);
        let start = i64::try_from(1 + rng.below(40)).unwrap();
        let first_count = 1 + rng.below(6);
        let second_count = 1 + rng.below(6);

        let first = resolve(&timeline, start, first_count).unwrap();
        let second = resolve(
            &timeline,
            start + i64::try_from(first_count).unwrap(),
            second_count,
        )
        .unwrap();
        let combined = resolve(&timeline, start, first_count + second_count).unwrap();

        // No gap and no overlap: one range ends exactly where the next begins.
        assert_eq!(first.end_frame_exclusive(), second.first_frame());
        // Together they hold exactly the frames of the combined range.
        assert_eq!(first.first_frame(), combined.first_frame());
        assert_eq!(second.end_frame_exclusive(), combined.end_frame_exclusive());
        assert_eq!(
            first.frame_count() + second.frame_count(),
            combined.frame_count()
        );
        // The ruler is continuous: every bar starts where the previous one ended.
        for pair in combined.bars().windows(2) {
            assert_eq!(pair[0].end(), pair[1].start());
        }
        // A bar's spans tile it exactly.
        for bar in combined.bars() {
            let spans = bar.beat_spans();
            assert_eq!(spans.first().map(|span| span.start()), Some(bar.start()));
            assert_eq!(spans.last().map(|span| span.end()), Some(bar.end()));
            for pair in spans.windows(2) {
                assert_eq!(pair[0].end(), pair[1].start());
            }
        }
    }
}

// ---------------------------------------------------------------------------
// U2 Step 7 (BR1.5, BR3.1 to BR3.4; S1 to S3, S14): the range for any start bar
// and bar count, its limits at and beyond, and the largest request. Written
// before the checks.
// ---------------------------------------------------------------------------

fn contains(range: &BarRange, frame: i128) -> bool {
    range.first_frame() <= frame && frame < range.end_frame_exclusive()
}

#[test]
fn range_start_bar_is_a_whole_number_from_1_to_the_limit() {
    let check = |value: WholeInput| check_start_bar(value, &documented());
    assert_eq!(check(WholeInput::Value(1)), Ok(1));
    assert_eq!(check(WholeInput::Value(5)), Ok(5));
    assert_eq!(
        check(WholeInput::Value(1_000_000)),
        Ok(1_000_000),
        "at the limit"
    );
    let below = Err(Rejection::rule(Field::StartBar, Rule::PositiveWholeNumber));
    assert_eq!(check(WholeInput::Value(0)), below);
    assert_eq!(check(WholeInput::Negative), below);
    let above = Err(Rejection::limit(Field::StartBar, LimitName::StartBar));
    assert_eq!(check(WholeInput::Value(1_000_001)), above, "one beyond");
    assert_eq!(check(WholeInput::Value(u64::MAX)), above);
    assert_eq!(check(WholeInput::TooLarge), above, "of any size");
}

#[test]
fn range_bar_count_is_a_whole_number_from_1_to_the_limit() {
    let check = |value: WholeInput| check_bar_count(value, &documented());
    assert_eq!(check(WholeInput::Value(1)), Ok(1));
    assert_eq!(check(WholeInput::Value(4)), Ok(4));
    assert_eq!(check(WholeInput::Value(10_000)), Ok(10_000), "at the limit");
    let below = Err(Rejection::rule(Field::BarCount, Rule::PositiveWholeNumber));
    assert_eq!(check(WholeInput::Value(0)), below);
    assert_eq!(check(WholeInput::Negative), below);
    let above = Err(Rejection::limit(Field::BarCount, LimitName::BarCount));
    assert_eq!(check(WholeInput::Value(10_001)), above, "one beyond");
    assert_eq!(check(WholeInput::Value(u64::MAX)), above);
    assert_eq!(check(WholeInput::TooLarge), above, "of any size");
}

#[test]
fn range_the_limits_are_the_ones_supplied() {
    let small = Limits {
        start_bar: 10,
        bar_count: 3,
        ..documented()
    };
    assert_eq!(check_start_bar(WholeInput::Value(10), &small), Ok(10));
    assert_eq!(
        check_start_bar(WholeInput::Value(11), &small),
        Err(Rejection::limit(Field::StartBar, LimitName::StartBar))
    );
    assert_eq!(check_bar_count(WholeInput::Value(3), &small), Ok(3));
    assert_eq!(
        check_bar_count(WholeInput::Value(4), &small),
        Err(Rejection::limit(Field::BarCount, LimitName::BarCount))
    );
}

#[test]
fn range_s1_bars_5_to_8_hold_frames_384000_to_767999_and_four_ruler_bars() {
    let range = resolve(&reference_timeline(), 5, 4).unwrap();
    assert_eq!(range.first_frame(), 384_000);
    assert_eq!(range.end_frame_exclusive() - 1, 767_999, "the last frame");
    assert_eq!(range.end_frame_exclusive(), 768_000);
    let numbers: Vec<i64> = range.bars().iter().map(|bar| bar.bar()).collect();
    assert_eq!(numbers, vec![5, 6, 7, 8]);
}

#[test]
fn range_s2_adjacent_ranges_share_no_frame_and_leave_no_gap() {
    let timeline = bpm_128_at_44_1_khz();
    let bar_1 = resolve(&timeline, 1, 1).unwrap();
    let bar_2 = resolve(&timeline, 2, 1).unwrap();
    let both = resolve(&timeline, 1, 2).unwrap();
    assert_eq!(
        (bar_1.first_frame(), bar_1.end_frame_exclusive() - 1),
        (0, 82_687)
    );
    assert_eq!(
        (bar_2.first_frame(), bar_2.end_frame_exclusive() - 1),
        (82_688, 165_374)
    );
    assert_eq!(
        (both.first_frame(), both.end_frame_exclusive() - 1),
        (0, 165_374)
    );
    assert_eq!(
        both.frame_count(),
        bar_1.frame_count() + bar_2.frame_count()
    );
    // Frame 82,687 is in bar 1 only and frame 82,688 in bar 2 only.
    assert!(contains(&bar_1, 82_687) && !contains(&bar_2, 82_687));
    assert!(!contains(&bar_1, 82_688) && contains(&bar_2, 82_688));
    // Every frame of the combined range is in exactly one of the two.
    for frame in [0, 1, 82_686, 82_687, 82_688, 82_689, 165_373, 165_374] {
        assert_eq!(
            usize::from(contains(&bar_1, frame)) + usize::from(contains(&bar_2, frame)),
            1,
            "frame {frame}"
        );
        assert!(contains(&both, frame));
    }
    assert!(!contains(&both, 165_375) && !contains(&both, -1));
}

#[test]
fn range_s3_a_bar_alone_and_inside_a_longer_range_are_identical() {
    for timeline in [reference_timeline(), bpm_128_at_44_1_khz()] {
        let alone = resolve(&timeline, 5, 1).unwrap();
        let inside = resolve(&timeline, 5, 4).unwrap();
        assert_eq!(alone.bars().first(), inside.bars().first());
        assert_eq!(alone.first_frame(), inside.first_frame());
        // A later bar is the same as well, wherever it falls in the range.
        let later_alone = resolve(&timeline, 7, 1).unwrap();
        assert_eq!(inside.bars().get(2), later_alone.bars().first());
    }
}

#[test]
fn range_half_open_rule_matches_an_independent_ceiling_for_any_start_and_count() {
    // 128 quarter-note BPM at 44.1 kHz: a bar is 165,375/2 frames, so every
    // odd-numbered boundary falls between two frames.
    let timeline = bpm_128_at_44_1_khz();
    let mut rng = Xorshift(0x1234_5678_9ABC_DEF1);
    let mut cases = vec![(1, 1), (2, 1), (1, 2), (1_000_000, 10_000), (999_999, 2)];
    for _ in 0..300 {
        cases.push((
            i64::try_from(1 + rng.below(1_000_000)).unwrap(),
            1 + rng.below(200),
        ));
    }
    for (start_bar, bar_count) in cases {
        let range = resolve(&timeline, start_bar, bar_count).unwrap();
        // ceil(n x 165,375 / 2) = (n x 165,375 + 1) / 2 for a whole number n.
        let ceil_half = |bars: i128| (bars * 165_375 + 1) / 2;
        assert_eq!(
            range.first_frame(),
            ceil_half(i128::from(start_bar) - 1),
            "{start_bar}+{bar_count}"
        );
        assert_eq!(
            range.end_frame_exclusive(),
            ceil_half(i128::from(start_bar) - 1 + i128::from(bar_count)),
            "{start_bar}+{bar_count}"
        );
        assert_eq!(
            range.frame_count(),
            range.end_frame_exclusive() - range.first_frame()
        );
        // The ruler's first bar starts at the exact (not rounded) range start.
        let first = range.bars().first().unwrap();
        assert_eq!(
            first.start().to_fraction().unwrap(),
            frac(i128::from(start_bar - 1) * 165_375, 2)
        );
        assert_eq!(range.bars().len() as u64, bar_count);
    }
}

#[test]
fn range_s14_the_largest_request_resolves_to_a_ten_thousand_bar_ruler() {
    let range = resolve(&reference_timeline(), 1_000_000, 10_000).unwrap();
    assert_eq!((range.start_bar(), range.bar_count()), (1_000_000, 10_000));
    assert_eq!(range.bars().len(), 10_000);
    assert_eq!(range.first_frame(), 999_999 * 96_000);
    // The range ends where bar 1,010,000 (the exclusive end bar) would begin,
    // which is the end of the inclusive end bar 1,009,999.
    assert_eq!(range.end_frame_exclusive(), 1_009_999 * 96_000);
    assert_eq!(range.frame_count(), 10_000 * 96_000);
    let first = range.bars().first().unwrap();
    let last = range.bars().last().unwrap();
    assert_eq!(first.bar(), 1_000_000);
    assert_eq!(last.bar(), 1_009_999, "the inclusive end bar");
    assert_eq!(
        last.end().frame(),
        1_009_999 * 96_000,
        "the start of the exclusive end bar 1,010,000"
    );
    for pair in range.bars().windows(2) {
        assert_eq!(pair[0].end(), pair[1].start());
    }
}

#[test]
fn range_the_largest_frame_address_the_limits_allow_stays_inside_the_exact_bound() {
    // The slowest tempo, the highest rate and the longest bar (32/1, thirty-second
    // notes): 6.144 x 10^16 frames a bar, about 6.2 x 10^22 at the last bar's end
    // (1,009,999 bars from the origin).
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
    let range = resolve(&longest, 1_000_000, 10_000).unwrap();
    assert_eq!(range.bars().len(), 10_000);
    assert_eq!(
        range.end_frame_exclusive(),
        62_054_338_560_000_000_000_000,
        "1,009,999 bars of 61,440,000,000,000,000 frames"
    );
    assert!(range.end_frame_exclusive() < timetravel_engine::exact::MAX_MAGNITUDE);
    let last = range.bars().last().unwrap();
    assert_eq!(last.beat_spans().len(), 32);
    assert_eq!(last.beat_spans().last().unwrap().end(), last.end());
}

#[test]
fn range_every_requested_range_is_the_same_whether_asked_alone_or_in_pieces() {
    // The union of two adjacent ranges is the range of the whole, on a timeline
    // with beats that never fall on a frame (S2 generalised).
    let timeline = bpm_128_at_44_1_khz();
    let mut rng = Xorshift(0xFEED_FACE_CAFE_BEEF);
    for _ in 0..200 {
        let start = i64::try_from(1 + rng.below(1_000_000)).unwrap();
        let (first, second) = (1 + rng.below(50), 1 + rng.below(50));
        let a = resolve(&timeline, start, first).unwrap();
        let b = resolve(&timeline, start + i64::try_from(first).unwrap(), second).unwrap();
        let whole = resolve(&timeline, start, first + second).unwrap();
        assert_eq!(a.end_frame_exclusive(), b.first_frame());
        assert_eq!(a.first_frame(), whole.first_frame());
        assert_eq!(b.end_frame_exclusive(), whole.end_frame_exclusive());
        let mut pieces = a.bars().to_vec();
        pieces.extend_from_slice(b.bars());
        assert_eq!(pieces, whole.bars());
    }
}
