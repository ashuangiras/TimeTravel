//! Tests of the `count` operation (contract 0.4, section 2.4).
//!
//! Written before the behaviour. `count` is the number of distinct exact ticks
//! that `window` selects for the same request, computed without building them.
//! The expectations are the contract's numbers, an independent sum of Euler's
//! totient over the reduced denominators (written here), the brute-force scan of
//! `support_0_4.rs`, and `window` itself.

#[path = "support_0_4.rs"]
mod support;

use std::collections::BTreeSet;
use std::time::Instant;

use timetravel_contract::ErrorCode;
use timetravel_engine::api::{
    TypedCountRequest, TypedMeter, TypedTempo, TypedWindow, answer_count_typed,
};
use timetravel_engine::timeline::CountedNote;

use support::{
    Lcg, TA, TB, TC, TF, TW, Tl, brief, brute_window, count_of, count_text, endpoint,
    fixture_examples, refused, window_of, window_text,
};

fn count_value(text: &str) -> u128 {
    count_of(text).count.parse().expect("a canonical count")
}

// ---------------------------------------------------------------------------
// The contract's numbers
// ---------------------------------------------------------------------------

#[test]
fn count_ct2_a_bar_the_window_refuses_is_answered() {
    // TW, division 250,000: a million positions in one bar.
    let text = count_text(&TW, 0, 4_000_000, &[250_000], "time");
    assert_eq!(count_value(&text), 1_000_000);
    let window = window_text(&TW, 0, 4_000_000, &[250_000], "time");
    assert_eq!(brief(&refused(&window)), "limit-exceeded - positions");
}

#[test]
fn count_ct3_a_million_bars_are_counted_without_expanding_them() {
    let started = Instant::now();
    let text = count_text(&TW, 0, 4_000_000_000_000, &[1_000_000, 250_000, 3], "time");
    let result = count_of(&text);
    assert_eq!(result.count, "4000008000000");
    assert_eq!(result.window.frame_count, "4000000000000");
    // By inclusion and exclusion over one span: 1,000,000 + 250,000 + 3 - 250,000
    // - 1 - 1 + 1 = 1,000,002 distinct fractions, four spans, a million bars.
    assert_eq!(1_000_002_u128 * 4 * 1_000_000, 4_000_008_000_000);
    assert!(started.elapsed().as_secs() < 30, "it must not enumerate");
}

#[test]
fn count_the_shared_ticks_of_several_divisions_are_counted_once() {
    // Divisions 2, 4 and 6 reach 0, 1/2, 1/4, 3/4, 1/3, 2/3, 1/6 and 5/6: eight
    // distinct ticks in a span, 32 in a bar of TA.
    assert_eq!(
        count_value(&count_text(&TA, 0, 96_000, &[2, 4, 6], "time")),
        32
    );
    // 5 and 6 share only the span start: 5 + 6 - 1 = 10 a span, 40 a bar.
    assert_eq!(
        count_value(&count_text(&TA, 0, 96_000, &[5, 6], "time")),
        40
    );
    // A repeated division counts once.
    assert_eq!(
        count_value(&count_text(&TA, 0, 96_000, &[6, 5, 6, 5], "time")),
        40
    );
}

#[test]
fn count_a_whole_timeline_of_bars_counts_each_bar_once() {
    let started = Instant::now();
    for (assign, nearest) in [("time", false), ("nearest-frame", true)] {
        let last = endpoint(&TA, nearest);
        // Under `nearest-frame` the first half frame below the origin holds no tick.
        assert_eq!(
            count_value(&count_text(&TA, 0, last, &[5, 6], assign)),
            40 * 1_010_000,
            "{assign}"
        );
    }
    assert!(started.elapsed().as_secs() < 30);
}

