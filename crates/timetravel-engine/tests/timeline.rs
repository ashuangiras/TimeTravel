//! Tests for the timeline component (BR2.2, BR2.4). Written before the behaviour.
//!
//! The timeline is built from values it is given; no test relies on a stored
//! constant such as 24,000 frames per beat.

use timetravel_engine::exact::ExactFraction;
use timetravel_engine::timeline::{CountedNote, Timeline, TimelineError};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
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
