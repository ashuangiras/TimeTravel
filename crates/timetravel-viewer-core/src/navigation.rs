//! `TickFocus` and `Selection`, the keyboard model and click hit testing
//! (BR7.8, BR7.9).
//!
//! The browser's own keyboard focus (whether the timeline holds it), the stored
//! tick focus and the selection are three separate things. Moving the tick
//! focus never changes the selection; a click that selects also moves the tick
//! focus. A tick is visible in the viewport's half-open interval.

use crate::grid::{DisplayedGrid, PositionKey};
use crate::viewport::Viewport;

/// How near a click must be to a tick to select it, in CSS pixels (BR7.8).
pub const CLICK_TOLERANCE_PX: f64 = 8.0;

/// The keys the timeline handles in U1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Previous visible tick of the focused row.
    Left,
    /// Next visible tick of the focused row.
    Right,
    /// The row above.
    Up,
    /// The row below.
    Down,
    /// Selects the focused tick.
    Enter,
}

/// The tick the keyboard cursor rests on: a row and a position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickFocus {
    /// The row, as an index into the fixed row set.
    pub row: usize,
    /// The focused tick's identity.
    pub key: PositionKey,
}

/// The one selected position and every division that reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// The selected tick's identity.
    pub key: PositionKey,
    /// Every division that reaches the position, ascending.
    pub divisions: Vec<u64>,
}

/// Tick focus, selection and whether the timeline holds the browser's focus.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Navigation {
    focus: Option<TickFocus>,
    selection: Option<Selection>,
    timeline_has_focus: bool,
}

/// The visible ticks of a row, as indexes into the grid's ticks, ascending.
fn visible_in_row(grid: &DisplayedGrid, viewport: &Viewport, row: usize) -> Vec<usize> {
    grid.row_ticks(row)
        .iter()
        .copied()
        .filter(|&index| {
            grid.ticks()
                .get(index)
                .is_some_and(|tick| viewport.contains(tick.time()))
        })
        .collect()
}

fn focus_on(grid: &DisplayedGrid, row: usize, index: usize) -> Option<TickFocus> {
    grid.ticks().get(index).map(|tick| TickFocus {
        row,
        key: tick.key().clone(),
    })
}

/// The nearest visible tick of a row within [`CLICK_TOLERANCE_PX`] of `x` (a
/// pixel inside a track of `track_width`), the earlier one on a tie.
#[must_use]
pub fn hit_test(
    grid: &DisplayedGrid,
    viewport: &Viewport,
    row: usize,
    x: f64,
    track_width: f64,
) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for index in visible_in_row(grid, viewport, row) {
        let Some(tick) = grid.ticks().get(index) else {
            continue;
        };
        let distance = (viewport.x(tick.time(), track_width) - x).abs();
        // Strictly nearer wins, so on a tie the earlier tick is kept.
        if distance <= CLICK_TOLERANCE_PX && best.is_none_or(|(_, nearest)| distance < nearest) {
            best = Some((index, distance));
        }
    }
    best.map(|(index, _)| index)
}

impl Navigation {
    /// The stored tick focus.
    #[must_use]
    pub const fn focus(&self) -> Option<&TickFocus> {
        self.focus.as_ref()
    }

