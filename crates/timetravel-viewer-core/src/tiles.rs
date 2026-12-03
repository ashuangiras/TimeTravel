//! Tiles: one engine answer each, kept compactly (FD "Tile", W4, W7; PD6, PD7;
//! LC30).
//!
//! A tile is the parsed answer for one [`WindowRequest`] (first bar, bar count,
//! rows) under the applied settings of one epoch. The store holds at most
//! [`MAX_TILES`] unpinned tiles and, in addition, the one pinned selection
//! tile (W4). Eviction is least-recently-used by a logical counter, never a
//! clock. Dropping a tile reports nothing to U6.

use timetravel_contract::GridResult;

use crate::grid::{
    GridReadError, PositionKey, RulerBar, Tick, read_fraction, read_ruler, read_tick,
};
use crate::planner::WindowRequest;
use crate::ratio::Ratio;

/// The number of unpinned tiles held. The pinned selection tile is held in
/// addition (so at most nine tiles).
pub const MAX_TILES: usize = 8;

/// A tick named for U6: the engine's own coordinate plus the division of the
/// row it is on. Its pixel position always comes from the engine's `time`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TickRef {
    /// The engine's bar, beat span and fraction.
    pub coordinate: PositionKey,
    /// The division of the row.
    pub division: u32,
}

/// A division that is too fine for one beat group (the engine's
/// `unavailableSpans`), for that group in every bar of the tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableGroup {
    /// The division.
    pub division: u64,
    /// The beat-group number within a bar.
    pub group: u64,
    /// The exact length of one step in frames.
    pub frames_per_step: Ratio,
}

/// One unavailable span in a given bar: where a row has no ticks because a
/// step is under one frame (hatched and explained in the drawing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableSpan {
    /// The division.
    pub division: u64,
    /// The beat-group number within the bar.
    pub group: u64,
    /// The bar.
    pub bar: u64,
    /// Where the group starts (exact engine time).
    pub start: Ratio,
    /// Where the group ends (exact engine time).
    pub end: Ratio,
    /// The exact length of one step in frames.
    pub frames_per_step: Ratio,
}

/// A neighbouring tick of a row, or the fact that it lies outside the loaded
/// tiles. U6 then asks the view to move and waits; it never guesses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Neighbour<'a> {
    /// The neighbouring loaded tick.
    Tick(&'a Tick),
    /// There is no neighbour inside the loaded tiles.
    Beyond,
}

/// A stop of a row that is in a loaded tile: a tick, or an unavailable span
/// (FD F1). A span holds no ticks, so stops never overlap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopRef<'a> {
    /// A loaded tick.
    Tick(&'a Tick),
    /// A loaded unavailable span.
    Span(UnavailableSpan),
}

impl StopRef<'_> {
    /// Where the stop is: a tick's exact time, a span's exact start.
    #[must_use]
    pub fn position(&self) -> &Ratio {
        match self {
            Self::Tick(tick) => tick.time(),
            Self::Span(span) => &span.start,
        }
    }

    /// The bar the stop is in.
    #[must_use]
    pub const fn bar(&self) -> u64 {
        match self {
            Self::Tick(tick) => tick.key().bar(),
            Self::Span(span) => span.bar,
        }
    }
}

/// The four answers to "what is the neighbouring stop of this row?" (FD N1).
/// The store never answers `Blocked`: whether a row shows ticks where the next
/// stop would be is the plan's to say, so the session decides it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopSearch<'a> {
    /// The neighbouring stop, with every bar from the origin to it held.
    Stop(StopRef<'a>),
    /// The first bar from the origin's own bar, in the direction of travel,
    /// that no tile holds for the row, and nothing known blocks it.
    Beyond {
        /// That bar.
        wanted_bar: u64,
    },
    /// The row is not showing ticks where the next stop would be.
    Blocked {
        /// The bar whose segment blocks the move: the `wanted_bar` when its
        /// segment is `Dense`, `LoadFailed` or over budget, or the origin's own
        /// bar when the row is `Dense` in view. The reason is the words of that
        /// bar's segment (`status_text(division, Some(bar))`).
        bar: u64,
    },
    /// There is no stop in that direction in the range.
    RangeEnd,
}

