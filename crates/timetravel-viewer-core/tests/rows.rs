//! The row list: R1 to R7 with their exact texts, the 12-row cap, `rowset` and
//! the tentative row (FD R1 to R6; scenarios 6, 7, 26a, 26b, 27; NFR10.2,
//! NFR10.3, NFR10.7). Written before the behaviour: against the stub these
//! fail.

use timetravel_viewer_core::{
    AddRefusal, MAX_DIVISION, MAX_ROWS, RemoveFocus, RowList, focus_after_remove,
};

fn refusal(rows: &RowList, text: &str) -> AddRefusal {
    rows.check_add(text)
        .expect_err(&format!("{text:?} must be refused"))
}

#[test]
fn the_list_opens_with_one_half_to_one_sixth_and_row_set_zero() {
    let rows = RowList::initial();
    assert_eq!(rows.committed(), [2, 3, 4, 5, 6]);
    assert_eq!(rows.tentative(), None);
    assert_eq!(rows.all(), [2, 3, 4, 5, 6]);
    assert_eq!(rows.rowset(), 0);
    assert_eq!((MAX_ROWS, MAX_DIVISION), (12, 1_000_000));
    // A valid text is read as its division.
    assert_eq!(rows.check_add("7"), Ok(7));
}

#[test]
fn r1_scenario_6_each_refusal_has_its_own_exact_text_and_changes_nothing() {
    let rows = RowList::initial();
    for text in ["0", "-1", "1.5", "x", "", "1e3", "٣"] {
        let found = refusal(&rows, text);
        assert_eq!(found, AddRefusal::NotAWholeNumber, "{text:?}");
        assert_eq!(
            found.text(),
            "That row was not added. Enter a whole number of 1 or more."
        );
    }
    let found = refusal(&rows, "1000001");
    assert_eq!(found, AddRefusal::TooLarge);
    assert_eq!(
        found.text(),
        "That row was not added. The largest division is 1,000,000."
    );
    let found = refusal(&rows, "6");
    assert_eq!(found, AddRefusal::Duplicate(6));
    assert_eq!(found.text(), "Row 1/6 beat is already shown.");
    assert_eq!(rows.committed(), [2, 3, 4, 5, 6], "the rows did not change");
    assert_eq!(rows.rowset(), 0, "and neither did the row-set number");
}

#[test]
fn r1_the_largest_division_is_accepted_and_anything_beyond_it_or_beyond_the_integer_type_is_not() {
    let rows = RowList::initial();
    assert_eq!(rows.check_add("1000000"), Ok(1_000_000));
    assert_eq!(rows.check_add("1"), Ok(1));
    assert_eq!(
        rows.check_add("007"),
        Ok(7),
        "leading zeros are the same number"
    );
    // A 30-digit and a 100,000-digit number: refused, never overflowing.
    assert_eq!(refusal(&rows, &"9".repeat(30)), AddRefusal::TooLarge);
    assert_eq!(refusal(&rows, &"9".repeat(100_000)), AddRefusal::TooLarge);
    assert_eq!(
        refusal(&rows, "340282366920938463463374607431768211456"),
        AddRefusal::TooLarge,
        "2^128"
    );
}

#[test]
fn r1_markup_in_the_text_is_refused_as_text_and_never_echoed() {
    let rows = RowList::initial();
    let found = refusal(&rows, "<img src=x onerror=alert(1)>");
    assert_eq!(found, AddRefusal::NotAWholeNumber);
    assert!(
        !found.text().contains('<'),
        "the refusal names no part of the input"
    );
}

#[test]
fn r1_the_checks_run_in_order_a_duplicate_before_the_cap() {
    let full = RowList::with_rows(&(1..=12).collect::<Vec<u64>>());
    // Already shown beats "at most 12".
    assert_eq!(refusal(&full, "3"), AddRefusal::Duplicate(3));
    let found = refusal(&full, "13");
    assert_eq!(found, AddRefusal::Full);
    assert_eq!(
        found.text(),
        "That row was not added. At most 12 rows can be shown. Remove one first."
    );
    // Not-a-number and too-large beat the cap too.
    assert_eq!(refusal(&full, "x"), AddRefusal::NotAWholeNumber);
    assert_eq!(refusal(&full, "1000001"), AddRefusal::TooLarge);
}

