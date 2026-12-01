//! Tests for the range resolver (BR3.1, BR3.2, BR2.4). Written before the behaviour.

use timetravel_engine::exact::ExactFraction;
use timetravel_engine::range::{BarRange, RangeError, resolve};
use timetravel_engine::timeline::{CountedNote, Timeline};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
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
fn range_refuses_a_zero_bar_number_or_count_and_reports_overflow() {
    let timeline = reference_timeline();
    assert_eq!(resolve(&timeline, 0, 1).err(), Some(RangeError::ZeroBar));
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
        resolve(&enormous, u64::MAX, 1),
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
        let start = 1 + rng.below(40);
        let first_count = 1 + rng.below(6);
        let second_count = 1 + rng.below(6);

        let first = resolve(&timeline, start, first_count).unwrap();
        let second = resolve(&timeline, start + first_count, second_count).unwrap();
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