/// One parsed engine answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tile {
    key: WindowRequest,
    ruler: Vec<RulerBar>,
    /// Every distinct tick, ascending by exact time.
    ticks: Vec<Tick>,
    /// For each requested division (ascending), the indexes of the ticks that
    /// reach it, ascending by time.
    rows: Vec<(u64, Vec<usize>)>,
    unavailable: Vec<UnavailableGroup>,
    /// The fixture that answered the request this tile was built from (U7):
    /// `None` for a live tile, always `None` in the shipped viewer.
    source: Option<String>,
}

impl Tile {
    /// Parses an answer for the request that produced it. The exact times stay
    /// the engine's (`frame + remainder`).
    ///
    /// # Errors
    /// A [`GridReadError`] if an exact value in the result cannot be read.
    pub fn new(window: WindowRequest, result: GridResult) -> Result<Self, GridReadError> {
        let ruler = read_ruler(&result)?;
        let mut ticks = result
            .positions
            .iter()
            .map(read_tick)
            .collect::<Result<Vec<_>, _>>()?;
        // The engine answers in ascending order; a binary search relies on it,
        // so an out-of-order answer is put in order rather than trusted.
        if !ticks
            .windows(2)
            .all(|pair| matches!(pair, [first, second] if first.time() < second.time()))
        {
            ticks.sort_by(|left, right| left.time().cmp(right.time()));
        }
        let mut divisions = window.divisions.clone();
        divisions.sort_unstable();
        divisions.dedup();
        let rows = divisions
            .into_iter()
            .map(|division| {
                let reached = ticks
                    .iter()
                    .enumerate()
                    .filter(|(_, tick)| tick.reaches(division))
                    .map(|(index, _)| index)
                    .collect();
                (division, reached)
            })
            .collect();
        let unavailable = result
            .unavailable_spans
            .iter()
            .map(|span| {
                Ok(UnavailableGroup {
                    division: span.division,
                    group: span.span,
                    frames_per_step: read_fraction(&span.frames_per_step, "frames a step")?,
                })
            })
            .collect::<Result<Vec<_>, GridReadError>>()?;
        Ok(Self {
            key: window,
            ruler,
            ticks,
            rows,
            unavailable,
            source: None,
        })
    }

    /// The same tile, recorded as answered by this fixture (U7, FS S1).
    #[must_use]
    pub fn with_source(mut self, source: Option<String>) -> Self {
        self.source = source;
        self
    }

    /// The fixture that answered the request this tile was built from; `None`
    /// for a live tile.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    /// The request this tile answers: its key.
    #[must_use]
    pub const fn key(&self) -> &WindowRequest {
        &self.key
    }

    /// The first bar.
    #[must_use]
    pub const fn first_bar(&self) -> u64 {
        self.key.first_bar
    }

    /// The number of bars.
    #[must_use]
    pub const fn bar_count(&self) -> u64 {
        self.key.bar_count
    }

    /// Whether the tile covers a bar.
    #[must_use]
    pub fn covers(&self, bar: u64) -> bool {
        self.key.bar_count > 0 && bar >= self.key.first_bar && bar <= self.key.last_bar()
    }

    /// Whether the tile covers a bar and holds a row (every tile holds the
    /// ruler for its bars).
    #[must_use]
    pub fn holds(&self, bar: u64, division: u64) -> bool {
        self.covers(bar) && self.has_row(division)
    }

    fn has_row(&self, division: u64) -> bool {
        self.rows
            .binary_search_by_key(&division, |(row, _)| *row)
            .is_ok()
    }

    /// The ruler of the tile's bars.
    #[must_use]
    pub fn ruler(&self) -> &[RulerBar] {
        &self.ruler
    }

    /// Every distinct tick, ascending by exact time.
    #[must_use]
    pub fn ticks(&self) -> &[Tick] {
        &self.ticks
    }