#[test]
fn the_twelve_row_cap_counts_the_tentative_row_and_lifts_after_a_remove() {
    let mut rows = RowList::with_rows(&(1..=11).collect::<Vec<u64>>());
    assert_eq!(rows.check_add("12"), Ok(12));
    rows.add_tentative(12);
    assert_eq!(rows.all().len(), 12);
    assert_eq!(
        refusal(&rows, "13"),
        AddRefusal::Full,
        "11 committed plus a tentative row"
    );
    assert_eq!(
        refusal(&rows, "12"),
        AddRefusal::Duplicate(12),
        "the tentative row counts"
    );
    rows.commit_tentative();
    assert_eq!(rows.remove(5).map(|remaining| remaining.len()), Some(11));
    assert_eq!(rows.check_add("13"), Ok(13));
}

#[test]
fn the_row_set_number_rises_at_an_accepted_add_a_rolled_back_add_and_every_remove() {
    let mut rows = RowList::initial();
    rows.add_tentative(7);
    assert_eq!(rows.rowset(), 1, "an Add accepted");
    assert_eq!(rows.tentative(), Some(7));
    assert_eq!(rows.committed(), [2, 3, 4, 5, 6], "not committed yet");
    assert_eq!(rows.all(), [2, 3, 4, 5, 6, 7]);
    rows.commit_tentative();
    assert_eq!(
        rows.rowset(),
        1,
        "committing changes no row: the number holds"
    );
    assert_eq!(rows.committed(), [2, 3, 4, 5, 6, 7]);
    assert_eq!(rows.tentative(), None);
    assert_eq!(rows.remove(3), Some(vec![2, 4, 5, 6, 7]));
    assert_eq!(rows.rowset(), 2, "a Remove");
    rows.add_tentative(9);
    assert_eq!(rows.rowset(), 3);
    assert_eq!(rows.rollback_tentative(), Some(9));
    assert_eq!(rows.rowset(), 4, "a failed Add rolled back");
    assert_eq!(rows.committed(), [2, 4, 5, 6, 7]);
    rows.add_committed(8);
    assert_eq!(rows.rowset(), 5, "an Add committed at once");
    assert_eq!(rows.committed(), [2, 4, 5, 6, 7, 8]);
}

#[test]
fn removing_something_that_is_not_a_committed_row_changes_nothing() {
    let mut rows = RowList::initial();
    assert_eq!(rows.remove(99), None);
    assert_eq!(rows.rowset(), 0);
    rows.add_tentative(7);
    assert_eq!(
        rows.remove(7),
        None,
        "a tentative row is not removed by Remove"
    );
    assert_eq!(rows.tentative(), Some(7));
    assert_eq!(rows.rollback_tentative(), Some(7));
    assert_eq!(rows.rollback_tentative(), None, "nothing left to roll back");
}

#[test]
fn scenario_7_add_one_seventh_then_remove_one_third() {
    let mut rows = RowList::initial();
    assert_eq!(rows.check_add("7"), Ok(7));
    rows.add_committed(7);
    assert_eq!(rows.remove(3), Some(vec![2, 4, 5, 6, 7]));
    assert_eq!(rows.committed(), [2, 4, 5, 6, 7], "no 1/3 row");
}

#[test]
fn r6_add_and_remove_wait_for_an_update_or_a_tentative_row_only() {
    let mut rows = RowList::initial();
    assert!(!rows.must_wait(false), "idle");
    assert!(rows.must_wait(true), "an update is pending");
    rows.add_tentative(7);
    assert!(rows.must_wait(false), "a row fetch is in flight");
    rows.commit_tentative();
    assert!(
        !rows.must_wait(false),
        "scenario 27: the answer committed it"
    );
    // A background window fetch or a membership query is not an input: the
    // list never waits for them (R6, scenarios 26a and 26b).
    rows.add_committed(8);
    assert!(!rows.must_wait(false));
}

#[test]
fn r5_focus_after_remove_goes_to_the_next_row_else_the_previous_else_the_add_field() {
    let before = [2, 3, 4, 5, 6];
    assert_eq!(focus_after_remove(&before, 3), RemoveFocus::RemoveButton(4));
    assert_eq!(focus_after_remove(&before, 2), RemoveFocus::RemoveButton(3));
    assert_eq!(focus_after_remove(&before, 6), RemoveFocus::RemoveButton(5));
    assert_eq!(focus_after_remove(&[7], 7), RemoveFocus::AddField);
}

#[test]
fn rows_may_be_emptied_and_the_list_stays_usable() {
    let mut rows = RowList::with_rows(&[2]);
    assert_eq!(rows.remove(2), Some(vec![]));
    assert!(rows.committed().is_empty());
    assert_eq!(rows.rowset(), 1);
    assert_eq!(rows.check_add("2"), Ok(2));
}
