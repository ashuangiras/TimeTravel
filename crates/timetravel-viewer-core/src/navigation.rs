//! `TickFocus` and `Selection`, the keyboard model and click hit testing
//! (BR7.8, BR7.9).
//!
//! The browser's own keyboard focus (whether the timeline holds it), the stored
//! tick focus and the selection are three separate things. Moving the tick
//! focus never changes the selection; a click that selects also moves the tick
//! focus. A tick is visible in the viewport's half-open interval.
//!
//! This is the **interim port** of U1's navigation onto the read model (a
//! trait over the loaded tiles, `session.rs`): behaviour is unchanged, a key
//! moves only to a tick the read model gives for the visible span, and a
//! neighbour outside the loaded tiles is `Beyond`, which means no move. U6
//! replaces this module with its own design.

use crate::grid::{PositionKey, Tick};
use crate::membership::MembershipState;
use crate::session::ReadModel;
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

/// The visible ticks of a row (by its position in the row list), ascending.
fn visible_in_row<'a>(model: &'a dyn ReadModel, viewport: &Viewport, row: usize) -> Vec<&'a Tick> {
    model.rows().get(row).map_or_else(Vec::new, |&division| {
        model.visible_ticks(division, viewport)
    })
}

fn focus_on(row: usize, tick: &Tick) -> TickFocus {
    TickFocus {
        row,
        key: tick.key().clone(),
    }
}

