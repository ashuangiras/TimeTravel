//! Tests of the `window` operation (contract 0.4, sections 2.3, 3 and 3.2).
//!
//! Written before the behaviour. The expected numbers are the contract's own
//! (sections 3, 3.2 and 6.1), a brute-force scan of every tick of every
//! overlapping bar kept in `support_0_4.rs`, and the fixtures that the Python
//! derivation produced; none of them comes from the engine. The fixture files
//! themselves are run in `fixtures.rs`.

#[path = "support_0_4.rs"]
mod support;

use timetravel_contract::{Answer, ErrorCode, Position};
use timetravel_engine::api::{
    TypedMeter, TypedTempo, TypedWindow, TypedWindowRequest, answer_any_encoded,
    answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

use support::{
    Lcg, TA, TB, TC, TF, TW, Tl, assert_positions_are, brief, brute_ticks, brute_window, count_of,
    count_text, endpoint, int, interval, rat, refused, time_of, window_of, window_request,
    window_text,
};

fn frames_of(positions: &[Position]) -> Vec<String> {
    positions
        .iter()
        .map(|position| position.time.frame.clone())
        .collect()
}

// ---------------------------------------------------------------------------
// WI1 to WI4: whole-frame blocks
// ---------------------------------------------------------------------------

#[test]
fn window_wi1_a_512_frame_block_holds_the_tick_that_is_between_frames() {
    let text = window_request(&TB, "window", "5120", "5632", &[4], None, true);
    let result = window_of(&text);
    assert_eq!(result.window.frame_count, "512");
    assert_eq!(result.positions.len(), 1);
    let position = &result.positions[0];
    assert_eq!(position.time.frame, "5167");
    assert_eq!(position.time.remainder.numerator, "31");
    assert_eq!(position.time.remainder.denominator, "32");
    assert_eq!(position.frames, ["5167", "5168"]);
    assert_eq!(position.nearest_frame.as_deref(), Some("5168"));
    assert_eq!(position.divisions, [4]);
    assert!(result.unavailable_spans.is_empty());
}

#[test]
fn window_wi2_adjacent_blocks_tile_and_the_tick_on_the_shared_bound_is_in_the_later_one() {
    let first = window_of(&window_text(&TA, 3_600, 4_800, &[5, 6], "time"));
    let second = window_of(&window_text(&TA, 4_800, 6_000, &[5, 6], "time"));
    let whole = window_of(&window_text(&TA, 3_600, 6_000, &[5, 6], "time"));
    assert_eq!(frames_of(&first.positions), ["4000"]);
    assert_eq!(first.positions[0].divisions, [6]);
    assert_eq!(frames_of(&second.positions), ["4800"]);
    assert_eq!(second.positions[0].divisions, [5]);
    assert_eq!(frames_of(&whole.positions), ["4000", "4800"]);
    let joined: Vec<Position> = first
        .positions
        .iter()
        .chain(&second.positions)
        .cloned()
        .collect();
    assert_eq!(joined, whole.positions);
}

#[test]
fn window_wi3_the_two_assignments_put_a_tick_between_frames_in_one_window_each() {
    // Bar 2 of TB starts at 82,687 + 1/2: floor frame 82,687, nearest frame 82,688.
    let ask = |first: i128, end: i128, assign: &str| {
        window_of(&window_text(&TB, first, end, &[1], assign)).positions
    };
    let by_time_before = ask(82_176, 82_688, "time");
    assert_eq!(by_time_before.len(), 1, "time: the floor frame is 82,687");
    assert_eq!(
        (
            by_time_before[0].coordinate.bar,
            by_time_before[0].coordinate.span
        ),
        (2, 1)
    );
    assert!(ask(82_688, 83_200, "time").is_empty());
    assert!(ask(82_176, 82_688, "nearest-frame").is_empty());
    let by_nearest = ask(82_688, 83_200, "nearest-frame");
    assert_eq!(
        by_nearest.len(),
        1,
        "nearest-frame: the nearest frame is 82,688"
    );
    // `nearestFrame` is present automatically under `nearest-frame`.
    assert_eq!(by_nearest[0].nearest_frame.as_deref(), Some("82688"));
    // Never both, never neither.
    for assign in ["time", "nearest-frame"] {
        let before = ask(82_176, 82_688, assign).len();
        let after = ask(82_688, 83_200, assign).len();
        assert_eq!(before + after, 1, "{assign}");
    }
    // Under `time` it is absent unless `frameRounding` asks for it.
    assert_eq!(by_time_before[0].nearest_frame, None);
    let rounded = window_of(&window_request(
        &TB,
        "window",
        "82176",
        "82688",
        &[1],
        Some("time"),
        true,
    ));
    assert_eq!(rounded.positions[0].nearest_frame.as_deref(), Some("82688"));
}

#[test]
fn window_assign_defaults_to_time() {
    let omitted = window_request(&TB, "window", "82176", "82688", &[1], None, false);
    let named = window_request(&TB, "window", "82176", "82688", &[1], Some("time"), false);
    assert_eq!(window_of(&omitted), window_of(&named));
}

#[test]
fn window_wi4_a_window_over_a_bar_line_in_7_8_holds_only_the_bar_line() {
    let result = window_of(&window_text(&TC, 83_000, 85_000, &[2, 3], "time"));
    assert_eq!(result.positions.len(), 1);
    let position = &result.positions[0];
    assert_eq!((position.coordinate.bar, position.coordinate.span), (2, 1));
    assert_eq!(position.time.frame, "84000");
    assert_eq!(position.divisions, [2, 3]);
}

// ---------------------------------------------------------------------------
// WI5: a window is bounded by its own ticks, not by the bar around it
// ---------------------------------------------------------------------------

#[test]
fn window_wi5_a_small_window_succeeds_inside_a_bar_the_grid_refuses() {
    // TW, division 250,000: a step of 4 frames, 1,000,000 positions in the bar.
    for assign in ["time", "nearest-frame"] {
        let result = window_of(&window_text(&TW, 999_990, 1_000_010, &[250_000], assign));
        assert_eq!(result.window.frame_count, "20", "{assign}");
        assert_eq!(
            frames_of(&result.positions),
            ["999992", "999996", "1000000", "1000004", "1000008"],
            "{assign}"
        );
        assert!(result.positions.iter().all(|p| p.divisions == [250_000]));
        // They are the ticks `j / 250,000` of spans 1 and 2.
        let coordinates: Vec<(u64, String, String)> = result
            .positions
            .iter()
            .map(|p| {
                (
                    p.coordinate.span,
                    p.coordinate.fraction.numerator.clone(),
                    p.coordinate.fraction.denominator.clone(),
                )
            })
            .collect();
        assert_eq!(
            coordinates,
            [
                (1, "124999".to_owned(), "125000".to_owned()),
                (1, "249999".to_owned(), "250000".to_owned()),
                (2, "0".to_owned(), "1".to_owned()),
                (2, "1".to_owned(), "250000".to_owned()),
                (2, "1".to_owned(), "125000".to_owned()),
            ],
            "{assign}"
        );
    }
    // WI5c: the grid request for the whole bar is refused.
    let grid = format!(
        r#"{{"version":"0.4",{},"startBar":1,"barCount":1,"divisions":[250000]}}"#,
        TW.json
    );
    let error = refused(&grid);
    assert_eq!(brief(&error), "limit-exceeded - positions");
    assert_eq!(
        error.limit.as_ref().map(|l| l.value.as_str()),
        Some("200000")
    );
    assert!(error.suggestion.is_some());
    // The window of the whole bar is refused too, and `count` answers it.
    let whole_bar = window_text(&TW, 0, 4_000_000, &[250_000], "time");
    let error = refused(&whole_bar);
    assert_eq!(brief(&error), "limit-exceeded - positions");
    assert_eq!(
        error.suggestion.as_deref(),
        Some("Use a shorter window, fewer divisions or a coarser division, or ask for the count.")
    );
    assert_eq!(
        count_of(&count_text(&TW, 0, 4_000_000, &[250_000], "time")).count,
        "1000000"
    );
}

#[test]
fn window_a_window_at_the_end_of_the_timeline_never_enumerates_the_bar_around_it() {
    // The last 10 frames of TW: the bar has a million ticks, the window 2.
    let end = endpoint(&TW, false);
    let result = window_of(&window_text(&TW, end - 10, end, &[250_000], "time"));
    assert_eq!(
        frames_of(&result.positions),
        [(end - 8).to_string(), (end - 4).to_string()]
    );
    assert_eq!(result.positions[0].coordinate.bar, 1_010_000);
    assert_eq!(result.positions[0].coordinate.span, 4);
}

// ---------------------------------------------------------------------------
// The positions limit
// ---------------------------------------------------------------------------

#[test]
fn window_the_limit_counts_the_windows_own_positions() {
    // TA, division 6: 24 ticks a bar; [0, 800,000,000) holds exactly 200,000.
    let at_the_limit = count_text(&TA, 0, 800_000_000, &[6], "time");
    assert_eq!(count_of(&at_the_limit).count, "200000");
    let beyond = count_text(&TA, 0, 800_000_001, &[6], "time");
    assert_eq!(count_of(&beyond).count, "200001");
    let error = refused(&window_text(&TA, 0, 800_000_001, &[6], "time"));
    assert_eq!(brief(&error), "limit-exceeded - positions");
    assert_eq!(
        error.message,
        "This window would produce more than 200000 positions."
    );
    // 5,001 bars at 40 ticks a bar is 200,040: refused as a window.
    let error = refused(&window_text(&TA, 0, 480_096_000, &[5, 6], "time"));
    assert_eq!(brief(&error), "limit-exceeded - positions");
    assert_eq!(
        count_of(&count_text(&TA, 0, 480_096_000, &[5, 6], "time")).count,
        "200040"
    );
}

#[test]
fn window_at_the_limit_is_answered_in_full_in_the_grids_order() {
    let result = window_of(&window_text(&TA, 0, 800_000_000, &[6], "time"));
    assert_eq!(result.positions.len(), 200_000);
    let times: Vec<_> = result.positions.iter().map(time_of).collect();
    assert!(times.windows(2).all(|pair| pair[0] < pair[1]), "ascending");
    assert_eq!(result.positions[0].time.frame, "0");
    // The tick at 800,000,000 is the 200,001st and lies outside the window.
    assert_eq!(result.positions[199_999].time.frame, "799996000");
}

// ---------------------------------------------------------------------------
// The terminal window (WT1 to WT3, the endpoints)
// ---------------------------------------------------------------------------

#[test]
fn window_wt_the_endpoints_are_ceil_l_for_time_and_ceil_l_plus_a_half_for_nearest_frame() {
    // TA: L = 96,960,000,000, a whole number.
    assert_eq!(endpoint(&TA, false), 96_960_000_000);
    assert_eq!(endpoint(&TA, true), 96_960_000_001);
    // TF: L = 89,501,538,461 + 7/13.
    assert_eq!(endpoint(&TF, false), 89_501_538_462);
    assert_eq!(endpoint(&TF, true), 89_501_538_463);
    for (tl, divisions) in [(&TA, 24_000_u64), (&TF, 22_153)] {
        for (assign, nearest) in [("time", false), ("nearest-frame", true)] {
            let last = endpoint(tl, nearest);
            let valid = window_text(tl, last - 2, last, &[divisions], assign);
            assert!(window_of(&valid).window.end_frame_exclusive == last.to_string());
            for beyond in [last + 1, last + 2] {
                let error = refused(&window_text(tl, last - 2, beyond, &[divisions], assign));
                assert_eq!(
                    brief(&error),
                    "limit-exceeded window.endFrameExclusive bar-number",
                    "{} {assign} {beyond}",
                    tl.name
                );
                assert_eq!(
                    error.limit.as_ref().map(|l| l.value.as_str()),
                    Some("1010000")
                );
            }
        }
    }
}

#[test]
fn window_wt1_the_last_tick_is_retrievable_one_frame_before_l() {
    // TA, division 24,000 (a one-frame step): the last two ticks are one frame apart.
    let result = window_of(&window_text(
        &TA,
        96_959_999_998,
        96_960_000_000,
        &[24_000],
        "time",
    ));
    assert_eq!(frames_of(&result.positions), ["96959999998", "96959999999"]);
    let last = &result.positions[1];
    assert_eq!((last.coordinate.bar, last.coordinate.span), (1_010_000, 4));
    assert_eq!(last.coordinate.fraction.numerator, "23999");
    assert_eq!(last.coordinate.fraction.denominator, "24000");
    assert!(result.unavailable_spans.is_empty());
}

#[test]
fn window_wt2_adjacent_terminal_windows_leave_no_gap_and_no_duplicate_under_both_rules() {
    let l = endpoint(&TA, false);
    // `time`: [L-2, L-1) and [L-1, L) hold one tick each.
    let time_tiles: Vec<usize> = [(l - 2, l - 1), (l - 1, l)]
        .iter()
        .map(|(a, b)| {
            window_of(&window_text(&TA, *a, *b, &[24_000], "time"))
                .positions
                .len()
        })
        .collect();
    assert_eq!(time_tiles, [1, 1]);
    // `nearest-frame`: the third bin, [L, L+1), straddles the end: legal and empty.
    let nearest_tiles: Vec<usize> = [(l - 2, l - 1), (l - 1, l), (l, l + 1)]
        .iter()
        .map(|(a, b)| {
            window_of(&window_text(&TA, *a, *b, &[24_000], "nearest-frame"))
                .positions
                .len()
        })
        .collect();
    assert_eq!(nearest_tiles, [1, 1, 0]);
    // The one window to the endpoint is the three tiles together.
    let whole = window_of(&window_text(&TA, l - 2, l + 1, &[24_000], "nearest-frame"));
    assert_eq!(
        whole
            .positions
            .iter()
            .map(|p| p.nearest_frame.clone().expect("nearest frame"))
            .collect::<Vec<_>>(),
        ["96959999998", "96959999999"]
    );
}

#[test]
fn window_wt3_the_last_tick_of_a_timeline_whose_end_is_not_a_whole_frame() {
    // TF, division 22,153 (a step of 1.00004 frames).
    let time = window_of(&window_text(
        &TF,
        89_501_538_459,
        89_501_538_462,
        &[22_153],
        "time",
    ));
    assert_eq!(time.positions.len(), 2);
    assert_eq!(frames_of(&time.positions), ["89501538459", "89501538460"]);
    let last = &time.positions[1];
    assert_eq!(last.coordinate.fraction.numerator, "22152");
    assert_eq!(last.coordinate.fraction.denominator, "22153");
    // The bin above the last tick, up to the endpoint, is legal and empty.
    assert!(
        window_of(&window_text(
            &TF,
            89_501_538_461,
            89_501_538_462,
            &[22_153],
            "time"
        ))
        .positions
        .is_empty()
    );
    let nearest = window_of(&window_text(
        &TF,
        89_501_538_460,
        89_501_538_463,
        &[22_153],
        "nearest-frame",
    ));
    assert_eq!(
        nearest
            .positions
            .iter()
            .map(|p| p.nearest_frame.clone().expect("nearest frame"))
            .collect::<Vec<_>>(),
        ["89501538460", "89501538461"]
    );
    assert!(
        window_of(&window_text(
            &TF,
            89_501_538_462,
            89_501_538_463,
            &[22_153],
            "nearest-frame"
        ))
        .positions
        .is_empty()
    );
}

#[test]
fn window_a_request_beyond_the_endpoint_is_refused_whatever_the_divisions_and_sizes() {
    let l = endpoint(&TA, false);
    // The endpoint check depends on the frames and the rule only: with no
    // divisions, or with a window far over the cap, the same error.
    for divisions in [&[][..], &[24_000][..], &[1, 2, 3, 4, 5, 6][..]] {
        let error = refused(&window_text(&TA, 0, l + 1, divisions, "time"));
        assert_eq!(
            brief(&error),
            "limit-exceeded window.endFrameExclusive bar-number"
        );
    }
}

// ---------------------------------------------------------------------------
// BL1 to BL4: whole-frame windows against an exact musical cut
// ---------------------------------------------------------------------------

#[test]
fn window_bl1_bl2_sample_bins_around_the_bar_line_by_nearest_frame_and_by_time() {
    let bins = |first: i128, assign: &str| {
        window_of(&window_text(&TB, first, first + 4, &[20_000], assign)).positions
    };
    let is_bar_line = |position: &Position| {
        (
            position.coordinate.bar,
            position.coordinate.span,
            position.coordinate.fraction.numerator.as_str(),
        ) == (2, 1, "0")
    };
    // nearest-frame: the downbeat (82,687.5, nearest frame 82,688) is in the second bin.
    let (first, second) = (bins(82_684, "nearest-frame"), bins(82_688, "nearest-frame"));
    assert_eq!((first.len(), second.len()), (3, 4));
    assert!(!first.iter().any(is_bar_line));
    assert!(is_bar_line(&second[0]));
    assert_eq!(second[0].nearest_frame.as_deref(), Some("82688"));
    assert_eq!(
        second
            .iter()
            .map(|p| p.nearest_frame.clone().expect("nearest"))
            .collect::<Vec<_>>(),
        ["82688", "82689", "82690", "82691"]
    );
    // time: the downbeat's floor frame is 82,687, so it is in the first bin.
    let (first, second) = (bins(82_684, "time"), bins(82_688, "time"));
    assert_eq!((first.len(), second.len()), (4, 4));
    assert!(is_bar_line(&first[3]));
    assert!(!second.iter().any(is_bar_line));
    // Each tick is in exactly one bin under either assignment.
    for assign in ["time", "nearest-frame"] {
        let whole = window_of(&window_text(&TB, 82_684, 82_692, &[20_000], assign)).positions;
        let pieces: Vec<Position> = bins(82_684, assign)
            .into_iter()
            .chain(bins(82_688, assign))
            .collect();
        assert_eq!(whole, pieces, "{assign}");
    }
}

#[test]
fn window_bl3_bl4_a_covering_window_filtered_on_exact_time_is_the_exact_section() {
    let bar = rat(165_375, 2);
    let exact =
        |positions: &[Position], lo: &num_rational::BigRational, hi: &num_rational::BigRational| {
            positions
                .iter()
                .filter(|p| *lo <= time_of(p) && time_of(p) < *hi)
                .count()
        };
    // Bar 1 is [0, 82,687.5): the covering window [0, 82,688) returns 17 positions.
    let covering = window_of(&window_text(&TB, 0, 82_688, &[4], "time")).positions;
    assert_eq!(covering.len(), 17);
    let last = covering.last().expect("a position");
    assert_eq!((last.coordinate.bar, last.coordinate.span), (2, 1));
    assert_eq!(last.time.frame, "82687");
    assert_eq!(exact(&covering, &int(0), &bar), 16);
    // Bar 2 is [82,687.5, 165,375): [82,687, 165,375) returns 16, and the filter drops none.
    let covering = window_of(&window_text(&TB, 82_687, 165_375, &[4], "time")).positions;
    assert_eq!(covering.len(), 16);
    assert_eq!(
        (covering[0].coordinate.bar, covering[0].coordinate.span),
        (2, 1)
    );
    assert_eq!(exact(&covering, &bar, &int(165_375)), 16);
    // The count of the covering window of bar 1 is 17, the slack tick lies in the
    // one-frame window [82,687, 82,688).
    assert_eq!(
        count_of(&count_text(&TB, 0, 82_688, &[4], "time")).count,
        "17"
    );
    assert_eq!(
        window_of(&window_text(&TB, 82_687, 82_688, &[4], "time"))
            .positions
            .len(),
        1
    );
}

#[test]
fn window_property_the_covering_window_filtered_by_exact_time_equals_the_exact_selection() {
    let mut random = Lcg(0x5EC7_10F5);
    for (tl, divisions) in [
        (&TB, &[4_u64, 7][..]),
        (&TC, &[3, 5][..]),
        (&TF, &[2, 9][..]),
        (&TA, &[5, 6][..]),
    ] {
        for case in 0..6 {
            // A cut between two random exact times a few bars into the timeline.
            let start_bar = i128::from(random.below(4_000));
            let a = tl.bar() * int(start_bar) + rat(i128::from(random.below(100_000)), 997);
            let b = a.clone() + rat(i128::from(random.below(2_000_000)), 97);
            let covering_first = support::floor_of(&a);
            let covering_end = support::ceil_of(&b);
            let result = window_of(&window_text(
                tl,
                covering_first,
                covering_end,
                divisions,
                "time",
            ));
            let filtered: Vec<&Position> = result
                .positions
                .iter()
                .filter(|p| a <= time_of(p) && time_of(p) < b)
                .collect();
            let exact = brute_ticks(tl, divisions, &a, &b);
            assert_eq!(
                filtered.len(),
                exact.len(),
                "{} case {case}: the exact section",
                tl.name
            );
            for (position, tick) in filtered.iter().zip(&exact) {
                assert!(support::same_tick(tl, position, tick), "{} {case}", tl.name);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Two ticks in one sample, the origin, empty windows
// ---------------------------------------------------------------------------

#[test]
fn window_two_distinct_ticks_in_one_sample_are_two_positions() {
    let result = window_of(&window_text(&TA, 1, 2, &[24_000, 23_999], "time"));
    assert_eq!(result.positions.len(), 2);
    assert!(result.positions.iter().all(|p| p.time.frame == "1"));
    assert_eq!(result.positions[0].divisions, [24_000]);
    assert_eq!(result.positions[0].time.remainder.numerator, "0");
    assert_eq!(result.positions[1].divisions, [23_999]);
    assert_eq!(result.positions[1].time.remainder.denominator, "23999");
    assert_eq!(result.positions[1].frames, ["1", "2"]);
}

#[test]
fn window_the_origin_is_covered_by_a_window_starting_at_zero_under_both_assignments() {
    let nearest = window_of(&window_text(&TA, 0, 24_000, &[1], "nearest-frame"));
    assert_eq!(frames_of(&nearest.positions), ["0"]);
    assert_eq!(nearest.positions[0].nearest_frame.as_deref(), Some("0"));
    // [1, 24,001) by time: the origin tick is before the window, 24,000 is inside.
    let time = window_of(&window_text(&TA, 1, 24_001, &[1], "time"));
    assert_eq!(frames_of(&time.positions), ["24000"]);
}

#[test]
fn window_an_empty_window_no_divisions_and_no_available_division_hold_nothing() {
    let empty = window_of(&window_text(&TA, 5_000, 5_000, &[1], "time"));
    assert!(empty.positions.is_empty() && empty.unavailable_spans.is_empty());
    assert_eq!(empty.window.frame_count, "0");
    let none = window_of(&window_text(&TA, 0, 96_000, &[], "time"));
    assert!(none.positions.is_empty() && none.unavailable_spans.is_empty());
    // 24,001 is finer than a frame in every span of TA.
    let unavailable = window_of(&window_text(&TA, 0, 96_000, &[24_001], "time"));
    assert!(unavailable.positions.is_empty());
    assert_eq!(unavailable.unavailable_spans.len(), 4);
}

#[test]
fn window_one_bar_of_5_and_6_holds_40_positions_in_the_grids_order() {
    let result = window_of(&window_text(&TA, 384_000, 480_000, &[5, 6], "time"));
    assert_eq!(result.positions.len(), 40);
    let first = &result.positions[0];
    assert_eq!(
        (first.coordinate.bar, first.time.frame.as_str()),
        (5, "384000")
    );
    assert_eq!(first.divisions, [5, 6]);
    let last = &result.positions[39];
    assert_eq!(last.time.frame, "476000");
}

// ---------------------------------------------------------------------------
// R-1: only the touched unavailable spans
// ---------------------------------------------------------------------------

#[test]
fn window_r1_unavailable_spans_list_only_the_spans_the_window_touches() {
    // TC, division 30,000: unavailable in spans 1 and 2 (24,000 frames), available in span 3.
    let touched = window_of(&window_text(&TC, 47_990, 48_010, &[30_000], "time"));
    let spans: Vec<(u64, u64)> = touched
        .unavailable_spans
        .iter()
        .map(|entry| (entry.division, entry.span))
        .collect();
    // The window touches spans 2 and 3 only: span 1 is not listed.
    assert_eq!(spans, [(30_000, 2)]);
    assert_eq!(touched.unavailable_spans[0].frames_per_step.numerator, "4");
    assert_eq!(
        touched.unavailable_spans[0].frames_per_step.denominator,
        "5"
    );
    assert_eq!(touched.positions.len(), 9);
    assert_eq!(touched.positions[0].time.frame, "48000");
    // A window of a bar or more touches every span number.
    let bar = window_of(&window_text(&TC, 0, 84_000, &[30_000], "time"));
    let spans: Vec<u64> = bar.unavailable_spans.iter().map(|e| e.span).collect();
    assert_eq!(spans, [1, 2]);
    // An empty window touches none.
    let empty = window_of(&window_text(&TC, 5, 5, &[30_000], "time"));
    assert!(empty.unavailable_spans.is_empty());
    // The count follows the same rule.
    let count = count_of(&count_text(&TC, 47_990, 48_010, &[30_000], "time"));
    assert_eq!(count.count, "9");
    assert_eq!(
        count
            .unavailable_spans
            .iter()
            .map(|e| e.span)
            .collect::<Vec<_>>(),
        [2]
    );
}

#[test]
fn window_r1_a_window_inside_one_span_lists_only_that_span_and_keeps_the_grids_order() {
    // TC, divisions 30,000 and 25,000: both unavailable in spans 1 and 2 only.
    let inside = window_of(&window_text(&TC, 100, 200, &[30_000, 25_000], "time"));
    let listed: Vec<(u64, u64)> = inside
        .unavailable_spans
        .iter()
        .map(|e| (e.division, e.span))
        .collect();
    assert_eq!(listed, [(25_000, 1), (30_000, 1)], "by division, then span");
    let across = window_of(&window_text(&TC, 23_000, 25_000, &[30_000, 25_000], "time"));
    let listed: Vec<(u64, u64)> = across
        .unavailable_spans
        .iter()
        .map(|e| (e.division, e.span))
        .collect();
    assert_eq!(listed, [(25_000, 1), (25_000, 2), (30_000, 1), (30_000, 2)]);
}

// ---------------------------------------------------------------------------
// Agreement with the grid and with the brute force
// ---------------------------------------------------------------------------

#[test]
fn window_every_position_is_the_grids_position_at_the_same_coordinate() {
    // The grid of bars 2 to 5 of TB (divisions 4, 7), with the nearest frame; the
    // window [100,000, 400,000) lies inside those bars.
    let grid = format!(
        r#"{{"version":"0.4",{},"startBar":2,"barCount":4,"divisions":[4,7],"frameRounding":"nearest"}}"#,
        TB.json
    );
    let Ok(Answer::Grid(grid)) = answer_any_encoded(grid.as_bytes()) else {
        panic!("the grid request is valid");
    };
    let result = window_of(&window_request(
        &TB,
        "window",
        "100000",
        "400000",
        &[4, 7],
        Some("time"),
        true,
    ));
    assert!(!result.positions.is_empty());
    for position in &result.positions {
        let same = grid
            .positions
            .iter()
            .find(|candidate| candidate.coordinate == position.coordinate)
            .expect("the grid has the coordinate");
        assert_eq!(same, position);
    }
}

#[test]
fn window_property_membership_is_the_brute_force_under_both_assignments() {
    let mut random = Lcg(0x57_1D_0F_E5);
    let timelines: [(&Tl, &[u64]); 4] = [
        (&TA, &[5, 6, 7]),
        (&TB, &[3, 4, 9]),
        (&TC, &[2, 3, 5, 8]),
        (&TF, &[1, 4, 6]),
    ];
    for (tl, divisions) in timelines {
        for case in 0..10 {
            // A window anywhere in the first 3,000 bars, from a few frames to a few bars.
            let first = i128::from(random.below(250_000_000));
            let length = i128::from(random.below(300_000));
            let end = first + length;
            for (assign, nearest) in [("time", false), ("nearest-frame", true)] {
                let result = window_of(&window_text(tl, first, end, divisions, assign));
                let ticks = brute_window(tl, divisions, first, end, nearest);
                assert_positions_are(
                    tl,
                    &result.positions,
                    &ticks,
                    &format!("{} {assign} case {case} [{first}, {end})", tl.name),
                );
            }
        }
    }
}

#[test]
fn window_property_adjacent_windows_tile_under_both_assignments_including_at_the_endpoint() {
    let mut random = Lcg(0x71_11_E5);
    for (tl, divisions) in [(&TA, &[5_u64, 6][..]), (&TF, &[3, 7][..]), (&TB, &[4][..])] {
        for (assign, nearest) in [("time", false), ("nearest-frame", true)] {
            // A random partition of a stretch of the timeline into adjacent windows,
            // once in the middle and once ending at the endpoint.
            let end_of_stretch = endpoint(tl, nearest);
            for stretch_end in [
                300_000_i128 + i128::from(random.below(50_000)),
                end_of_stretch,
            ] {
                let start = stretch_end - 200_000;
                let mut cuts = vec![start];
                let mut at = start;
                while at < stretch_end {
                    at = (at + 1 + i128::from(random.below(40_000))).min(stretch_end);
                    cuts.push(at);
                }
                let mut joined: Vec<Position> = Vec::new();
                for pair in cuts.windows(2) {
                    joined.extend(
                        window_of(&window_text(tl, pair[0], pair[1], divisions, assign)).positions,
                    );
                }
                let whole = window_of(&window_text(tl, start, stretch_end, divisions, assign));
                assert_eq!(
                    joined, whole.positions,
                    "{} {assign} to {stretch_end}: no tick lost or repeated",
                    tl.name
                );
                let ticks = brute_window(tl, divisions, start, stretch_end, nearest);
                assert_eq!(whole.positions.len(), ticks.len());
            }
        }
    }
}

#[test]
fn window_membership_is_decided_on_the_exact_time_never_on_a_rounded_frame() {
    // TB bar 2 is at 82,687.5: with a whole-frame bound at 82,688, `time` puts
    // the tick below it and `nearest-frame` above it, and `interval` says why.
    let (lo, hi) = interval(82_688, 83_200, true);
    assert_eq!((lo, hi), (rat(165_375, 2), rat(166_399, 2)));
    let (lo, hi) = interval(82_688, 83_200, false);
    assert_eq!((lo, hi), (int(82_688), int(83_200)));
}

// ---------------------------------------------------------------------------
// The check order and the version gate
// ---------------------------------------------------------------------------

#[test]
fn window_the_value_checks_run_in_the_field_tables_order_before_the_derived_ones() {
    let l = endpoint(&TA, false);
    // The window's order is checked before the divisions and the assignment.
    let error = refused(&window_request(
        &TA,
        "window",
        "10",
        "5",
        &[0],
        Some("floor"),
        false,
    ));
    assert_eq!(
        brief(&error),
        "invalid-field window.endFrameExclusive allowed-range"
    );
    // A bad division is found before the endpoint, which is a derived value.
    let error = refused(&window_request(
        &TA,
        "window",
        "0",
        &(l + 1).to_string(),
        &[0],
        None,
        false,
    ));
    assert_eq!(
        brief(&error),
        "invalid-field divisions[0] positive-whole-number"
    );
    // A bad assignment is found before the endpoint too.
    let error = refused(&window_request(
        &TA,
        "window",
        "0",
        &(l + 1).to_string(),
        &[1],
        Some("floor"),
        false,
    ));
    assert_eq!(brief(&error), "invalid-field assign allowed-value");
    assert_eq!(
        error.message,
        "Assign must be one of time or nearest-frame."
    );
    // The endpoint is found before the size of the window.
    let error = refused(&window_text(
        &TA,
        0,
        l + 1,
        &[1, 2, 3, 4, 5, 6, 7, 8],
        "time",
    ));
    assert_eq!(
        brief(&error),
        "limit-exceeded window.endFrameExclusive bar-number"
    );
    // A frame beyond 2^127 - 1 is unrepresentable at its own path.
    let beyond = "170141183460469231731687303715884105728";
    let error = refused(&window_request(
        &TA,
        "window",
        beyond,
        beyond,
        &[1],
        None,
        false,
    ));
    assert_eq!(
        brief(&error),
        "unrepresentable-value window.firstFrame exact-value-bound"
    );
    let error = refused(&window_request(
        &TA,
        "window",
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
}

#[test]
fn window_exists_from_0_4_only() {
    let at = |version: &str| {
        window_text(&TA, 0, 10, &[1], "time").replacen("\"0.4\"", &format!("\"{version}\""), 1)
    };
    let error = refused(&at("0.3"));
    assert_eq!(brief(&error), "invalid-field operation allowed-value");
    assert_eq!(error.version, "0.3");
    assert_eq!(
        error.message,
        "Operation must be one of grid, resolve, reexpress, locate or offset."
    );
    let error = refused(&at("0.2"));
    assert_eq!(error.version, "0.2");
    assert_eq!(
        error.message,
        "Operation must be one of grid, resolve or reexpress."
    );
    assert_eq!(error.code, ErrorCode::InvalidField);
    let error = refused(&at("0.1"));
    assert_eq!(brief(&error), "invalid-field operation unknown-field");
}

// ---------------------------------------------------------------------------
// The typed entry
// ---------------------------------------------------------------------------

fn typed_ta(
    first: i128,
    end: i128,
    divisions: Vec<u64>,
    assign: timetravel_contract::Assign,
) -> TypedWindowRequest {
    TypedWindowRequest {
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
        window: TypedWindow {
            first_frame: first,
            end_frame_exclusive: end,
        },
        divisions,
        assign,
        frame_rounding: FrameRounding::Off,
    }
}

#[test]
fn window_the_typed_entry_answers_what_the_decoded_one_answers() {
    use timetravel_contract::Assign;
    let typed = answer_window_typed(&typed_ta(3_600, 6_000, vec![5, 6], Assign::Time))
        .expect("a valid request");
    assert_eq!(
        typed,
        window_of(&window_text(&TA, 3_600, 6_000, &[5, 6], "time"))
    );
    // The same refusals, from the same code.
    let mut request = typed_ta(96_959_999_998, 96_960_000_001, vec![24_000], Assign::Time);
    let error = answer_window_typed(&request).expect_err("beyond the endpoint");
    assert_eq!(
        brief(&error),
        "limit-exceeded window.endFrameExclusive bar-number"
    );
    request.assign = Assign::NearestFrame;
    assert!(
        answer_window_typed(&request).is_ok(),
        "nearest-frame reaches one frame further"
    );
    request.version = "0.3".to_owned();
    let error = answer_window_typed(&request).expect_err("not in 0.3");
    assert_eq!(brief(&error), "invalid-field operation allowed-value");
    request.version = "0.9".to_owned();
    assert_eq!(
        answer_window_typed(&request).expect_err("unsupported").code,
        ErrorCode::UnsupportedVersion
    );
}
