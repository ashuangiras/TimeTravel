//! The estimate, the fitting of rows into a request and the range extent (FD
//! "Estimate", W1, W3, W8; NFR2.1, NFR10.6, NFR10.7). Written before the
//! behaviour: against the stub these fail.

mod common;

use std::collections::BTreeSet;
use std::sync::OnceLock;

use common::{frac, frames};
use timetravel_contract::{BoundaryPoint, Outcome, decode_outcome, decode_request};
use timetravel_viewer_core::{
    BUDGET, LeftOut, OverBudgetKind, Ratio, bar_base_cost, bar_cost, bar_of, estimate, fit_rows,
    range_extent, row_cost, window_width,
};

const FIVE_ROWS: [u64; 5] = [2, 3, 4, 5, 6];

#[test]
fn estimate_is_bars_times_groups_times_one_plus_the_sum_of_divisions() {
    // Scenario 1: 2 bars, 4 groups, rows 2 to 6: 2 x 4 x (1 + 20).
    assert_eq!(estimate(4, 2, &FIVE_ROWS), Some(168));
    // Scenario 2: the first window of a 1,000-bar range is 119 bars.
    assert_eq!(estimate(4, 119, &FIVE_ROWS), Some(9_996));
    // Scenario 28: 7/8 grouped 2+2+3, one bar of a 1,000 row.
    assert_eq!(estimate(3, 1, &[1_000]), Some(3_003));
    // No rows: only the bar and beat positions every request carries.
    assert_eq!(estimate(4, 2, &[]), Some(8));
    assert_eq!(estimate(4, 0, &FIVE_ROWS), Some(0));
}

#[test]
fn estimate_reports_overflow_instead_of_wrapping() {
    assert_eq!(estimate(u64::MAX, 2, &FIVE_ROWS), None);
    assert_eq!(row_cost(u64::MAX, 2), None);
    assert_eq!(bar_cost(4, &[u64::MAX, u64::MAX]), None);
}

#[test]
fn the_costs_of_one_bar_are_base_plus_the_rows() {
    assert_eq!(bar_base_cost(4), 4);
    assert_eq!(bar_base_cost(3), 3);
    assert_eq!(row_cost(4, 24_000), Some(96_000));
    assert_eq!(row_cost(3, 1_000), Some(3_000));
    assert_eq!(bar_cost(4, &FIVE_ROWS), Some(84));
    assert_eq!(bar_cost(4, &[24_000]), Some(96_004));
    assert_eq!(bar_cost(4, &[]), Some(4));
}

#[test]
fn the_window_width_is_the_budget_divided_by_the_cost_of_one_bar() {
    assert_eq!(BUDGET, 10_000);
    assert_eq!(window_width(4, &FIVE_ROWS), 119, "scenarios 2 and 3");
    assert_eq!(window_width(4, &[2_490]), 1, "9,964 a bar: one bar");
    assert_eq!(window_width(4, &[]), 2_500, "the ruler alone");
    assert_eq!(window_width(3, &[1_000]), 3, "3,003 a bar");
    // A bar that does not fit still gets one bar: never a width of zero.
    assert_eq!(window_width(4, &[24_000]), 1);
}

#[test]
fn w3_scenario_4_a_row_too_big_on_its_own_is_left_out_with_its_estimate() {
    let fit = fit_rows(4, &[2, 3, 4, 5, 6, 24_000]);
    assert_eq!(fit.fitted, FIVE_ROWS);
    assert_eq!(
        fit.left_out,
        [LeftOut {
            division: 24_000,
            kind: OverBudgetKind::TooBigOnItsOwn,
            ticks_per_bar: 96_004,
        }]
    );
}

#[test]
fn w3_scenario_5_a_row_that_fits_alone_but_not_with_the_others_is_left_out_for_now() {
    let fit = fit_rows(4, &[2, 3, 4, 5, 6, 2_490]);
    assert_eq!(fit.fitted, FIVE_ROWS);
    assert_eq!(
        fit.left_out,
        [LeftOut {
            division: 2_490,
            kind: OverBudgetKind::LeftOutForNow,
            ticks_per_bar: 10_044,
        }],
        "4 x (1 + 20 + 2,490)"
    );
    // Alone it fits: 4 x (1 + 2,490) = 9,964.
    assert_eq!(bar_cost(4, &[2_490]), Some(9_964));
    // Removing 1/6 leaves 10,020: still over.
    let fit = fit_rows(4, &[2, 3, 4, 5, 2_490]);
    assert_eq!(fit.fitted, [2, 3, 4, 5]);
    assert_eq!(fit.left_out.len(), 1);
    assert_eq!(fit.left_out[0].ticks_per_bar, 10_020);
    // Removing 1/5 and 1/6 leaves exactly 10,000: it loads.
    let fit = fit_rows(4, &[2, 3, 4, 2_490]);
    assert_eq!(fit.fitted, [2, 3, 4, 2_490]);
    assert!(fit.left_out.is_empty());
}

#[test]
fn w3_takes_rows_in_ascending_division_whatever_the_order_given() {
    let fit = fit_rows(4, &[6, 2, 5, 3, 4]);
    assert_eq!(fit.fitted, FIVE_ROWS);
    assert!(fit.left_out.is_empty());
}

#[test]
fn w3_the_two_over_budget_kinds_come_out_in_one_list_in_ascending_order() {
    let fit = fit_rows(4, &[24_000, 2_490, 2, 3, 4, 5, 6]);
    assert_eq!(fit.fitted, FIVE_ROWS);
    let kinds: Vec<_> = fit
        .left_out
        .iter()
        .map(|row| (row.division, row.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (2_490, OverBudgetKind::LeftOutForNow),
            (24_000, OverBudgetKind::TooBigOnItsOwn)
        ]
    );
}