    /// The indexes (into [`Self::ticks`]) of the ticks a row reaches, ascending
    /// by time. A row the tile does not hold gives none.
    #[must_use]
    pub fn row_ticks(&self, division: u64) -> &[usize] {
        self.rows
            .binary_search_by_key(&division, |(row, _)| *row)
            .ok()
            .and_then(|index| self.rows.get(index))
            .map_or(&[], |(_, reached)| reached.as_slice())
    }

    /// The divisions that are unavailable in some group.
    #[must_use]
    pub fn unavailable(&self) -> &[UnavailableGroup] {
        &self.unavailable
    }

    /// The exact length of one bar, `end − start` of the first bar.
    #[must_use]
    pub fn bar_length(&self) -> Option<Ratio> {
        let bar = self.ruler.first()?;
        bar.end.checked_sub(&bar.start)
    }

    /// The exact length of the shortest beat span of a bar (from `beatSpans`).
    #[must_use]
    pub fn shortest_beat_span(&self) -> Option<Ratio> {
        let bar = self.ruler.first()?;
        // Each beat runs to the start of the next, the last to the bar's end.
        let ends = bar
            .beats
            .iter()
            .skip(1)
            .map(|beat| &beat.start)
            .chain(std::iter::once(&bar.end));
        bar.beats
            .iter()
            .zip(ends)
            .filter_map(|(beat, end)| end.checked_sub(&beat.start))
            .min()
    }

    /// The first ruler bar: its number and exact start.
    fn anchor(&self) -> Option<(u64, &Ratio)> {
        self.ruler.first().map(|bar| (bar.bar, &bar.start))
    }

    /// The row's loaded tick just after an exact time (with `inclusive`, a tick
    /// at the time itself counts), by binary search.
    fn tick_after(&self, division: u64, time: &Ratio, inclusive: bool) -> Option<&Tick> {
        let reached = self.row_ticks(division);
        let index = reached.partition_point(|&index| {
            self.ticks.get(index).is_some_and(|tick| {
                if inclusive {
                    tick.time() < time
                } else {
                    tick.time() <= time
                }
            })
        });
        reached.get(index).and_then(|&tick| self.ticks.get(tick))
    }

    /// The row's loaded tick just before an exact time (with `inclusive`, a
    /// tick at the time itself counts), by binary search.
    fn tick_before(&self, division: u64, time: &Ratio, inclusive: bool) -> Option<&Tick> {
        let reached = self.row_ticks(division);
        let index = reached.partition_point(|&index| {
            self.ticks.get(index).is_some_and(|tick| {
                if inclusive {
                    tick.time() <= time
                } else {
                    tick.time() < time
                }
            })
        });
        index
            .checked_sub(1)
            .and_then(|before| reached.get(before))
            .and_then(|&tick| self.ticks.get(tick))
    }

