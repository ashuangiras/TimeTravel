//! The estimate and the request budget (FD "Estimate", W1, W3, W8; LC29).
//!
//! Every function is pure: a number in, a number out, with checked arithmetic
//! (an overflow is `None` or saturates to a value that is over the budget, never
//! a wrapped small number).
//!
//! The estimate of a request of `w` bars on a meter with `g` beat groups and
//! the divisions `d1 ... dk` is `E = w × g × (1 + d1 + ... + dk)`. One bar of
//! one row costs `c(d) = g × d` and the base cost of a bar is `b = g`. The
//! budget `P` is 10,000 estimated positions in one viewer request; the
//! engine's own limit (200,000) stays the backstop.

use std::collections::BTreeSet;

use crate::ratio::Ratio;

/// The budget `P`: the most estimated positions one viewer request may ask for.
pub const BUDGET: u64 = 10_000;

/// Why a row is over budget (FD W3, W7). Each kind has its own text and its own
/// drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverBudgetKind {
    /// One bar of the row alone is over the budget (`b + c(d) > P`). Zooming
    /// never recovers it.
    TooBigOnItsOwn,
    /// The row fits alone but not with the rows before it. Removing rows
    /// recovers it.
    LeftOutForNow,
    /// A loaded tile was dropped (W7) while every tile was in view.
    TooMuchOpen,
}

/// A row that is eligible but not fitted, with the estimate the text names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// The division.
    pub division: u64,
    /// Which of the two W3 kinds.
    pub kind: OverBudgetKind,
    /// The estimate `n` the text names: for `TooBigOnItsOwn`, `b + c(d)` of the
    /// row alone; for `LeftOutForNow`, `b + Σc` of the fitted rows plus this
    /// row.
    pub ticks_per_bar: u64,
}

/// The result of fitting the eligible rows into one request (W3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RowFit {
    /// The rows that go into the request, ascending.
    pub fitted: Vec<u64>,
    /// The eligible rows that do not, ascending.
    pub left_out: Vec<LeftOut>,
}

/// `E = w × g × (1 + Σd)` for `bars` bars; `None` if it does not fit `u64`.
#[must_use]
pub fn estimate(groups: u64, bars: u64, divisions: &[u64]) -> Option<u64> {
    bar_cost(groups, divisions)?.checked_mul(bars)
}

/// The base cost of one bar, `b = g`.
#[must_use]
pub fn bar_base_cost(groups: u64) -> u64 {
    groups
}

/// The cost of one bar of one row, `c(d) = g × d`; `None` on overflow.
#[must_use]
pub fn row_cost(groups: u64, division: u64) -> Option<u64> {
    groups.checked_mul(division)
}

/// The cost of one bar of a request with these rows, `b + Σc`.
#[must_use]
pub fn bar_cost(groups: u64, divisions: &[u64]) -> Option<u64> {
    divisions
        .iter()
        .try_fold(bar_base_cost(groups), |total, &d| {
            total.checked_add(row_cost(groups, d)?)
        })
}

/// The number of bars one request may cover, `max(1, floor(P ÷ (b + Σc)))`.
#[must_use]
pub fn window_width(groups: u64, divisions: &[u64]) -> u64 {
    match bar_cost(groups, divisions) {
        Some(cost) if cost > 0 => (BUDGET / cost).max(1),
        // A bar that costs more than `u64` holds does not fit, but the width
        // is never zero; a bar that costs nothing (no groups) is one bar too.
        _ => 1,
    }
}

/// Fits the eligible rows (any order) into one request: ascending division
/// until the cost of one bar would exceed `P` (W3).
#[must_use]
pub fn fit_rows(groups: u64, eligible: &[u64]) -> RowFit {
    let ascending: BTreeSet<u64> = eligible.iter().copied().collect();
    let mut fit = RowFit::default();
    // The cost of one bar of the rows fitted so far, `b + Σc`.
    let mut running = bar_base_cost(groups);
    let mut closed = false;
    for division in ascending {
        // `None` is an overflow, which is over the budget by any measure.
        let own = row_cost(groups, division).unwrap_or(u64::MAX);
        let alone = bar_base_cost(groups).saturating_add(own);
        let together = running.saturating_add(own);
        // Divisions are ascending, so once one row does not fit with the rows
        // before it no later row can.
        if !closed && together <= BUDGET {
            fit.fitted.push(division);
            running = together;
            continue;
        }
        closed = true;
        fit.left_out.push(if alone > BUDGET {
            LeftOut {
                division,
                kind: OverBudgetKind::TooBigOnItsOwn,
                ticks_per_bar: alone,
            }
        } else {
            LeftOut {
                division,
                kind: OverBudgetKind::LeftOutForNow,
                ticks_per_bar: together,
            }
        });
    }
    fit
}

/// The exact length of the range, `B × L` frames, for `bar_count` bars of
/// length `bar_length` (every bar of a fixed tempo and meter has the same
/// exact length; FD "Origin, visible span"). `None` on overflow.
#[must_use]
pub fn range_extent(bar_length: &Ratio, bar_count: u64) -> Option<Ratio> {
    bar_length.checked_mul(&Ratio::from_int(i128::from(bar_count)))
}

/// The bar number holding an exact time: `start_bar + floor(offset ÷ L)`,
/// where `offset` is the time minus the start of the range. `None` for a
/// negative offset or on overflow.
#[must_use]
pub fn bar_of(start_bar: u64, offset: &Ratio, bar_length: &Ratio) -> Option<u64> {
    if offset.numer() < 0 {
        return None;
    }
    let whole = offset.checked_div(bar_length)?.floor();
    start_bar.checked_add(u64::try_from(whole).ok()?)
}
