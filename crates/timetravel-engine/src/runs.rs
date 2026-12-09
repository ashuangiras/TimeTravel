//! The unavailable spans of a request with changes, as runs of bars (contract
//! 0.7).
//!
//! Which divisions are too fine for a beat span depends on the segment of the
//! bar, so a request with changes lists each entry once for a **run**: a maximal
//! stretch of consecutive bar numbers, all among the operation's reported bars,
//! in which one division is unavailable in one span with one step length. A bar
//! that is not reported never joins a run.
//!
//! The work is arithmetic per segment: a reported stretch of bars is cut at the
//! segment joins and each piece is one interval for every entry of its segment,
//! so a grid over a million bars in one segment is one piece, never a walk over
//! bars. Intervals are merged in bar order as they arrive, and the count stops as
//! soon as it passes the cap, before an enormous list is built.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use timetravel_contract::limits;

use crate::generator::{Availability, UnavailableSpan};
use crate::timeline::TimelineMap;

/// A stretch of reported bars and the beat spans of them that count.
#[derive(Debug, Clone)]
pub(crate) struct ReportedBars {
    first: i64,
    last: i64,
    /// `None`: every span of every bar of the stretch. `Some`: one flag for each
    /// beat span (counting from 0) of the stretch's single bar.
    spans: Option<Vec<bool>>,
}

impl ReportedBars {
    /// The bars `first` to `last` inclusive, every span of each.
    pub(crate) const fn all_spans(first: i64, last: i64) -> Self {
        Self {
            first,
            last,
            spans: None,
        }
    }

    /// One bar and only the spans flagged (counting from 0).
    pub(crate) const fn some_spans(bar: i64, spans: Vec<bool>) -> Self {
        Self {
            first: bar,
            last: bar,
            spans: Some(spans),
        }
    }

    fn counts(&self, span: u32) -> bool {
        self.spans.as_ref().is_none_or(|flags| {
            span.checked_sub(1)
                .and_then(|position| usize::try_from(position).ok())
                .and_then(|position| flags.get(position))
                .copied()
                .unwrap_or(false)
        })
    }
}

/// One entry's run while it is being extended.
struct Open {
    first: i64,
    last: i64,
    entry: UnavailableSpan,
}

/// The unavailable spans of single reported bars, every span of each, as runs
/// (the point operations: the bar of each answered point).
pub(crate) fn unavailable_runs_of_bars(
    map: &TimelineMap,
    availability: &Availability,
    bars: impl IntoIterator<Item = i64>,
) -> Option<Vec<UnavailableSpan>> {
    let reported: Vec<ReportedBars> = bars
        .into_iter()
        .map(|bar| ReportedBars::all_spans(bar, bar))
        .collect();
    unavailable_runs(map, availability, &reported)
}

/// The unavailable spans of the reported bars, as runs, ordered by division,
/// then span, then first bar; `None` when there are more than
/// [`limits::UNAVAILABLE_ENTRIES`] runs.
pub(crate) fn unavailable_runs(
    map: &TimelineMap,
    availability: &Availability,
    reported: &[ReportedBars],
) -> Option<Vec<UnavailableSpan>> {
    let mut pieces: Vec<(i64, i64, usize, &ReportedBars)> = Vec::new();
    for group in reported {
        let (from, to) = map.segments_of_bars(group.first, group.last);
        for index in from..=to {
            let (segment_first, segment_last) = map.segment_bars(index);
            pieces.push((
                group.first.max(segment_first),
                group.last.min(segment_last),
                index,
                group,
            ));
        }
    }
    pieces.sort_by_key(|piece| piece.0);

    let cap = limits::UNAVAILABLE_ENTRIES;
    let mut open: BTreeMap<(u64, u32, i128, i128), Open> = BTreeMap::new();
    let mut closed: Vec<UnavailableSpan> = Vec::new();
    for (first, last, index, group) in pieces {
        for entry in availability.segment(index).unavailable() {
            if !group.counts(entry.span()) {
                continue;
            }
            let step = entry.frames_per_step();
            let key = (
                entry.division(),
                entry.span(),
                step.numerator(),
                step.denominator(),
            );
            match open.entry(key) {
                Entry::Vacant(slot) => {
                    slot.insert(Open {
                        first,
                        last,
                        entry: entry.clone(),
                    });
                }
                Entry::Occupied(mut slot) => {
                    let run = slot.get_mut();
                    if first <= run.last.saturating_add(1) {
                        run.last = run.last.max(last);
                    } else {
                        closed.push(run.entry.over_bars(run.first, run.last));
                        run.first = first;
                        run.last = last;
                    }
                }
            }
            if closed.len().saturating_add(open.len()) > cap {
                return None;
            }
        }
    }
    closed.extend(
        open.into_values()
            .map(|run| run.entry.over_bars(run.first, run.last)),
    );
    closed.sort_by_key(|entry| (entry.division(), entry.span(), entry.first_bar()));
    Some(closed)
}
