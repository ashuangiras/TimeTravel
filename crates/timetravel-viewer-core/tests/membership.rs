//! Membership evidence for the selected position: statuses from the engine's
//! lists only, stamped with the row-set number (FD R4, R4a, W4; ADR-006;
//! scenarios 8, 8b to 8e). Written before the behaviour: against the stub these
//! fail.

mod common;

use MembershipState::{DoesNotReach, Reaches, Unverified};
use common::{Setup, frac, frames, window};
use timetravel_viewer_core::{Members, MembershipState, PositionKey, Ratio, Tile, state_from_tile};

const FIVE: [u64; 5] = [2, 3, 4, 5, 6];

/// The identity of the tick at an exact time (the first one found).
fn key_at_time(tile: &Tile, time: &Ratio) -> PositionKey {
    tile.ticks()
        .iter()
        .find(|tick| tick.time() == time)
        .unwrap_or_else(|| panic!("no tick at {time}"))
        .key()
        .clone()
}

/// The identity of the tick at a whole frame.
fn key_at(tile: &Tile, frame: i128) -> PositionKey {
    key_at_time(tile, &frames(frame))
}

fn selected_12000() -> (Tile, PositionKey, Members) {
    let tile = Setup::standard().tile(&window(1, 1, &FIVE));
    let key = key_at(&tile, 12_000);
    let mut members = Members::new();
    members.select(Some(key.clone()));
    (tile, key, members)
}

#[test]
fn scenario_8_the_state_of_a_row_comes_from_the_engines_list_at_the_position() {
    let tile = Setup::standard().tile(&window(1, 1, &FIVE));
    let key = key_at(&tile, 12_000);
    // The engine lists divisions 2, 4 and 6 at frame 12,000.
    for division in [2, 4, 6] {
        assert_eq!(
            state_from_tile(&tile, &key, division),
            Reaches,
            "1/{division}"
        );
    }
    for division in [3, 5] {
        assert_eq!(
            state_from_tile(&tile, &key, division),
            DoesNotReach,
            "1/{division}"
        );
    }
    // A row the tile does not hold is not judged.
    assert_eq!(state_from_tile(&tile, &key, 7), Unverified);
}

#[test]
fn a_division_unavailable_in_the_beat_group_does_not_reach_the_position() {
    // 7/8 grouped 2+2+3 at 1,500 Hz: 1/1,000 is unavailable in groups 1 and 2.
    let tile = Setup::seven_eight().tile(&window(1, 1, &[2, 1_000]));
    let in_group_1 = key_at(&tile, 0);
    assert_eq!(state_from_tile(&tile, &in_group_1, 2), Reaches);
    assert_eq!(
        state_from_tile(&tile, &in_group_1, 1_000),
        DoesNotReach,
        "the engine's list leaves 1/1,000 out in group 1"
    );
    let start_of_group_3 = key_at(&tile, 1_500);
    assert_eq!(state_from_tile(&tile, &start_of_group_3, 2), Reaches);
    assert_eq!(state_from_tile(&tile, &start_of_group_3, 1_000), Reaches);
    let inside_group_3 = key_at_time(&tile, &frac(12_009, 8));
    assert_eq!(state_from_tile(&tile, &inside_group_3, 1_000), Reaches);
    assert_eq!(state_from_tile(&tile, &inside_group_3, 2), DoesNotReach);
}

#[test]
fn the_pinned_tile_fills_a_status_for_every_row_it_holds_and_stamps_the_row_set() {
    let (tile, key, mut members) = selected_12000();
    assert_eq!(members.position(), Some(&key));
    assert!(
        members.fill_from_pinned(&tile, &FIVE, 1),
        "statuses changed"
    );
    let found: Vec<_> = FIVE.iter().map(|&row| members.status(row)).collect();
    assert_eq!(
        found,
        [Reaches, DoesNotReach, Reaches, DoesNotReach, Reaches]
    );
    assert!(
        !members.fill_from_pinned(&tile, &FIVE, 1),
        "nothing changed the second time"
    );
    assert_eq!(members.status(7), Unverified, "a row with no evidence");
}

#[test]
fn a_row_added_after_the_pinned_tile_starts_unverified_and_a_removed_rows_status_is_dropped() {
    let (tile, _, mut members) = selected_12000();
    members.fill_from_pinned(&tile, &FIVE, 1);
    assert_eq!(members.status(7), Unverified, "an added row");
    members.drop_row(4);
    assert_eq!(members.status(4), Unverified, "its evidence is gone");
    assert_eq!(members.status(2), Reaches, "the others keep theirs");
    assert_eq!(members.status(3), DoesNotReach);
}