    /// The spans of a row in one ruler bar: one for each unavailable group the
    /// bar has.
    fn spans_in_bar<'a>(
        &'a self,
        division: u64,
        bar: &'a RulerBar,
    ) -> impl Iterator<Item = UnavailableSpan> + 'a {
        self.unavailable
            .iter()
            .filter(move |group| group.division == division)
            .filter_map(move |group| {
                let (start, end) = Self::group_bounds(bar, group.group)?;
                Some(UnavailableSpan {
                    division,
                    group: group.group,
                    bar: bar.bar,
                    start: start.clone(),
                    end: end.clone(),
                    frames_per_step: group.frames_per_step.clone(),
                })
            })
    }

    /// The row's loaded span that starts just after an exact time (with
    /// `inclusive`, at the time itself too), the earliest of them.
    fn span_after(&self, division: u64, time: &Ratio, inclusive: bool) -> Option<UnavailableSpan> {
        if !self.has_row(division) {
            return None;
        }
        // A span that starts at or after the time ends after it.
        let first = self.ruler.partition_point(|bar| bar.end <= *time);
        self.ruler.get(first..)?.iter().find_map(|bar| {
            self.spans_in_bar(division, bar)
                .filter(|span| {
                    if inclusive {
                        span.start >= *time
                    } else {
                        span.start > *time
                    }
                })
                .min_by(|left, right| left.start.cmp(&right.start))
        })
    }

    /// The row's loaded span that starts just before an exact time (with
    /// `inclusive`, at the time itself too), the latest of them.
    fn span_before(&self, division: u64, time: &Ratio, inclusive: bool) -> Option<UnavailableSpan> {
        if !self.has_row(division) {
            return None;
        }
        let end = self.ruler.partition_point(|bar| {
            if inclusive {
                bar.start <= *time
            } else {
                bar.start < *time
            }
        });
        self.ruler.get(..end)?.iter().rev().find_map(|bar| {
            self.spans_in_bar(division, bar)
                .filter(|span| {
                    if inclusive {
                        span.start <= *time
                    } else {
                        span.start < *time
                    }
                })
                .max_by(|left, right| left.start.cmp(&right.start))
        })
    }

    /// The tick with this identity.
    #[must_use]
    pub fn find(&self, key: &PositionKey) -> Option<&Tick> {
        let order = |tick: &Tick| {
            tick.key()
                .bar()
                .cmp(&key.bar())
                .then(tick.key().span().cmp(&key.span()))
                .then(tick.key().fraction().cmp(key.fraction()))
        };
        // Musical order is time order for a fixed tempo, so a binary search
        // finds it; a scan answers if the order ever differs.
        self.ticks
            .binary_search_by(order)
            .ok()
            .and_then(|index| self.ticks.get(index))
            .filter(|tick| tick.key() == key)
            .or_else(|| self.ticks.iter().find(|tick| tick.key() == key))
    }

    /// The ticks of a row in `[from, to)`, found by binary search on time.
    fn row_between(&self, division: u64, from: &Ratio, to: &Ratio) -> impl Iterator<Item = &Tick> {
        let reached = self.row_ticks(division);
        let time_at = |index: &usize| self.ticks.get(*index).map(Tick::time);
        let start = reached.partition_point(|index| time_at(index).is_some_and(|time| time < from));
        let end = reached.partition_point(|index| time_at(index).is_some_and(|time| time < to));
        reached
            .get(start..end.max(start))
            .unwrap_or(&[])
            .iter()
            .filter_map(|index| self.ticks.get(*index))
    }

    /// The end of the beat span `group` of a ruler bar: the next beat's start,
    /// or the bar's end.
    fn group_bounds(bar: &RulerBar, group: u64) -> Option<(&Ratio, &Ratio)> {
        let index = bar.beats.iter().position(|beat| beat.span == group)?;
        let start = &bar.beats.get(index)?.start;
        let end = bar
            .beats
            .get(index + 1)
            .map_or(&bar.end, |beat| &beat.start);
        Some((start, end))
    }
}

/// A tile that was dropped to make room (W7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eviction {
    /// The dropped tile's key.
    pub key: WindowRequest,
    /// Whether it lay under the visible bars: every other tile was too, so the
    /// key goes into `suppressed` and the rows show the W7 text.
    pub was_in_view: bool,
}

/// The tiles of the current epoch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TileStore {
    tiles: Vec<(Tile, u64)>,
    pinned: Option<Tile>,
    counter: u64,
}