/// The nearest visible tick of a row within [`CLICK_TOLERANCE_PX`] of `x` (a
/// pixel inside a track of `track_width`), the earlier one on a tie.
#[must_use]
pub fn hit_test<'a>(
    model: &'a dyn ReadModel,
    viewport: &Viewport,
    row: usize,
    x: f64,
    track_width: f64,
) -> Option<&'a Tick> {
    let mut best: Option<(&Tick, f64)> = None;
    for tick in visible_in_row(model, viewport, row) {
        let distance = (viewport.x(tick.time(), track_width) - x).abs();
        // Strictly nearer wins, so on a tie the earlier tick is kept.
        if distance <= CLICK_TOLERANCE_PX && best.is_none_or(|(_, nearest)| distance < nearest) {
            best = Some((tick, distance));
        }
    }
    best.map(|(tick, _)| tick)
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
    fn first_of_first_row(model: &dyn ReadModel, viewport: &Viewport) -> Option<TickFocus> {
        (0..model.rows().len()).find_map(|row| {
            let first = *visible_in_row(model, viewport, row).first()?;
            Some(focus_on(row, first))
        })
    }

    /// The stored focus, as a row and its tick, if the tick is still loaded.
    fn focused<'a>(&self, model: &'a dyn ReadModel) -> Option<(usize, &'a Tick)> {
        let focus = self.focus.as_ref()?;
        Some((focus.row, model.tick(&focus.key)?))
    }

    /// Applies the focus rule: keep a visible stored tick focus, else move it
    /// to the first visible tick of its row, else (none stored) take the first
    /// visible tick of the first row.
    fn settle_focus(&mut self, model: &dyn ReadModel, viewport: &Viewport) {
        let settled = match self.focused(model) {
            Some((row, tick)) => {
                let visible = visible_in_row(model, viewport, row);
                if visible
                    .iter()
                    .any(|candidate| candidate.key() == tick.key())
                {
                    return;
                }
                visible
                    .first()
                    .map(|&first| focus_on(row, first))
                    .or_else(|| Self::first_of_first_row(model, viewport))
            }
            None => Self::first_of_first_row(model, viewport),
        };
        self.focus = settled;
    }

    /// The timeline gained the browser's keyboard focus (Tab, Shift+Tab or a
    /// click). Does nothing if it already held it.
    pub fn focus_gained(&mut self, model: &dyn ReadModel, viewport: &Viewport) {
        if self.timeline_has_focus {
            return;
        }
        self.timeline_has_focus = true;
        self.settle_focus(model, viewport);
    }

    /// The timeline lost the browser's focus: the stored tick focus and the
    /// selection are kept.
    pub fn focus_lost(&mut self) {
        self.timeline_has_focus = false;
    }

    /// Handles a key while the timeline has focus. Returns whether the key was
    /// handled (so the page can stop its default action).
    pub fn key(&mut self, key: Key, model: &dyn ReadModel, viewport: &Viewport) -> bool {
        let Some((row, tick)) = self.focused(model) else {
            // Nothing is focused yet: the first key lands on the first tick.
            self.settle_focus(model, viewport);
            return self.focus.is_some();
        };
        match key {
            Key::Left | Key::Right => self.move_along(key, row, tick, model, viewport),
            Key::Up | Key::Down => self.move_between(key, row, tick, model, viewport),
            Key::Enter => self.select(tick),
        }
        true
    }

    fn move_along(
        &mut self,
        key: Key,
        row: usize,
        current: &Tick,
        model: &dyn ReadModel,
        viewport: &Viewport,
    ) {
        let visible = visible_in_row(model, viewport, row);
        let Some(at) = visible
            .iter()
            .position(|candidate| candidate.key() == current.key())
        else {
            return;
        };
        let target = match key {
            Key::Left => at.checked_sub(1),
            _ => at.checked_add(1),
        };
        // A neighbour that is not visible (outside the loaded tiles it is
        // `Beyond`) is no move.
        if let Some(&next) = target.and_then(|slot| visible.get(slot)) {
            self.focus = Some(focus_on(row, next));
        }
    }

    fn move_between(
        &mut self,
        key: Key,
        row: usize,
        current: &Tick,
        model: &dyn ReadModel,
        viewport: &Viewport,
    ) {
        let target_row = match key {
            Key::Up => row.checked_sub(1),
            _ => row.checked_add(1),
        };
        let Some(target_row) = target_row.filter(|&candidate| candidate < model.rows().len())
        else {
            return;
        };
        let visible = visible_in_row(model, viewport, target_row);
        // The same exact position if the new row has it, else its first tick.
        let landing = visible
            .iter()
            .copied()
            .find(|candidate| candidate.key() == current.key())
            .or_else(|| visible.first().copied());
        if let Some(landing) = landing {
            self.focus = Some(focus_on(target_row, landing));
        }
    }

    fn select(&mut self, tick: &Tick) {
        self.selection = Some(Selection {
            key: tick.key().clone(),
            divisions: tick.divisions().to_vec(),
        });
    }

    /// After a zoom: the selection is kept, and the tick focus is kept if its
    /// tick is still visible, otherwise it moves to the first visible tick of
    /// its row.
    pub fn zoomed(&mut self, model: &dyn ReadModel, viewport: &Viewport) {
        if self.focus.is_some() {
            self.settle_focus(model, viewport);
        }
    }

    /// A click at `x` (a pixel inside a track of `track_width`) on `row`, or on
    /// no row. The timeline takes the browser's focus; the tick nearest within
    /// the tolerance becomes the selection and the tick focus. Returns the
    /// selected tick's identity, or `None` when nothing was near enough.
    pub fn click(
        &mut self,
        row: Option<usize>,
        x: f64,
        track_width: f64,
        model: &dyn ReadModel,
        viewport: &Viewport,
    ) -> Option<PositionKey> {
        self.focus_gained(model, viewport);
        let row = row?;
        let tick = hit_test(model, viewport, row, x, track_width)?;
        self.select(tick);
        self.focus = Some(focus_on(row, tick));
        Some(tick.key().clone())
    }

    /// A click that found a loaded tick (the hit test of T12 has run once and
    /// published it): the timeline takes the browser's focus, the tick becomes
    /// the selection and the tick focus, as U1's click did. Returns whether the
    /// tick was found in this row.
    pub fn click_tick(
        &mut self,
        row: usize,
        key: &PositionKey,
        model: &dyn ReadModel,
        viewport: &Viewport,
    ) -> bool {
        self.focus_gained(model, viewport);
        let Some(tick) = model
            .tick(key)
            .filter(|tick| model.rows().get(row).is_some_and(|&d| tick.reaches(d)))
        else {
            return false;
        };
        self.select(tick);
        self.focus = Some(focus_on(row, tick));
        true
    }

    /// A successful answer to a changed request: the selection is cleared and
    /// the tick focus reset, without moving the browser's focus. If the
    /// timeline holds that focus, the tick focus goes straight to the first
    /// visible tick of the first row; otherwise there is none until the
    /// timeline next gains the focus.
    pub fn reset(&mut self, model: &dyn ReadModel, viewport: &Viewport) {
        self.selection = None;
        self.focus = None;
        if self.timeline_has_focus {
            self.focus = Self::first_of_first_row(model, viewport);
        }
    }

    /// The grid was cleared or replaced by an unreadable one: forget the state.
    pub fn clear(&mut self) {
        self.selection = None;
        self.focus = None;
    }

    /// A row was removed from the list; `index` is its place in the rows as
    /// they were before. This is the interim rule of Bolt 5 (U6 decides the
    /// real one, FD R4): the tick focus follows the rows (it moves to the row
    /// that took the removed row's place, at the same exact position if that
    /// row has it, else to its first visible tick, else to the row before), and
    /// the selection is cleared only when the engine's lists, which the loaded
    /// tick carries, say that no remaining row reaches it. A selection whose
    /// tick is not loaded is kept: there is no evidence to clear it on. Returns
    /// whether the selection was cleared.
    pub fn row_removed(
        &mut self,
        index: usize,
        model: &dyn ReadModel,
        viewport: &Viewport,
    ) -> bool {
        if let Some(focus) = self.focus.clone() {
            self.focus = if focus.row < index {
                Some(focus)
            } else if focus.row > index {
                Some(TickFocus {
                    row: focus.row - 1,
                    key: focus.key,
                })
            } else {
                let rows = model.rows().len();
                let landing_row = if index < rows {
                    Some(index)
                } else {
                    index.checked_sub(1)
                };
                landing_row.and_then(|row| {
                    let visible = visible_in_row(model, viewport, row);
                    let landing = visible
                        .iter()
                        .copied()
                        .find(|candidate| candidate.key() == &focus.key)
                        .or_else(|| visible.first().copied())?;
                    Some(focus_on(row, landing))
                })
            };
        }
        let cleared = self.decide_selection(model);
        if !cleared && let Some(selection) = self.selection.as_mut() {
            let reaching = model.membership(&selection.key);
            if !reaching.is_empty() {
                selection.divisions = reaching;
            }
        }
        cleared
    }

    /// What the engine's own lists say about the selected position and the rows
    /// now shown (FD R4): `None` when no selection or its tick is not loaded
    /// (no evidence either way).
    #[must_use]
    pub fn evidence(&self, model: &dyn ReadModel) -> Option<Evidence> {
        let selection = self.selection.as_ref()?;
        let tick = model.tick(&selection.key)?;
        let bar = selection.key.bar();
        let reaching = model.membership(&selection.key);
        let mut unchecked = Vec::new();
        for division in model.rows() {
            if tick.reaches(division)
                || reaching.contains(&division)
                || model.membership_state(&selection.key, division) == MembershipState::Reaches
            {
                return Some(Evidence::Reaches);
            }
            let known = model.loaded(division, bar)
                || model.membership_state(&selection.key, division)
                    == MembershipState::DoesNotReach;
            if !known {
                unchecked.push(division);
            }
        }
        Some(if unchecked.is_empty() {
            Evidence::NoneReach
        } else {
            Evidence::Unchecked(unchecked)
        })
    }

    /// The interim selection rule (FD R4): the selection is cleared only when
    /// the engine's evidence says that no shown row reaches it; with a row not
    /// yet checked and none reaching it is retained as unverified. Returns
    /// whether it was cleared.
    pub fn decide_selection(&mut self, model: &dyn ReadModel) -> bool {
        let cleared = self.evidence(model) == Some(Evidence::NoneReach);
        if cleared {
            self.selection = None;
        }
        cleared
    }
}

/// What the engine's lists say about the selected position for the rows shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evidence {
    /// At least one shown row reaches the position.
    Reaches,
    /// Every shown row is known not to reach it.
    NoneReach,
    /// None is known to reach it and these rows could not be checked.
    Unchecked(Vec<u64>),
}