#[test]
fn selecting_a_different_position_or_none_resets_the_statuses() {
    let (tile, key, mut members) = selected_12000();
    members.fill_from_pinned(&tile, &FIVE, 1);
    assert_eq!(members.status(2), Reaches);
    members.select(Some(key.clone()));
    assert_eq!(members.status(2), Reaches, "the same position keeps them");
    let other = key_at(&tile, 4_800);
    members.select(Some(other));
    assert_eq!(members.status(2), Unverified);
    members.fill_from_pinned(&tile, &FIVE, 1);
    members.select(None);
    assert_eq!(members.position(), None);
    assert_eq!(members.status(5), Unverified);
}

#[test]
fn r4a_an_answer_from_an_older_row_set_is_discarded() {
    let (_, _, mut members) = selected_12000();
    assert!(
        !members.record(2_490, Reaches, 3, 4),
        "answered under row set 3, now 4"
    );
    assert_eq!(members.status(2_490), Unverified);
    assert!(members.record(2_490, Reaches, 4, 4));
    assert_eq!(members.status(2_490), Reaches);
    assert!(
        members.record(2_490, DoesNotReach, 4, 4),
        "a later answer replaces it"
    );
    assert_eq!(members.status(2_490), DoesNotReach);
}

#[test]
fn scenario_8_only_rows_that_still_reach_keep_the_selection_and_none_clears_it() {
    let (tile, _, mut members) = selected_12000();
    members.fill_from_pinned(&tile, &FIVE, 1);
    // Remove 1/4: 2 and 6 still reach.
    members.drop_row(4);
    let remaining = [2, 3, 5, 6];
    assert!(members.any_reaches(&remaining));
    assert!(members.unverified_rows(&remaining).is_empty());
    // Remove 2 and 6 too: every remaining row does not reach, so U6 clears it.
    members.drop_row(2);
    members.drop_row(6);
    assert!(!members.any_reaches(&[3, 5]));
    assert!(
        members.unverified_rows(&[3, 5]).is_empty(),
        "complete evidence"
    );
}

#[test]
fn scenario_8c_a_row_too_big_for_any_query_stays_unverified_for_good() {
    let (tile, _, mut members) = selected_12000();
    members.fill_from_pinned(&tile, &FIVE, 1);
    let remaining = [3, 5, 24_000];
    assert!(!members.any_reaches(&remaining));
    assert_eq!(members.unverified_rows(&remaining), [24_000]);
    assert!(
        members.needed_queries(&remaining, 4).is_empty(),
        "24,000 does not fit alone (4 + 4 x 24,000 > 10,000): no query"
    );
}

#[test]
fn scenario_8b_a_row_that_fits_alone_gets_one_membership_query_in_ascending_order() {
    let (tile, _, mut members) = selected_12000();
    members.fill_from_pinned(&tile, &FIVE, 1);
    // 2,490 fits alone: 4 x (1 + 2,490) = 9,964; 2,000 too; 24,000 does not.
    let remaining = [3, 5, 2_490, 24_000, 2_000];
    assert_eq!(members.needed_queries(&remaining, 4), [2_000, 2_490]);
    assert_eq!(members.unverified_rows(&remaining), [2_000, 2_490, 24_000]);
    // The answer lists frame 12,000 for 2,490: it reaches, and the selection stays.
    assert!(members.record(2_490, Reaches, 2, 2));
    assert!(members.any_reaches(&remaining));
    assert_eq!(
        members.needed_queries(&remaining, 4),
        [2_000],
        "answered rows need no query"
    );
}

#[test]
fn scenario_8d_a_failed_query_leaves_the_row_unverified() {
    let (tile, _, mut members) = selected_12000();
    members.fill_from_pinned(&tile, &FIVE, 1);
    let remaining = [3, 5, 2_490];
    // The failure records nothing: the row is still unverified.
    assert_eq!(members.status(2_490), Unverified);
    assert!(!members.any_reaches(&remaining));
    assert_eq!(members.unverified_rows(&remaining), [2_490]);
}

#[test]
fn scenario_8e_evidence_for_a_row_that_is_still_listed_stays_valid_across_a_row_change() {
    let (tile, _, mut members) = selected_12000();
    members.fill_from_pinned(&tile, &FIVE, 1);
    // A row change raised the row set to 2; the old query's answer (set 1) is
    // discarded, and the statuses held for rows still in the list are kept.
    assert!(!members.record(2_490, Reaches, 1, 2));
    assert_eq!(members.status(2_490), Unverified);
    assert_eq!(members.status(3), DoesNotReach);
    assert_eq!(members.status(2), Reaches);
    // The new row starts unverified.
    assert_eq!(members.status(7), Unverified);
}
