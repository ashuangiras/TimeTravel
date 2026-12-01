//! `DisplayedGrid` and the fixed `Row` set (BR7.5, ENT Row, DisplayedGrid).

mod common;

use common::{load, one_bar_grid, two_bar_grid};
use timetravel_viewer_core::{DisplayedGrid, ROW_DIVISIONS, Ratio, rows};

fn frames(grid: &DisplayedGrid, row: usize) -> Vec<i128> {
    grid.row_ticks(row)
        .iter()
        .map(|&index| grid.ticks()[index].time().floor())
        .collect()
}

#[test]
fn grid_the_row_set_is_fixed_at_divisions_two_to_six_with_their_labels() {
    assert_eq!(ROW_DIVISIONS, [2, 3, 4, 5, 6]);
    let labels: Vec<_> = rows().iter().map(|row| row.label.clone()).collect();
    assert_eq!(
        labels,
        ["1/2 beat", "1/3 beat", "1/4 beat", "1/5 beat", "1/6 beat"]
    );
    assert_eq!(
        rows().iter().map(|row| row.division).collect::<Vec<_>>(),
        ROW_DIVISIONS
    );
}

#[test]
fn grid_reads_the_range_and_the_ruler_from_the_result() {
    let grid = two_bar_grid();
    assert_eq!(*grid.origin(), Ratio::from_int(0));
    assert_eq!(*grid.range_length(), Ratio::from_int(192_000));
    assert_eq!(*grid.first_beat_length(), Ratio::from_int(24_000));
    let ruler = grid.ruler();
    assert_eq!(ruler.len(), 2, "two bars");
    assert_eq!(ruler[0].beats.len(), 4, "four beats a bar");
    assert_eq!(ruler[1].start, Ratio::from_int(96_000));
    assert_eq!(ruler[1].beats[1].start, Ratio::from_int(120_000));
    assert_eq!(grid.request().bar_count.to_string(), "2");
}

#[test]
fn grid_a_shared_position_is_one_tick_reached_by_every_row_that_has_it() {
    let grid = two_bar_grid();
    let at_12000: Vec<_> = grid
        .ticks()
        .iter()
        .filter(|tick| *tick.time() == Ratio::from_int(12_000))
        .collect();
    assert_eq!(at_12000.len(), 1, "one tick however many rows reach it");
    assert_eq!(at_12000[0].divisions(), [2, 4, 6]);
    // Rows 1/2, 1/4 and 1/6 hold it; 1/3 and 1/5 do not.
    for (row, expected) in [(0, true), (1, false), (2, true), (3, false), (4, true)] {
        assert_eq!(frames(&grid, row).contains(&12_000), expected, "row {row}");
    }
}

#[test]
fn grid_each_row_lists_its_own_ticks_ascending_and_unique() {
    let grid = two_bar_grid();
    let first_beat = |row: usize| -> Vec<i128> {
        frames(&grid, row)
            .into_iter()
            .filter(|&frame| frame < 24_000)
            .collect()
    };
    assert_eq!(first_beat(0), [0, 12_000]);
    assert_eq!(first_beat(1), [0, 8_000, 16_000]);
    assert_eq!(first_beat(3), [0, 4_800, 9_600, 14_400, 19_200]);
    assert_eq!(first_beat(4), [0, 4_000, 8_000, 12_000, 16_000, 20_000]);
    for row in 0..5 {
        let all = frames(&grid, row);
        assert!(all.windows(2).all(|pair| pair[0] < pair[1]), "row {row}");
    }
}

#[test]
fn grid_every_beat_start_is_reached_by_all_five_rows() {
    let grid = two_bar_grid();
    let beat_start = grid
        .ticks()
        .iter()
        .find(|tick| *tick.time() == Ratio::from_int(24_000))
        .expect("the second beat starts at 24,000");
    assert_eq!(beat_start.divisions(), [2, 3, 4, 5, 6]);
}

#[test]
fn grid_a_tick_between_two_frames_keeps_its_exact_time() {
    let (request, mut result, _) = load("one-bar-divisions-5-6");
    let position = &mut result.positions[1];
    position.time.frame = "3428".to_owned();
    position.time.remainder.numerator = "4".to_owned();
    position.time.remainder.denominator = "7".to_owned();
    let grid = DisplayedGrid::new(result, request).expect("readable");
    assert_eq!(
        *grid.ticks()[1].time(),
        Ratio::new(24_000, 7).expect("24000/7")
    );
}

#[test]
fn grid_a_result_that_cannot_be_read_is_an_error_not_a_panic() {
    let (request, result, _) = load("one-bar-divisions-5-6");

    let mut bad_frame = result.clone();
    bad_frame.positions[0].time.frame = "not a number".to_owned();
    assert!(DisplayedGrid::new(bad_frame, request.clone()).is_err());

    let mut zero_denominator = result.clone();
    zero_denominator.positions[0].time.remainder.denominator = "0".to_owned();
    assert!(DisplayedGrid::new(zero_denominator, request.clone()).is_err());

    let mut no_bars = result.clone();
    no_bars.bars.clear();
    assert!(DisplayedGrid::new(no_bars, request.clone()).is_err());

    let mut too_big = result;
    too_big.range.frame_count = "340282366920938463463374607431768211456".to_owned();
    assert!(DisplayedGrid::new(too_big, request).is_err());
}

#[test]
fn grid_the_one_bar_result_has_the_5_and_6_rows_only() {
    let grid = one_bar_grid();
    assert!(frames(&grid, 0).is_empty(), "no 1/2 ticks were requested");
    assert_eq!(
        frames(&grid, 3),
        [
            0, 4_800, 9_600, 14_400, 19_200, 24_000, 28_800, 33_600, 38_400, 43_200, 48_000,
            52_800, 57_600, 62_400, 67_200, 72_000, 76_800, 81_600, 86_400, 91_200
        ]
    );
}
