//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The 0.4 operations `window` and `count` in the engine's own terms (contract
//! 0.4, sections 2.3 and 2.4): the grid's ticks inside a half-open range of
//! whole frames, and how many there are. Like the rest of the engine this module
//! knows nothing of the wire contract; `api` validates the request, calls it with
//! plain values and translates what it returns.
//!
//! # Membership
//!
//! A tick is a position at exact source time `x` with `0 <= x < L`, `L` the exact
//! end of the last bar the contract allows. It is in the window `[a, b)` of
//! whole frames when
//!
//! * `Assignment::Time`: `a <= x < b`;
//! * `Assignment::NearestFrame`: `a - 1/2 <= x < b - 1/2` (the nearest frame of a
//!   tick is `floor(x + 1/2)`, an exact half going to the later frame),
//!
//! and the interval is cut to `[0, L)`. Membership is decided on the exact time,
//! never on a rounded frame, so adjacent windows tile under either rule.
//!
//! # The terminal window
//!
//! The largest exclusive endpoint of a window is `ceil(L)` for `Time` and
//! `ceil(L + 1/2)` for `NearestFrame`; a window ending beyond it is
//! [`WindowError::Endpoint`]. No legal tick's bin lies beyond the endpoint.
//!
//! # Work
//!
//! The size of a window is decided from the count of [`crate::count`] **before
//! any position is built** ([`WindowError::TooManyPositions`]), and the
//! enumeration is clipped to the window: for each beat span the interval
//! overlaps, only the ticks `j/d` with `ceil(d x from) <= j < ceil(d x to)` of
//! each available division are generated, so no tick outside the window is ever
//! produced and a window inside a bar too dense for a grid is cheap (contract
//! 0.4, WI5).
//!
//! # Unavailable spans
//!
//! Only the requested divisions that are unavailable in a beat-span number the
//! window touches are reported (decision R-1): the cut interval must overlap the
//! span in at least one bar. An empty window touches none.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::count::{Bars, Counter, clip_span};
use crate::exact::{BarLayout, ExactError, ExactFraction, Num};
use crate::generator::{Division, FrameRounding, UnavailableSpan};
use crate::operations::ResolvedPoint;
use crate::timeline::Timeline;
use crate::timing::{BarBounds, Context};

/// How a tick is assigned to a window of whole frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assignment {
    /// By exact time: `a <= x < b`, the tick's floor frame lies in the window.
    Time,
    /// By nearest frame: `a - 1/2 <= x < b - 1/2`, the tick's nearest frame lies
    /// in the window.
    NearestFrame,
}

/// Why a window could not be answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowError {
    /// The window ends beyond the endpoint of the timeline.
    Endpoint,
    /// The window starts before the first frame the timeline allows, more than
    /// 1,000 bars before bar 1 (contract 0.6).
    PreRoll,
    /// The window holds more positions than the limit supplied. Nothing was built.
    TooManyPositions,
    /// A calculation failed; [`ExactError::Overflow`] is a required reduced
    /// output beyond `2^127 - 1`.
    Exact(ExactError),
}

impl From<ExactError> for WindowError {
    fn from(error: ExactError) -> Self {
        Self::Exact(error)
    }
}

/// The ticks of a window, in the grid's order, and the unavailable spans it
/// touches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    positions: Vec<ResolvedPoint>,
    unavailable_spans: Vec<UnavailableSpan>,
}

impl Window {
    /// The distinct ticks of the window, in ascending exact musical order, each
    /// identical to the grid's position at the same coordinate.
    #[must_use]
    pub fn positions(&self) -> &[ResolvedPoint] {
        &self.positions
    }

    /// The requested divisions that are unavailable in a beat-span number the
    /// window touches, ordered by division then span.
    #[must_use]
    pub fn unavailable_spans(&self) -> &[UnavailableSpan] {
        &self.unavailable_spans
    }
}