#[test]
fn count_the_contracts_section_sizes_for_a_bar_8_bars_and_32_bars() {
    // TA, divisions 5 and 6: 40 ticks a bar (section 3.1).
    for (bars, ticks) in [(1_i128, 40_u128), (8, 320), (32, 1_280)] {
        assert_eq!(
            count_value(&count_text(&TA, 0, 96_000 * bars, &[5, 6], "time")),
            ticks
        );
    }
    // Twelve divisions give 624 a bar (section 3.1): 4,992 in 8 bars, 19,968 in 32.
    let twelve = [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64];
    for (bars, ticks) in [(1_i128, 624_u128), (8, 4_992), (32, 19_968)] {
        assert_eq!(
            count_value(&count_text(&TA, 0, 96_000 * bars, &twelve, "time")),
            ticks
        );
    }
}

/// Euler's totient by trial division: independent of the engine's Moebius sum.
fn totient(mut n: u64) -> u64 {
    let mut result = n;
    let mut p = 2;
    while p * p <= n {
        if n.is_multiple_of(p) {
            while n.is_multiple_of(p) {
                n /= p;
            }
            result -= result / p;
        }
        p += 1;
    }
    if n > 1 {
        result -= result / n;
    }
    result
}

fn divisors(n: u64) -> Vec<u64> {
    let mut found = Vec::new();
    let mut i = 1;
    while i * i <= n {
        if n.is_multiple_of(i) {
            found.push(i);
            found.push(n / i);
        }
        i += 1;
    }
    found
}

/// The distinct ticks of one span for the divisions: the sum of Euler's phi over
/// the denominators that divide some division.
fn ticks_per_span(divisions: &[u64]) -> u64 {
    let denominators: BTreeSet<u64> = divisions.iter().flat_map(|d| divisors(*d)).collect();
    denominators.into_iter().map(totient).sum()
}

const HIGH_DIVISORS: [u64; 64] = [
    332_640, 360_360, 393_120, 415_800, 443_520, 471_240, 480_480, 491_400, 498_960, 514_080,
    524_160, 526_680, 540_540, 554_400, 556_920, 574_560, 582_120, 589_680, 600_600, 604_800,
    617_760, 622_440, 628_320, 637_560, 642_600, 655_200, 665_280, 685_440, 687_960, 693_000,
    695_520, 702_240, 706_860, 718_200, 720_720, 739_200, 742_560, 748_440, 753_480, 756_000,
    766_080, 771_120, 772_200, 776_160, 785_400, 786_240, 790_020, 803_880, 807_840, 813_960,
    831_600, 856_800, 861_840, 887_040, 900_900, 907_200, 917_280, 926_640, 942_480, 957_600,
    960_960, 970_200, 982_800, 997_920,
];

#[test]
fn count_the_64_value_high_divisor_workload_is_counted_fast_and_exactly() {
    // TW: every span is 1,000,000 frames, so every division up to 1,000,000 is
    // available. The per-span count, 28,428,240, is the contract's figure and the
    // independent sum of Euler's phi over the reduced denominators.
    assert_eq!(HIGH_DIVISORS.len(), 64);
    let per_span = ticks_per_span(&HIGH_DIVISORS);
    assert_eq!(per_span, 28_428_240);
    let started = Instant::now();
    let one_bar = count_text(&TW, 0, 4_000_000, &HIGH_DIVISORS, "time");
    assert_eq!(count_value(&one_bar), 113_712_960);
    let a_million_bars = count_text(&TW, 0, 4_000_000_000_000, &HIGH_DIVISORS, "time");
    assert_eq!(count_value(&a_million_bars), 113_712_960_000_000);
    // A section cut mid-bar by a window that also holds whole bars.
    let cut = count_text(&TW, 1_000_000, 11_000_000, &HIGH_DIVISORS, "time");
    // Span 2 of bar 1, 3 and 4, then bars 2 and 3 whole, then span 1 and 2 of bar 4:
    // [1e6, 11e6) is exactly 10 spans, each holding 28,428,240 ticks.
    assert_eq!(count_value(&cut), 10 * u128::from(per_span));
    assert!(
        started.elapsed().as_secs() < 60,
        "the Moebius count must not enumerate: {:?}",
        started.elapsed()
    );
}

