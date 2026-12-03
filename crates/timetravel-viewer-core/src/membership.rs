//! Membership evidence for the selected position (FD R4, R4a, W4; ADR-006;
//! LC31).
//!
//! The viewer never computes which rows reach a position: every status comes
//! from an engine answer (the pinned tile's `divisions` list, or a one-row
//! membership query). A status is evidence about one (position, division) and
//! is stamped with the `rowset` number of the request that produced it; an
//! answer from an older row set is discarded.

use crate::estimate::{BUDGET, bar_cost};
use crate::grid::PositionKey;
use crate::tiles::Tile;

/// Whether a row reaches the selected position, as the engine says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MembershipState {
    /// The engine lists the row at the position.
    Reaches,
    /// The engine's answer for the row's bar does not list the row there
    /// (including a group where the division is unavailable).
    DoesNotReach,
    /// No complete engine evidence for the current row set.
    Unverified,
}

/// The state of a row at a position from one tile: `Reaches` or `DoesNotReach`
/// when the tile holds the row for the position's bar, otherwise `Unverified`.
/// Read only from the engine's lists, never computed.
#[must_use]
pub fn state_from_tile(tile: &Tile, position: &PositionKey, division: u64) -> MembershipState {
    if !tile.holds(position.bar(), division) {
        return MembershipState::Unverified;
    }
    // The engine's list for the position: a tick the tile does not list for
    // any row is not on the row either.
    match tile.find(position) {
        Some(tick) if tick.reaches(division) => MembershipState::Reaches,
        _ => MembershipState::DoesNotReach,
    }
}

/// Why a row's membership of the selected position is not known (FD S4, I3).
/// Read from the read model each time it is needed, never stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UncheckedReason {
    /// No answer yet; one may still come.
    NotYetChecked,
    /// One bar of the row alone is over the request budget: it can never be
    /// asked about here.
    TooBigToAsk,
    /// The check was asked and failed (read from the session's failed keys).
    CheckFailed,
    /// Recorded mode only (U7): the check was asked and no recorded response
    /// covered it (FS X4). Read from the session's failed keys in recorded mode.
    #[cfg(feature = "recorded")]
    NoRecording,
}

/// One row the engine's evidence does not cover, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UncheckedRow {
    /// The division of the row.
    pub division: u64,
    /// Why it is unchecked.
    pub reason: UncheckedReason,
}

/// The per-row statuses for the selected position (the session's `members`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Members {
    position: Option<PositionKey>,
    statuses: Vec<(u64, MembershipState, u64)>,
}

impl Members {
    /// No selection, no statuses.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The selected position the statuses are about.
    #[must_use]
    pub const fn position(&self) -> Option<&PositionKey> {
        self.position.as_ref()
    }

    /// Sets the selected position. A different position, or none, resets every
    /// status; the same position keeps them.
    pub fn select(&mut self, position: Option<PositionKey>) {
        if self.position != position {
            self.statuses.clear();
            self.position = position;
        }
    }

    /// The status of a row: `Unverified` when none is held.
    #[must_use]
    pub fn status(&self, division: u64) -> MembershipState {
        self.statuses
            .iter()
            .find(|(row, _, _)| *row == division)
            .map_or(MembershipState::Unverified, |(_, state, _)| *state)
    }

    /// Stores a status with its row-set stamp. Returns whether the state
    /// changed.
    fn store(&mut self, division: u64, state: MembershipState, rowset: u64) -> bool {
        match self
            .statuses
            .iter_mut()
            .find(|(row, _, _)| *row == division)
        {
            Some(held) => {
                let changed = held.1 != state;
                *held = (division, state, rowset);
                changed
            }
            None => {
                self.statuses.push((division, state, rowset));
                true
            }
        }
    }

    /// Records the engine's answer for a row. Discarded (returns `false`, no
    /// change) when `answered_rowset` is not `current_rowset` (R4a).
    pub fn record(
        &mut self,
        division: u64,
        state: MembershipState,
        answered_rowset: u64,
        current_rowset: u64,
    ) -> bool {
        if answered_rowset != current_rowset {
            return false;
        }
        self.store(division, state, answered_rowset);
        true
    }

    /// Fills the statuses from the pinned tile for every row it holds: from the
    /// position's `divisions` list, `Reaches` or `DoesNotReach` (R4 (1)).
    /// Returns whether any status changed.
    pub fn fill_from_pinned(&mut self, tile: &Tile, rows: &[u64], rowset: u64) -> bool {
        let Some(position) = self.position.clone() else {
            return false;
        };
        let mut changed = false;
        for &division in rows {
            match state_from_tile(tile, &position, division) {
                MembershipState::Unverified => {}
                state => changed |= self.store(division, state, rowset),
            }
        }
        changed
    }

    /// Drops the status of a removed row.
    pub fn drop_row(&mut self, division: u64) {
        self.statuses.retain(|(row, _, _)| *row != division);
    }

    /// The rows that still need a membership query, ascending and one at a time
    /// in the caller: rows of `rows` that are `Unverified` and fit the budget on
    /// their own (`b + c(d) ≤ P`) for `groups` beat groups (R4 (2)).
    #[must_use]
    pub fn needed_queries(&self, rows: &[u64], groups: u64) -> Vec<u64> {
        let mut needed: Vec<u64> = self
            .unverified_rows(rows)
            .into_iter()
            .filter(|&division| bar_cost(groups, &[division]).is_some_and(|cost| cost <= BUDGET))
            .collect();
        needed.sort_unstable();
        needed
    }

    /// Whether the statuses say the selection may be kept: some row `Reaches`.
    #[must_use]
    pub fn any_reaches(&self, rows: &[u64]) -> bool {
        rows.iter()
            .any(|&division| self.status(division) == MembershipState::Reaches)
    }

    /// The rows of `rows` that are `Unverified`, ascending: the rows the
    /// inspector names when the selection is retained as unverified.
    #[must_use]
    pub fn unverified_rows(&self, rows: &[u64]) -> Vec<u64> {
        let mut unverified: Vec<u64> = rows
            .iter()
            .copied()
            .filter(|&division| self.status(division) == MembershipState::Unverified)
            .collect();
        unverified.sort_unstable();
        unverified.dedup();
        unverified
    }
}