/// How many ticks a window holds, and the unavailable spans it touches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counted {
    count: u128,
    unavailable_spans: Vec<UnavailableSpan>,
}

impl Counted {
    /// The number of distinct exact ticks the window selects.
    #[must_use]
    pub const fn count(&self) -> u128 {
        self.count
    }

    /// The requested divisions that are unavailable in a beat-span number the
    /// window touches, ordered by division then span.
    #[must_use]
    pub fn unavailable_spans(&self) -> &[UnavailableSpan] {
        &self.unavailable_spans
    }
}

/// What the two operations share: the request's context, the unavailable spans
/// of every division and the exact interval cut to the timeline.
struct Prepared<'a> {
    context: Context<'a>,
    unavailable: Vec<UnavailableSpan>,
    /// `None` when no instant of the timeline lies in the window.
    interval: Option<(Num, Num)>,
}

/// The exact end of the timeline: `last_bar` bars.
fn timeline_end(layout: &BarLayout, last_bar: i64) -> Result<Num, ExactError> {
    Num::from_integer(i128::from(last_bar)).times(layout.bar_length())
}

/// The exact start of the timeline: where bar `first_bar` starts, 0 for bar 1.
fn timeline_start(layout: &BarLayout, first_bar: i64) -> Result<Num, ExactError> {
    Num::from_integer(i128::from(first_bar).saturating_sub(1)).times(layout.bar_length())
}

/// Checks the first frame and the endpoint and works out the exact interval of
/// the window cut to `[start, L)`, where the start is the start of the first bar
/// (0 before contract 0.6). The first frame is checked first, then the endpoint,
/// as the contract's step 7 has it.
fn prepare<'a>(
    timeline: &'a Timeline,
    divisions: &[Division],
    window: (i128, i128),
    assignment: Assignment,
    rounding: FrameRounding,
    bars: BarBounds,
) -> Result<Prepared<'a>, WindowError> {
    let (context, unavailable) = Context::new(timeline, divisions, rounding, bars)?;
    let end_of_timeline = timeline_end(&context.layout, bars.max)?;
    let start_of_timeline = timeline_start(&context.layout, bars.min)?;
    let half = Num::from_fraction(ExactFraction::new(1, 2)?);
    let lowest = match assignment {
        Assignment::Time => start_of_timeline.floor()?,
        Assignment::NearestFrame => start_of_timeline.plus(&half)?.floor()?,
    };
    if Num::from_integer(window.0).compare(&lowest) == Ordering::Less {
        return Err(WindowError::PreRoll);
    }
    let endpoint = match assignment {
        Assignment::Time => end_of_timeline.ceil()?,
        Assignment::NearestFrame => end_of_timeline.plus(&half)?.ceil()?,
    };
    let (first, end) = window;
    if Num::from_integer(end).compare(&endpoint) == Ordering::Greater {
        return Err(WindowError::Endpoint);
    }
    let (mut lo, mut hi) = (Num::from_integer(first), Num::from_integer(end));
    if assignment == Assignment::NearestFrame {
        lo = lo.minus(&half)?;
        hi = hi.minus(&half)?;
    }
    if lo.compare(&start_of_timeline) == Ordering::Less {
        lo = start_of_timeline;
    }
    if hi.compare(&end_of_timeline) == Ordering::Greater {
        hi = end_of_timeline;
    }
    let interval = (hi.compare(&lo) == Ordering::Greater).then_some((lo, hi));
    Ok(Prepared {
        context,
        unavailable,
        interval,
    })
}