#[test]
fn w3_the_48_khz_regression_a_division_of_24_001_is_too_big_on_its_own() {
    // Scenario 28e: a beat is 24,000 frames, so every step is under one frame.
    let fit = fit_rows(4, &[24_001]);
    assert!(fit.fitted.is_empty());
    assert_eq!(fit.left_out.len(), 1);
    assert_eq!(fit.left_out[0].kind, OverBudgetKind::TooBigOnItsOwn);
    assert_eq!(fit.left_out[0].ticks_per_bar, 96_008, "4 + 4 x 24,001");
}

#[test]
fn range_extent_is_the_bar_count_times_the_exact_bar_length() {
    assert_eq!(range_extent(&frames(96_000), 10), Some(frames(960_000)));
    // A bar of 82,687.5 frames (128 BPM at 44.1 kHz): three bars are exact.
    assert_eq!(
        range_extent(&frac(165_375, 2), 3),
        Some(frac(496_125, 2)),
        "no rounding"
    );
    assert_eq!(range_extent(&Ratio::from_int(i128::MAX), 2), None);
}

#[test]
fn bar_numbers_come_from_the_exact_offset_and_the_bar_length() {
    let length = frames(96_000);
    assert_eq!(bar_of(1, &frames(0), &length), Some(1));
    assert_eq!(bar_of(1, &frames(95_999), &length), Some(1));
    assert_eq!(bar_of(1, &frames(96_000), &length), Some(2));
    assert_eq!(bar_of(1, &frac(191_999_999, 1_000), &length), Some(2));
    // Scenario 18: the last bar of a range starting at bar 999,901.
    assert_eq!(
        bar_of(999_901, &frames(99 * 96_000 + 5), &length),
        Some(1_000_000)
    );
    assert_eq!(bar_of(1, &frames(-1), &length), None, "before the range");
}

// ---- the 821-request matrix: the estimate is an upper bound ---------------------

struct Case {
    line: usize,
    groups: u64,
    bar_count: u64,
    divisions: Vec<u64>,
    positions: usize,
    bars: usize,
    bar_length: Ratio,
    first_start: Ratio,
    last_end: Ratio,
    every_bar_has_the_same_length: bool,
}

fn point(point: &BoundaryPoint) -> Ratio {
    Ratio::parse(&point.frame, "1")
        .and_then(|whole| {
            let remainder = Ratio::parse(&point.remainder.numerator, &point.remainder.denominator)?;
            whole.checked_add(&remainder)
        })
        .expect("an exact point")
}

/// Every request of the committed matrix, answered once by the real engine
/// through the bridge's text entry. The three deliberately refused requests are
/// counted, not returned.
fn matrix() -> &'static (Vec<Case>, usize) {
    static MATRIX: OnceLock<(Vec<Case>, usize)> = OnceLock::new();
    MATRIX.get_or_init(|| {
        let path = format!(
            "{}/../../fixtures/matrix/requests.jsonl",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(path).expect("the matrix file");
        let (mut cases, mut refused) = (Vec::new(), 0);
        for (index, line) in text.lines().enumerate() {
            let request = decode_request(line.as_bytes()).expect("a matrix request decodes");
            let outcome =
                decode_outcome(&timetravel_bridge::handle_request(line)).expect("outcome");
            let Outcome::GridResult(result) = outcome else {
                refused += 1;
                continue;
            };
            let lengths: Vec<Ratio> = result
                .bars
                .iter()
                .map(|bar| {
                    point(&bar.end)
                        .checked_sub(&point(&bar.start))
                        .expect("a bar length")
                })
                .collect();
            let divisions: BTreeSet<u64> = request
                .divisions
                .iter()
                .map(|value| value.to_u64().expect("a small division"))
                .collect();
            cases.push(Case {
                line: index + 1,
                groups: request.beat_grouping.len() as u64,
                bar_count: request.bar_count.to_u64().expect("a bar count"),
                divisions: divisions.into_iter().collect(),
                positions: result.positions.len(),
                bars: result.bars.len(),
                bar_length: lengths.first().expect("a bar").clone(),
                first_start: point(&result.bars.first().expect("a bar").start),
                last_end: point(&result.bars.last().expect("a bar").end),
                every_bar_has_the_same_length: lengths.windows(2).all(|pair| pair[0] == pair[1]),
            });
        }
        (cases, refused)
    })
}

#[test]
fn the_estimate_is_never_below_the_engines_position_count_for_the_matrix() {
    let (cases, refused) = matrix();
    assert_eq!(*refused, 3, "the three deliberately refused requests");
    assert_eq!(cases.len(), 818);
    let below: Vec<_> = cases
        .iter()
        .filter(|case| {
            estimate(case.groups, case.bar_count, &case.divisions)
                .is_none_or(|bound| bound < case.positions as u64)
        })
        .map(|case| case.line)
        .collect();
    assert!(
        below.is_empty(),
        "the estimate is below the engine's count on lines {below:?} (widen the estimate, never the budget)"
    );
}

#[test]
fn the_range_extent_equals_the_engines_own_for_the_matrix() {
    let (cases, _) = matrix();
    let wrong: Vec<_> = cases
        .iter()
        .filter(|case| {
            let own = case.last_end.checked_sub(&case.first_start);
            !case.every_bar_has_the_same_length
                || case.bars as u64 != case.bar_count
                || range_extent(&case.bar_length, case.bar_count) != own
        })
        .map(|case| case.line)
        .collect();
    assert!(
        wrong.is_empty(),
        "B x L differs from the engine's range on lines {wrong:?}"
    );
}
