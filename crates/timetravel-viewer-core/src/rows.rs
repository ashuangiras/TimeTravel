//! The row list: Add, Remove, the tentative row and `rowset` (FD R1 to R7;
//! LC31).
//!
//! The list holds the committed divisions in the order shown (0 to 12) and at
//! most one tentative row waiting for its fetch. `rowset` increases whenever the
//! list (committed plus tentative) changes: an Add accepted (tentative or
//! committed at once), a failed Add rolled back, and every Remove. A fetch built
//! under an older number is stale (W6).

use crate::message::texts;

/// The most rows the viewer shows (R1).
pub const MAX_ROWS: usize = 12;

/// The largest division a person may add (R1).
pub const MAX_DIVISION: u64 = 1_000_000;

/// Why an Add was refused (R1), in the order the checks run. The rows do not
/// change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddRefusal {
    /// Not a whole number of 1 or more (0, negative, fractional, text).
    NotAWholeNumber,
    /// More than 1,000,000, or too long for the integer type.
    TooLarge,
    /// Already in the list (the committed rows or the tentative one).
    Duplicate(u64),
    /// The list (with a tentative row) already holds 12.
    Full,
}

impl AddRefusal {
    /// The refusal as plain text (R1):
    /// "That row was not added. Enter a whole number of 1 or more.",
    /// "That row was not added. The largest division is 1,000,000.",
    /// "Row 1/7 beat is already shown." and
    /// "That row was not added. At most 12 rows can be shown. Remove one first."
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::NotAWholeNumber => texts::ADD_NOT_A_NUMBER.to_owned(),
            Self::TooLarge => texts::ADD_TOO_LARGE.to_owned(),
            Self::Duplicate(division) => texts::row_already_shown(*division),
            Self::Full => texts::ADD_FULL.to_owned(),
        }
    }
}

/// Where keyboard focus goes after a Remove (R5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveFocus {
    /// The Remove button of the row with this division.
    RemoveButton(u64),
    /// The Add field.
    AddField,
}

/// The row list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowList {
    committed: Vec<u64>,
    tentative: Option<u64>,
    rowset: u64,
}

impl Default for RowList {
    fn default() -> Self {
        Self::initial()
    }
}

impl RowList {
    /// The rows the viewer opens with: 1/2 to 1/6 beat, `rowset` 0.
    #[must_use]
    pub fn initial() -> Self {
        Self {
            committed: vec![2, 3, 4, 5, 6],
            tentative: None,
            rowset: 0,
        }
    }

    /// A list of committed rows, `rowset` 0 (for tests and the first open).
    #[must_use]
    pub fn with_rows(divisions: &[u64]) -> Self {
        Self {
            committed: divisions.to_vec(),
            tentative: None,
            rowset: 0,
        }
    }

    /// The committed divisions in the order shown.
    #[must_use]
    pub fn committed(&self) -> &[u64] {
        &self.committed
    }

    /// The tentative row, if any.
    #[must_use]
    pub const fn tentative(&self) -> Option<u64> {
        self.tentative
    }

    /// The committed rows then the tentative one: what the planner reads.
    #[must_use]
    pub fn all(&self) -> Vec<u64> {
        let mut rows = self.committed.clone();
        rows.extend(self.tentative);
        rows
    }

    /// The row-set number.
    #[must_use]
    pub const fn rowset(&self) -> u64 {
        self.rowset
    }

    /// Checks the text of an Add (R1), in order, and reads it as a division.
    /// The checks name nothing the person typed.
    ///
    /// # Errors
    /// The first [`AddRefusal`] that applies.
    pub fn check_add(&self, text: &str) -> Result<u64, AddRefusal> {
        // Digits are ASCII only; leading zeros are the same number.
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(AddRefusal::NotAWholeNumber);
        }
        let digits = text.trim_start_matches('0');
        if digits.is_empty() {
            return Err(AddRefusal::NotAWholeNumber);
        }
        // Longer than the largest division (7 digits) is too large whatever
        // the digits are; it is never parsed.
        let division = if digits.len() > 7 {
            None
        } else {
            digits.parse::<u64>().ok()
        };
        let Some(division) = division.filter(|&value| value <= MAX_DIVISION) else {
            return Err(AddRefusal::TooLarge);
        };
        if self.committed.contains(&division) || self.tentative == Some(division) {
            return Err(AddRefusal::Duplicate(division));
        }
        if self.committed.len() + usize::from(self.tentative.is_some()) >= MAX_ROWS {
            return Err(AddRefusal::Full);
        }
        Ok(division)
    }

    /// Whether Add and Remove must wait (R6): an update is pending or a
    /// tentative row waits for its fetch. A background window fetch or a
    /// membership query does not make them wait.
    #[must_use]
    pub const fn must_wait(&self, update_pending: bool) -> bool {
        update_pending || self.tentative.is_some()
    }

    /// Appends an accepted division as the tentative row (R2); `rowset` rises.
    pub fn add_tentative(&mut self, division: u64) {
        self.tentative = Some(division);
        self.rowset += 1;
    }

    /// Appends an accepted division as a committed row at once, when nothing
    /// needs fetching (R2); `rowset` rises.
    pub fn add_committed(&mut self, division: u64) {
        self.committed.push(division);
        self.rowset += 1;
    }

    /// The tentative row's fetch succeeded: it is committed. The list does not
    /// change, so `rowset` does not rise.
    pub fn commit_tentative(&mut self) {
        self.committed.extend(self.tentative.take());
    }

    /// The tentative row's fetch failed or an Update cancelled it: the row is
    /// dropped and `rowset` rises (R2, U2b). Returns the dropped division.
    pub fn rollback_tentative(&mut self) -> Option<u64> {
        let dropped = self.tentative.take()?;
        self.rowset += 1;
        Some(dropped)
    }

    /// Removes a committed row (R3); `rowset` rises. Returns the rows that
    /// remain, or `None` (and no change) if the division is not a committed
    /// row.
    pub fn remove(&mut self, division: u64) -> Option<Vec<u64>> {
        let position = self.committed.iter().position(|&row| row == division)?;
        self.committed.remove(position);
        self.rowset += 1;
        Some(self.committed.clone())
    }
}

/// Where focus goes after removing `removed` from `before` (the rows in the
/// order shown, before the Remove): the next row's Remove button, else the
/// preceding row's, else the Add field (R5).
#[must_use]
pub fn focus_after_remove(before: &[u64], removed: u64) -> RemoveFocus {
    let Some(position) = before.iter().position(|&row| row == removed) else {
        return RemoveFocus::AddField;
    };
    let next = before.get(position + 1);
    let previous = position.checked_sub(1).and_then(|index| before.get(index));
    next.or(previous)
        .map_or(RemoveFocus::AddField, |&division| {
            RemoveFocus::RemoveButton(division)
        })
}