/// The beat-span numbers (counting from 0) that the interval overlaps in at
/// least one bar: all of them when it is a bar or longer.
fn touched_spans(layout: &BarLayout, lo: &Num, hi: &Num) -> Result<Vec<bool>, ExactError> {
    let spans = layout.span_count();
    if hi.minus(lo)?.compare(layout.bar_length()) != Ordering::Less {
        return Ok(vec![true; spans]);
    }
    let bars = Bars::of(layout.bar_length(), lo, hi)?;
    let mut touched = vec![false; spans];
    for bar in bars.first..=bars.last {
        for (span, flag) in touched.iter_mut().enumerate() {
            if !*flag && clip_span(layout, bar, span, lo, hi)?.is_some() {
                *flag = true;
            }
        }
    }
    Ok(touched)
}

/// The unavailable spans of the divisions that fall in a touched span, in the
/// grid's order (by division, then span).
fn touched_unavailable(
    unavailable: Vec<UnavailableSpan>,
    touched: &[bool],
) -> Vec<UnavailableSpan> {
    unavailable
        .into_iter()
        .filter(|entry| {
            usize::try_from(entry.span())
                .ok()
                .and_then(|number| number.checked_sub(1))
                .and_then(|index| touched.get(index))
                .copied()
                .unwrap_or(false)
        })
        .collect()
}

/// One division's next tick in a merge: `numerator / division`, ordered by exact
/// value so that a heap pops the smallest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Head {
    numerator: u64,
    division: u64,
    /// The numerator at which this division's stream ends (not included).
    end: u64,
}

impl Head {
    /// `numerator x other.division` and `other.numerator x division`, the two
    /// sides of an exact cross-multiplied comparison. Both fit a `u128`.
    fn cross(self, other: Self) -> (u128, u128) {
        (
            u128::from(self.numerator).saturating_mul(u128::from(other.division)),
            u128::from(other.numerator).saturating_mul(u128::from(self.division)),
        )
    }
}

impl Ord for Head {
    fn cmp(&self, other: &Self) -> Ordering {
        let (left, right) = self.cross(*other);
        left.cmp(&right)
    }
}