impl TileStore {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The number of unpinned tiles (at most [`MAX_TILES`]).
    #[must_use]
    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    /// Whether there is no tile at all, pinned or not.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty() && self.pinned.is_none()
    }

    /// The keys of the unpinned tiles, oldest use first.
    #[must_use]
    pub fn keys(&self) -> Vec<WindowRequest> {
        let mut stamped: Vec<&(Tile, u64)> = self.tiles.iter().collect();
        stamped.sort_by_key(|(_, used)| *used);
        stamped.iter().map(|(tile, _)| tile.key().clone()).collect()
    }

    /// The pinned selection tile, if any.
    #[must_use]
    pub const fn pinned(&self) -> Option<&Tile> {
        self.pinned.as_ref()
    }

    /// The next value of the logical use counter (never a clock).
    fn stamp(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    /// Stores a tile and stamps it as just used. When this makes a ninth
    /// unpinned tile, drops the one unused for longest: first among the tiles
    /// not under `visible_bars` (first and last bar), otherwise the least
    /// recently used of them all. Never drops the pinned tile and reports
    /// nothing else (no event, no selection change).
    pub fn insert(&mut self, tile: Tile, visible_bars: (u64, u64)) -> Option<Eviction> {
        let used = self.stamp();
        // An answer for a key already held replaces it: the same data again.
        if let Some(held) = self
            .tiles
            .iter_mut()
            .find(|(held, _)| held.key() == tile.key())
        {
            *held = (tile, used);
            return None;
        }
        self.tiles.push((tile, used));
        if self.tiles.len() <= MAX_TILES {
            return None;
        }
        // The newcomer is the most recently used, so it is never the victim.
        let under_view = |tile: &Tile| overlaps(tile, visible_bars.0, visible_bars.1);
        let oldest = |only_out_of_view: bool| {
            self.tiles
                .iter()
                .enumerate()
                .take(self.tiles.len().saturating_sub(1))
                .filter(|(_, (tile, _))| !only_out_of_view || !under_view(tile))
                .min_by_key(|(_, (_, used))| *used)
                .map(|(index, _)| index)
        };
        let (index, was_in_view) = match oldest(true) {
            Some(index) => (index, false),
            None => (oldest(false)?, true),
        };
        let (dropped, _) = self.tiles.remove(index);
        Some(Eviction {
            key: dropped.key().clone(),
            was_in_view,
        })
    }

    /// Holds a tile as the pinned selection tile (replacing the old one).
    pub fn set_pinned(&mut self, tile: Tile) {
        self.pinned = Some(tile);
    }

    /// Drops the pinned tile (the selection is gone).
    pub fn clear_pinned(&mut self) {
        self.pinned = None;
    }

    /// Stamps every unpinned tile covering a visible bar as just used.
    pub fn touch_visible(&mut self, first_bar: u64, last_bar: u64) {
        let mut used = self.counter;
        for (tile, stamp) in &mut self.tiles {
            if overlaps(tile, first_bar, last_bar) {
                used += 1;
                *stamp = used;
            }
        }
        self.counter = used;
    }

    /// Drops every tile, pinned included (a new epoch).
    pub fn clear(&mut self) {
        self.tiles.clear();
        self.pinned = None;
    }

    /// Every tile, the pinned one last.
    fn all(&self) -> impl Iterator<Item = &Tile> {
        self.tiles
            .iter()
            .map(|(tile, _)| tile)
            .chain(self.pinned.iter())
    }

    /// Whether some tile (the pinned one included) covers the bar and holds the
    /// row.
    #[must_use]
    pub fn holds(&self, bar: u64, division: u64) -> bool {
        self.all().any(|tile| tile.holds(bar, division))
    }

    /// Whether some tile covers the bar (and so holds its ruler).
    #[must_use]
    pub fn holds_ruler(&self, bar: u64) -> bool {
        self.all().any(|tile| tile.covers(bar))
    }

    /// The exact bar length `L`, read from any loaded bar.
    #[must_use]
    pub fn bar_length(&self) -> Option<Ratio> {
        self.all().find_map(Tile::bar_length)
    }

    /// The exact length of the shortest beat span of any loaded bar.
    #[must_use]
    pub fn shortest_beat_span(&self) -> Option<Ratio> {
        self.all().find_map(Tile::shortest_beat_span)
    }

    /// The exact start of bar `start_bar` (the range start), derived from any
    /// loaded bar and `L`.
    #[must_use]
    pub fn range_start(&self, start_bar: u64) -> Option<Ratio> {
        self.bar_start(start_bar)
    }

    /// The exact start of any bar, derived from a loaded bar and `L` (every bar
    /// of a fixed tempo and meter has the same exact length), whether or not
    /// the bar itself is loaded.
    #[must_use]
    pub fn bar_start(&self, bar: u64) -> Option<Ratio> {
        let length = self.bar_length()?;
        let (anchor_bar, start) = self.all().find_map(Tile::anchor)?;
        let ahead = Ratio::from_int(i128::from(bar) - i128::from(anchor_bar));
        start.checked_add(&length.checked_mul(&ahead)?)
    }

    /// The loaded ruler bars that touch `[from, to)`, ascending, each once even
    /// when tiles overlap.
    #[must_use]
    pub fn ruler_bars(&self, from: &Ratio, to: &Ratio) -> Vec<&RulerBar> {
        let mut found: Vec<&RulerBar> = self
            .all()
            .flat_map(|tile| tile.ruler().iter())
            .filter(|bar| bar.end > *from && bar.start < *to)
            .collect();
        found.sort_by_key(|bar| bar.bar);
        found.dedup_by_key(|bar| bar.bar);
        found
    }

    /// The number of the bar holding an exact time, from any loaded bar and
    /// `L`; `None` when nothing is loaded or the value cannot be held.
    fn bar_at(&self, time: &Ratio) -> Option<i128> {
        let length = self.bar_length()?;
        let (bar, start) = self.all().find_map(Tile::anchor)?;
        let whole = time.checked_sub(start)?.checked_div(&length)?.floor();
        i128::from(bar).checked_add(whole)
    }

    /// The loaded ticks of a row in `[from, to)`, ascending, each once even
    /// when tiles overlap. Found by binary search.
    #[must_use]
    pub fn visible_ticks(&self, division: u64, from: &Ratio, to: &Ratio) -> Vec<&Tick> {
        let mut found: Vec<&Tick> = self
            .all()
            .flat_map(|tile| tile.row_between(division, from, to))
            .collect();
        found.sort_by(|left, right| left.time().cmp(right.time()));
        found.dedup_by(|left, right| left.time() == right.time());
        found
    }

    /// Whether every bar from `from` to `to` (either order) is held for a row.
    fn row_held_between(&self, division: u64, from: i128, to: i128) -> bool {
        let (low, high) = (from.min(to), from.max(to));
        (low..=high).all(|bar| u64::try_from(bar).is_ok_and(|bar| self.holds(bar, division)))
    }

    /// The loaded tick of a row just after an exact time. A tick that lies
    /// beyond a bar that is not loaded is not the neighbour: `Beyond`.
    #[must_use]
    pub fn tick_after(&self, division: u64, time: &Ratio) -> Neighbour<'_> {
        let candidate = self
            .all()
            .filter_map(|tile| {
                let reached = tile.row_ticks(division);
                let index = reached.partition_point(|&index| {
                    tile.ticks()
                        .get(index)
                        .is_some_and(|tick| tick.time() <= time)
                });
                reached.get(index).and_then(|&tick| tile.ticks().get(tick))
            })
            .min_by(|left, right| left.time().cmp(right.time()));
        self.neighbour(division, time, candidate)
    }

    /// The loaded tick of a row just before an exact time.
    #[must_use]
    pub fn tick_before(&self, division: u64, time: &Ratio) -> Neighbour<'_> {
        let candidate = self
            .all()
            .filter_map(|tile| {
                let reached = tile.row_ticks(division);
                let index = reached.partition_point(|&index| {
                    tile.ticks()
                        .get(index)
                        .is_some_and(|tick| tick.time() < time)
                });
                index
                    .checked_sub(1)
                    .and_then(|before| reached.get(before))
                    .and_then(|&tick| tile.ticks().get(tick))
            })
            .max_by(|left, right| left.time().cmp(right.time()));
        self.neighbour(division, time, candidate)
    }

    /// A candidate neighbour is real only when every bar between the time and
    /// the candidate is loaded for the row; otherwise it lies beyond.
    fn neighbour<'a>(
        &'a self,
        division: u64,
        time: &Ratio,
        candidate: Option<&'a Tick>,
    ) -> Neighbour<'a> {
        let Some(tick) = candidate else {
            return Neighbour::Beyond;
        };
        match self.bar_at(time) {
            Some(from) if self.row_held_between(division, from, i128::from(tick.key().bar())) => {
                Neighbour::Tick(tick)
            }
            _ => Neighbour::Beyond,
        }
    }

    /// The loaded tick with the given identity.
    #[must_use]
    pub fn find(&self, key: &PositionKey) -> Option<&Tick> {
        self.all().find_map(|tile| tile.find(key))
    }

    /// The fixture that answered the **drawn** tile a tick is read from (U7, FS
    /// S3, S4): the first unpinned tile that holds the tick, which is the tile
    /// the session already reads it from. `None` for a live tile and for a tick
    /// only the pinned tile holds: a pinned tile's source is never a label.
    #[must_use]
    pub fn source_of(&self, key: &PositionKey) -> Option<&str> {
        self.tiles
            .iter()
            .map(|(tile, _)| tile)
            .find(|tile| tile.find(key).is_some())
            .and_then(Tile::source)
    }

    /// The bar holding an exact time, clamped to the range's first and last
    /// bar; `None` when nothing is loaded (no bar length to count with).
    #[must_use]
    pub(crate) fn origin_bar(&self, time: &Ratio, range_bars: (u64, u64)) -> Option<u64> {
        let bar = self.bar_at(time)?;
        let clamped = bar.clamp(i128::from(range_bars.0), i128::from(range_bars.1));
        u64::try_from(clamped).ok()
    }

    /// The loaded stop of a row nearest after an exact time, over every tile:
    /// the earlier of the next tick and the next span.
    fn nearest_after(&self, division: u64, time: &Ratio, inclusive: bool) -> Option<StopRef<'_>> {
        let tick = self
            .all()
            .filter_map(|tile| tile.tick_after(division, time, inclusive))
            .min_by(|left, right| left.time().cmp(right.time()));
        let span = self
            .all()
            .filter_map(|tile| tile.span_after(division, time, inclusive))
            .min_by(|left, right| left.start.cmp(&right.start));
        match (tick, span) {
            (Some(tick), Some(span)) if span.start < *tick.time() => Some(StopRef::Span(span)),
            (Some(tick), _) => Some(StopRef::Tick(tick)),
            (None, span) => span.map(StopRef::Span),
        }
    }

    /// The loaded stop of a row nearest before an exact time, over every tile.
    fn nearest_before(&self, division: u64, time: &Ratio, inclusive: bool) -> Option<StopRef<'_>> {
        let tick = self
            .all()
            .filter_map(|tile| tile.tick_before(division, time, inclusive))
            .max_by(|left, right| left.time().cmp(right.time()));
        let span = self
            .all()
            .filter_map(|tile| tile.span_before(division, time, inclusive))
            .max_by(|left, right| left.start.cmp(&right.start));
        match (tick, span) {
            (Some(tick), Some(span)) if span.start > *tick.time() => Some(StopRef::Span(span)),
            (Some(tick), _) => Some(StopRef::Tick(tick)),
            (None, span) => span.map(StopRef::Span),
        }
    }

    /// The neighbouring stop of a row after an exact time (FD N1): strict, or
    /// with `inclusive` a stop at the time itself counts (a status stop's
    /// anchor). Ticks and spans of the loaded tiles are merged in time order.
    /// `range_bars` is the first and last bar of the range. The walk starts at
    /// the origin's own bar and goes toward the range end: the first bar not
    /// held for the row, before the stop or, when there is none, before the
    /// range end, is the answer as `Beyond`. A farther loaded stop is never
    /// returned past a bar that is not held. When the walk reaches the range
    /// end with nothing to find the answer is `RangeEnd`.
    #[must_use]
    pub fn stop_after(
        &self,
        division: u64,
        time: &Ratio,
        inclusive: bool,
        range_bars: (u64, u64),
    ) -> StopSearch<'_> {
        let (_, last) = range_bars;
        let Some(origin) = self.origin_bar(time, range_bars) else {
            return StopSearch::RangeEnd;
        };
        let candidate = self.nearest_after(division, time, inclusive);
        let until = candidate.as_ref().map_or(last, |stop| stop.bar().min(last));
        if let Some(wanted_bar) = (origin..=until).find(|&bar| !self.holds(bar, division)) {
            return StopSearch::Beyond { wanted_bar };
        }
        candidate.map_or(StopSearch::RangeEnd, StopSearch::Stop)
    }

    /// The neighbouring stop of a row before an exact time; the mirror image
    /// of [`Self::stop_after`] (a span is ordered by its start), walking from
    /// the origin's own bar toward the range start.
    #[must_use]
    pub fn stop_before(
        &self,
        division: u64,
        time: &Ratio,
        inclusive: bool,
        range_bars: (u64, u64),
    ) -> StopSearch<'_> {
        let (first, _) = range_bars;
        let Some(origin) = self.origin_bar(time, range_bars) else {
            return StopSearch::RangeEnd;
        };
        let candidate = self.nearest_before(division, time, inclusive);
        let until = candidate
            .as_ref()
            .map_or(first, |stop| stop.bar().max(first));
        if let Some(wanted_bar) = (until..=origin)
            .rev()
            .find(|&bar| !self.holds(bar, division))
        {
            return StopSearch::Beyond { wanted_bar };
        }
        candidate.map_or(StopSearch::RangeEnd, StopSearch::Stop)
    }

    /// The divisions the engine lists for this position, from every tile that
    /// holds it. Tiles hold different row sets, so one tile's list may omit a
    /// row another tile lists.
    #[must_use]
    pub fn reaching(&self, key: &PositionKey) -> Vec<u64> {
        let mut found: Vec<u64> = self
            .all()
            .filter_map(|tile| tile.find(key))
            .flat_map(|tick| tick.divisions().iter().copied())
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The unavailable groups of a row: the beat groups in which its division is
    /// too fine, from the engine's `unavailableSpans`.
    #[must_use]
    pub fn unavailable_groups(&self, division: u64) -> Vec<UnavailableGroup> {
        let mut found: Vec<UnavailableGroup> = Vec::new();
        for group in self
            .all()
            .flat_map(|tile| tile.unavailable().iter())
            .filter(|group| group.division == division)
        {
            if !found.iter().any(|known| known.group == group.group) {
                found.push(group.clone());
            }
        }
        found.sort_by_key(|group| group.group);
        found
    }

    /// The unavailable spans of a row that intersect `[from, to)`, ascending.
    #[must_use]
    pub fn unavailable_spans(
        &self,
        division: u64,
        from: &Ratio,
        to: &Ratio,
    ) -> Vec<UnavailableSpan> {
        let mut found: Vec<UnavailableSpan> = Vec::new();
        for tile in self.all() {
            for group in tile.unavailable().iter().filter(|g| g.division == division) {
                for bar in tile.ruler() {
                    let Some((start, end)) = Tile::group_bounds(bar, group.group) else {
                        continue;
                    };
                    if start >= to || end <= from {
                        continue;
                    }
                    let known = found
                        .iter()
                        .any(|span| span.bar == bar.bar && span.group == group.group);
                    if !known {
                        found.push(UnavailableSpan {
                            division,
                            group: group.group,
                            bar: bar.bar,
                            start: start.clone(),
                            end: end.clone(),
                            frames_per_step: group.frames_per_step.clone(),
                        });
                    }
                }
            }
        }
        found.sort_by(|left, right| left.start.cmp(&right.start));
        found
    }
}

/// Whether a tile covers any bar from `first` to `last`.
fn overlaps(tile: &Tile, first: u64, last: u64) -> bool {
    tile.bar_count() > 0 && tile.first_bar() <= last && tile.key().last_bar() >= first
}