    /// The selection.
    #[must_use]
    pub const fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }

    /// Whether the timeline holds the browser's keyboard focus.
    #[must_use]
    pub const fn timeline_has_focus(&self) -> bool {
        self.timeline_has_focus
    }

    /// The timeline holds the browser's focus while there is no grid to focus a
    /// tick in. The first grid then puts the tick focus on its first tick
    /// (BR7.4).
    pub fn hold_focus_without_grid(&mut self) {
        self.timeline_has_focus = true;
    }

    /// The first visible tick of the first row that has one: frame 0 on 1/2.
    fn first_of_first_row(grid: &DisplayedGrid, viewport: &Viewport) -> Option<TickFocus> {
        (0..crate::grid::ROW_DIVISIONS.len()).find_map(|row| {
            let first = *visible_in_row(grid, viewport, row).first()?;
            focus_on(grid, row, first)
        })
    }

    /// The stored focus, as a row and a tick index, if its tick still exists.
    fn focused_index(&self, grid: &DisplayedGrid) -> Option<(usize, usize)> {
        let focus = self.focus.as_ref()?;
        Some((focus.row, grid.find(&focus.key)?))
    }

    /// Applies the focus rule: keep a visible stored tick focus, else move it
    /// to the first visible tick of its row, else (none stored) take the first
    /// visible tick of the first row.
    fn settle_focus(&mut self, grid: &DisplayedGrid, viewport: &Viewport) {
        let settled = match self.focused_index(grid) {
            Some((row, index)) => {
                let visible = visible_in_row(grid, viewport, row);
                if visible.contains(&index) {
                    return;
                }
                visible
                    .first()
                    .and_then(|&first| focus_on(grid, row, first))
                    .or_else(|| Self::first_of_first_row(grid, viewport))
            }
            None => Self::first_of_first_row(grid, viewport),
        };
        self.focus = settled;
    }

    /// The timeline gained the browser's keyboard focus (Tab, Shift+Tab or a
    /// click). Does nothing if it already held it.
    pub fn focus_gained(&mut self, grid: &DisplayedGrid, viewport: &Viewport) {
        if self.timeline_has_focus {
            return;
        }
        self.timeline_has_focus = true;
        self.settle_focus(grid, viewport);
    }

    /// The timeline lost the browser's focus: the stored tick focus and the
    /// selection are kept.
    pub fn focus_lost(&mut self) {
        self.timeline_has_focus = false;
    }

    /// Handles a key while the timeline has focus. Returns whether the key was
    /// handled (so the page can stop its default action).
    pub fn key(&mut self, key: Key, grid: &DisplayedGrid, viewport: &Viewport) -> bool {
        let Some((row, index)) = self.focused_index(grid) else {
            // Nothing is focused yet: the first key lands on the first tick.
            self.settle_focus(grid, viewport);
            return self.focus.is_some();
        };
        match key {
            Key::Left | Key::Right => self.move_along(key, row, index, grid, viewport),
            Key::Up | Key::Down => self.move_between(key, row, index, grid, viewport),
            Key::Enter => self.select(index, grid),
        }
        true
    }

    fn move_along(
        &mut self,
        key: Key,
        row: usize,
        index: usize,
        grid: &DisplayedGrid,
        viewport: &Viewport,
    ) {
        let visible = visible_in_row(grid, viewport, row);
        let Some(at) = visible.iter().position(|&candidate| candidate == index) else {
            return;
        };
        let target = match key {
            Key::Left => at.checked_sub(1),
            _ => at.checked_add(1),
        };
        if let Some(&next) = target.and_then(|slot| visible.get(slot)) {
            self.focus = focus_on(grid, row, next).or(self.focus.take());
        }
    }

    fn move_between(
        &mut self,
        key: Key,
        row: usize,
        index: usize,
        grid: &DisplayedGrid,
        viewport: &Viewport,
    ) {
        let target_row = match key {
            Key::Up => row.checked_sub(1),
            _ => row.checked_add(1),
        };
        let Some(target_row) =
            target_row.filter(|&candidate| candidate < crate::grid::ROW_DIVISIONS.len())
        else {
            return;
        };
        let visible = visible_in_row(grid, viewport, target_row);
        // The same exact position if the new row has it, else its first tick.
        let landing = visible
            .iter()
            .copied()
            .find(|&candidate| candidate == index)
            .or_else(|| visible.first().copied());
        if let Some(landing) = landing {
            self.focus = focus_on(grid, target_row, landing).or(self.focus.take());
        }
    }

    fn select(&mut self, index: usize, grid: &DisplayedGrid) {
        if let Some(tick) = grid.ticks().get(index) {
            self.selection = Some(Selection {
                key: tick.key().clone(),
                divisions: tick.divisions().to_vec(),
            });
        }
    }

    /// After a zoom: the selection is kept, and the tick focus is kept if its
    /// tick is still visible, otherwise it moves to the first visible tick of
    /// its row.
    pub fn zoomed(&mut self, grid: &DisplayedGrid, viewport: &Viewport) {
        if self.focus.is_some() {
            self.settle_focus(grid, viewport);
        }
    }

    /// A click at `x` (a pixel inside a track of `track_width`) on `row`, or on
    /// no row. The timeline takes the browser's focus; the tick nearest within
    /// the tolerance becomes the selection and the tick focus. Returns the
    /// selected tick's index, or `None` when nothing was near enough.
    pub fn click(
        &mut self,
        row: Option<usize>,
        x: f64,
        track_width: f64,
        grid: &DisplayedGrid,
        viewport: &Viewport,
    ) -> Option<usize> {
        self.focus_gained(grid, viewport);
        let row = row?;
        let index = hit_test(grid, viewport, row, x, track_width)?;
        self.select(index, grid);
        self.focus = focus_on(grid, row, index).or(self.focus.take());
        Some(index)
    }

    /// A successful answer to a changed request: the selection is cleared and
    /// the tick focus reset, without moving the browser's focus. If the
    /// timeline holds that focus, the tick focus goes straight to the first
    /// visible tick of the first row; otherwise there is none until the
    /// timeline next gains the focus.
    pub fn reset(&mut self, grid: &DisplayedGrid, viewport: &Viewport) {
        self.selection = None;
        self.focus = None;
        if self.timeline_has_focus {
            self.focus = Self::first_of_first_row(grid, viewport);
        }
    }

    /// The grid was cleared or replaced by an unreadable one: forget the state.
    pub fn clear(&mut self) {
        self.selection = None;
        self.focus = None;
    }
}