impl PartialOrd for Head {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The distinct ticks of the available divisions in the part `[from, to)` of a
/// span, ascending, each a reduced fraction of the span: for each division `d`
/// the ticks `j/d` with `ceil(d x from) <= j < ceil(d x to)`, merged by exact
/// value so that a tick several divisions reach is listed once.
fn ticks_in(
    available: &[Division],
    from: &Num,
    to: &Num,
) -> Result<Vec<ExactFraction>, ExactError> {
    let mut heap: BinaryHeap<Reverse<Head>> = BinaryHeap::new();
    for division in available {
        let number = division.get();
        let scale = Num::from_integer(i128::from(number));
        let start = from.times(&scale)?.ceil_u64()?;
        let end = to.times(&scale)?.ceil_u64()?.min(number);
        if start < end {
            heap.push(Reverse(Head {
                numerator: start,
                division: number,
                end,
            }));
        }
    }
    let mut ticks = Vec::new();
    let mut last: Option<Head> = None;
    while let Some(Reverse(head)) = heap.pop() {
        if let Some(next) = head
            .numerator
            .checked_add(1)
            .filter(|next| *next < head.end)
        {
            heap.push(Reverse(Head {
                numerator: next,
                ..head
            }));
        }
        if last.is_some_and(|previous| previous.cmp(&head) == Ordering::Equal) {
            continue;
        }
        ticks.push(ExactFraction::new(
            i128::from(head.numerator),
            i128::from(head.division),
        )?);
        last = Some(head);
    }
    Ok(ticks)
}

/// The ticks of a window of whole frames `[first, end)` under an assignment.
///
/// `limits.0` is the range of bars of the timeline (1 to 1,010,000 before 0.6 and
/// -999 to 1,010,000 from it) and `limits.1` the most positions a window may hold (200,000). The window's
/// positions are those the grid has at the same coordinates (the same exact time,
/// frames and divisions, and the nearest frame when `rounding` asks for it).
///
/// # Errors
/// [`WindowError::PreRoll`] when `first` is below the lowest frame the
/// assignment allows; [`WindowError::Endpoint`] when `end` is beyond the endpoint
/// of the timeline for the assignment; [`WindowError::TooManyPositions`] when the window holds
/// more than `max_positions` (decided before any position is built);
/// [`WindowError::Exact`] when a calculation fails or a required output is beyond
/// `2^127 - 1`.
pub fn window_positions(
    timeline: &Timeline,
    window: (i128, i128),
    divisions: &[Division],
    assignment: Assignment,
    rounding: FrameRounding,
    limits: (BarBounds, u64),
) -> Result<Window, WindowError> {
    let (bars, max_positions) = limits;
    let Prepared {
        context,
        unavailable,
        interval,
    } = prepare(timeline, divisions, window, assignment, rounding, bars)?;
    let Some((lo, hi)) = interval else {
        return Ok(Window {
            positions: Vec::new(),
            unavailable_spans: Vec::new(),
        });
    };
    let layout = &context.layout;
    let touched = touched_spans(layout, &lo, &hi)?;
    let unavailable_spans = touched_unavailable(unavailable, &touched);

    // The size, from the count alone: nothing is built for a refused window.
    let total = Counter::new(layout, &context.available).total(&lo, &hi)?;
    if total > u128::from(max_positions) {
        return Err(WindowError::TooManyPositions);
    }
    let capacity = usize::try_from(total).unwrap_or(0);
    let mut positions = Vec::with_capacity(capacity);
    if total > 0 {
        let bars = Bars::of(layout.bar_length(), &lo, &hi)?;
        let (zero, one) = (Num::from_integer(0), Num::from_integer(1));
        // The ticks of a whole span are the same in every whole bar.
        let mut whole: Vec<Option<Vec<ExactFraction>>> = vec![None; layout.span_count()];
        for bar in bars.first..=bars.last {
            for span in 0..layout.span_count() {
                let available = context.available.get(span).map_or(&[][..], Vec::as_slice);
                let fresh;
                let fractions: &[ExactFraction] = if bars.is_whole(bar) {
                    let slot = whole.get_mut(span).ok_or(ExactError::DivisionByZero)?;
                    if slot.is_none() {
                        *slot = Some(ticks_in(available, &zero, &one)?);
                    }
                    slot.as_deref().unwrap_or(&[])
                } else if let Some((from, to)) = clip_span(layout, bar, span, &lo, &hi)? {
                    fresh = ticks_in(available, &from, &to)?;
                    &fresh
                } else {
                    continue;
                };
                for fraction in fractions {
                    let fraction = Num::from_fraction(*fraction);
                    let time = layout.time_of(bar, span, &fraction)?;
                    positions.push(context.position(bar, span, &fraction, &time)?);
                }
            }
        }
    }
    Ok(Window {
        positions,
        unavailable_spans,
    })
}

/// How many distinct ticks the window `[first, end)` selects, without building
/// them: the same membership, endpoints and availability as
/// [`window_positions`], with no limit on the size.
///
/// # Errors
/// [`WindowError::PreRoll`] and [`WindowError::Endpoint`] as for
/// [`window_positions`]; [`WindowError::Exact`] when a calculation fails.
pub fn count_ticks(
    timeline: &Timeline,
    window: (i128, i128),
    divisions: &[Division],
    assignment: Assignment,
    bars: BarBounds,
) -> Result<Counted, WindowError> {
    let Prepared {
        context,
        unavailable,
        interval,
    } = prepare(
        timeline,
        divisions,
        window,
        assignment,
        FrameRounding::Off,
        bars,
    )?;
    let Some((lo, hi)) = interval else {
        return Ok(Counted {
            count: 0,
            unavailable_spans: Vec::new(),
        });
    };
    let layout = &context.layout;
    let touched = touched_spans(layout, &lo, &hi)?;
    let count = Counter::new(layout, &context.available).total(&lo, &hi)?;
    Ok(Counted {
        count,
        unavailable_spans: touched_unavailable(unavailable, &touched),
    })
}