// ---------------------------------------------------------------------------
// count equals the window's positions
// ---------------------------------------------------------------------------

/// The count request of a window request: the operation changes and
/// `frameRounding` goes.
fn as_count(request: &str) -> String {
    request
        .replacen(r#""operation":"window""#, r#""operation":"count""#, 1)
        .replacen(r#","frameRounding":"nearest""#, "", 1)
}

#[test]
fn count_ct1_equals_the_number_of_positions_of_every_window_fixture() {
    let examples = fixture_examples("window");
    assert_eq!(examples.len(), 31);
    for (name, example) in examples {
        let window = window_of(&example.request);
        let count = count_of(&as_count(&example.request));
        assert_eq!(
            count.count,
            window.positions.len().to_string(),
            "{name}: count = the length of positions"
        );
        assert_eq!(count.window, window.window, "{name}");
        assert_eq!(count.unavailable_spans, window.unavailable_spans, "{name}");
    }
}

#[test]
fn count_property_equals_the_window_and_the_brute_force_on_random_windows() {
    let mut random = Lcg(0xC0_0A_7E_D5);
    let timelines: [(&Tl, &[u64]); 5] = [
        (&TA, &[5, 6, 7]),
        (&TB, &[3, 4, 9]),
        (&TC, &[2, 3, 5, 8]),
        (&TF, &[1, 4, 6]),
        (&TA, &[1, 2, 3, 4, 5, 6, 8, 12]),
    ];
    for (tl, divisions) in timelines {
        for case in 0..10 {
            let first = i128::from(random.below(300_000_000));
            let end = first + i128::from(random.below(400_000));
            for (assign, nearest) in [("time", false), ("nearest-frame", true)] {
                let count = count_value(&count_text(tl, first, end, divisions, assign));
                let window = window_of(&window_text(tl, first, end, divisions, assign));
                let brute = brute_window(tl, divisions, first, end, nearest);
                assert_eq!(
                    count,
                    window.positions.len() as u128,
                    "{} {assign} case {case}: count = positions",
                    tl.name
                );
                assert_eq!(
                    count,
                    brute.len() as u128,
                    "{} {assign} case {case}: brute force",
                    tl.name
                );
            }
        }
    }
}

#[test]
fn count_property_is_additive_over_adjacent_windows_under_both_assignments() {
    let mut random = Lcg(0x0ADD_171F);
    for (tl, divisions) in [
        (&TA, &[5_u64, 6][..]),
        (&TB, &[7][..]),
        (&TC, &[2, 3][..]),
        (&TF, &[9][..]),
    ] {
        for (assign, nearest) in [("time", false), ("nearest-frame", true)] {
            for stretch_end in [
                4_000_000_i128 + i128::from(random.below(5_000_000)),
                endpoint(tl, nearest),
            ] {
                let a = stretch_end - 3_000_000;
                let b = a + i128::from(random.below(2_999_999)) + 1;
                let c = stretch_end;
                let (ab, bc, ac) = (
                    count_value(&count_text(tl, a, b, divisions, assign)),
                    count_value(&count_text(tl, b, c, divisions, assign)),
                    count_value(&count_text(tl, a, c, divisions, assign)),
                );
                assert_eq!(ab + bc, ac, "{} {assign} [{a}, {b}, {c})", tl.name);
            }
        }
    }
}

#[test]
fn count_above_the_cap_answers_while_the_window_is_refused_exactly_when_it_is_above() {
    // TA, divisions 5 and 6: 40 a bar, so 5,000 bars is 200,000 positions. (The
    // window at the limit itself is built in full by `window.rs`.)
    for bars in [4_999_i128, 5_000, 5_001, 5_002] {
        let end = 96_000 * bars;
        let count = count_value(&count_text(&TA, 0, end, &[5, 6], "time"));
        assert_eq!(count, 40 * u128::try_from(bars).expect("positive"));
        let window = support::ask(&window_text(&TA, 0, end, &[5, 6], "time"));
        if count > 200_000 {
            let error = window.expect_err("above the cap");
            assert_eq!(brief(&error), "limit-exceeded - positions", "{bars} bars");
        } else {
            assert!(count <= 200_000, "{bars} bars is within the cap");
        }
    }
}

// ---------------------------------------------------------------------------
// Edges
// ---------------------------------------------------------------------------

#[test]
fn count_distinct_ticks_in_one_sample_count_separately() {
    assert_eq!(
        count_value(&count_text(&TA, 1, 2, &[24_000, 23_999], "time")),
        2
    );
}

#[test]
fn count_an_empty_window_no_divisions_and_no_available_division_count_zero() {
    assert_eq!(
        count_of(&count_text(&TA, 5_000, 5_000, &[1], "time")).count,
        "0"
    );
    assert_eq!(
        count_of(&count_text(&TA, 0, 96_000, &[], "time")).count,
        "0"
    );
    let none = count_of(&count_text(&TA, 0, 96_000, &[24_001], "time"));
    assert_eq!(none.count, "0");
    assert_eq!(none.unavailable_spans.len(), 4);
    assert_eq!(none.unavailable_spans[0].frames_per_step.numerator, "24000");
    assert_eq!(
        none.unavailable_spans[0].frames_per_step.denominator,
        "24001"
    );
}

#[test]
fn count_a_division_only_available_in_some_spans_counts_those_spans() {
    // TC, division 30,000: available in span 3 only (36,000 frames): 30,000 ticks a bar.
    assert_eq!(
        count_value(&count_text(&TC, 0, 84_000, &[30_000], "time")),
        30_000
    );
    // With division 2 as well: spans 1 and 2 hold 2 each, and span 3 still holds
    // 30,000, because the ticks 0 and 1/2 of division 2 are among them.
    assert_eq!(
        count_value(&count_text(&TC, 0, 84_000, &[30_000, 2], "time")),
        2 + 2 + 30_000
    );
}

#[test]
fn count_the_assignments_differ_only_for_a_tick_between_frames() {
    // TB bar 2 at 82,687.5: `time` counts it in the window below 82,688, `nearest-frame` above.
    assert_eq!(
        count_value(&count_text(&TB, 82_176, 82_688, &[1], "time")),
        1
    );
    assert_eq!(
        count_value(&count_text(&TB, 82_176, 82_688, &[1], "nearest-frame")),
        0
    );
    assert_eq!(
        count_value(&count_text(&TB, 82_688, 83_200, &[1], "time")),
        0
    );
    assert_eq!(
        count_value(&count_text(&TB, 82_688, 83_200, &[1], "nearest-frame")),
        1
    );
}

#[test]
fn count_follows_the_windows_endpoints() {
    for (tl, divisions) in [(&TA, 24_000_u64), (&TF, 22_153)] {
        for (assign, nearest) in [("time", false), ("nearest-frame", true)] {
            let last = endpoint(tl, nearest);
            let counted = count_value(&count_text(tl, last - 3, last, &[divisions], assign));
            let window = window_of(&window_text(tl, last - 3, last, &[divisions], assign));
            assert_eq!(
                counted,
                window.positions.len() as u128,
                "{} {assign}",
                tl.name
            );
            assert!(
                counted >= 1,
                "the last tick is retrievable: {} {assign}",
                tl.name
            );
            let error = refused(&count_text(tl, last - 2, last + 1, &[divisions], assign));
            assert_eq!(
                brief(&error),
                "limit-exceeded window.endFrameExclusive bar-number",
                "{} {assign}",
                tl.name
            );
        }
    }
    // Under `nearest-frame` the bin that straddles the end holds no tick: it is
    // legal and counts zero.
    let last = endpoint(&TA, true);
    assert_eq!(
        count_value(&count_text(&TA, last - 1, last, &[24_000], "nearest-frame")),
        0
    );
}

#[test]
fn count_has_no_frame_rounding_and_exists_from_0_4_only() {
    let with_rounding = count_text(&TA, 0, 10, &[1], "time").replacen(
        r#""assign":"time""#,
        r#""assign":"time","frameRounding":"nearest""#,
        1,
    );
    assert_eq!(
        brief(&refused(&with_rounding)),
        "invalid-field frameRounding unknown-field"
    );
    assert_eq!(
        refused(&with_rounding).message,
        "The request has a field the count operation does not define: frameRounding."
    );
    let in_0_3 = count_text(&TA, 0, 10, &[1], "time").replacen("\"0.4\"", "\"0.3\"", 1);
    let error = refused(&in_0_3);
    assert_eq!(brief(&error), "invalid-field operation allowed-value");
    assert_eq!(error.version, "0.3");
    let in_0_1 = count_text(&TA, 0, 10, &[1], "time").replacen("\"0.4\"", "\"0.1\"", 1);
    assert_eq!(
        brief(&refused(&in_0_1)),
        "invalid-field operation unknown-field"
    );
}

#[test]
fn count_the_value_checks_are_the_windows() {
    let beyond = "170141183460469231731687303715884105728";
    let error = refused(&support::window_request(
        &TA,
        "count",
        "0",
        beyond,
        &[1],
        None,
        false,
    ));
    assert_eq!(
        brief(&error),
        "unrepresentable-value window.endFrameExclusive exact-value-bound"
    );
    let error = refused(&support::window_request(
        &TA,
        "count",
        "9",
        "3",
        &[1],
        None,
        false,
    ));
    assert_eq!(
        brief(&error),
        "invalid-field window.endFrameExclusive allowed-range"
    );
    let error = refused(&support::window_request(
        &TA,
        "count",
        "0",
        "3",
        &[1],
        Some("floor"),
        false,
    ));
    assert_eq!(brief(&error), "invalid-field assign allowed-value");
}

// ---------------------------------------------------------------------------
// The typed entry
// ---------------------------------------------------------------------------

#[test]
fn count_the_typed_entry_answers_the_decoded_answer_and_has_no_positions_limit() {
    use timetravel_contract::Assign;
    let request = TypedCountRequest {
        version: "0.4".to_owned(),
        changes: Vec::new(),
        tempo: TypedTempo {
            value: "60".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 1_000_000,
        window: TypedWindow {
            first_frame: 0,
            end_frame_exclusive: 4_000_000_000_000,
        },
        divisions: vec![1_000_000, 250_000, 3],
        assign: Assign::Time,
    };
    let typed = answer_count_typed(&request).expect("a valid request");
    assert_eq!(typed.count, "4000008000000");
    assert_eq!(
        typed,
        count_of(&count_text(
            &TW,
            0,
            4_000_000_000_000,
            &[1_000_000, 250_000, 3],
            "time"
        ))
    );
    let mut refused_request = request;
    refused_request.version = "0.2".to_owned();
    let error = answer_count_typed(&refused_request).expect_err("not in 0.2");
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.version, "0.2");
}

#[test]
fn count_the_helper_that_turns_a_window_fixture_into_a_count_request_is_consistent() {
    // A guard for the helper the other tests share: the count request has no
    // frameRounding and names the count operation.
    let (_, example) = fixture_examples("window")
        .into_iter()
        .find(|(name, _)| name == "window-512-frame-block")
        .expect("the WI1 fixture");
    let converted = as_count(&example.request);
    assert!(converted.contains(r#""operation":"count""#));
    assert!(!converted.contains("frameRounding"));
    assert_eq!(count_of(&converted).count, "1");
}
