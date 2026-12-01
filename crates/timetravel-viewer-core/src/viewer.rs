//! `ViewerState`: the settings, the grid session, the viewport and the
//! navigation put together, with the rules that reach across them (BR7.4).
//!
//! The Leptos interface holds one of these, forwards what the person does to
//! it and draws what it says. Nothing here touches a browser.

use crate::grid::DisplayedGrid;
use crate::inspector::{Readout, readout};
use crate::layout::Layout;
use crate::message::Message;
use crate::navigation::{Key, Navigation};
use crate::session::{Answered, Bridge, BridgeAnswer, Effect, GridSession, Press, Submission};
use crate::settings::SettingsDraft;
use crate::viewport::Viewport;

/// Everything the viewer knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ViewerState {
    /// What is typed into the settings bar.
    pub settings: SettingsDraft,
    session: GridSession,
    viewport: Option<Viewport>,
    navigation: Navigation,
}

impl ViewerState {
    /// The viewer as it opens: pre-filled settings, no grid, nothing selected
    /// and no engine call (BR7.1).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The grid session.
    #[must_use]
    pub const fn session(&self) -> &GridSession {
        &self.session
    }

    /// The displayed grid, if any.
    #[must_use]
    pub const fn grid(&self) -> Option<&DisplayedGrid> {
        self.session.displayed()
    }

    /// The viewport, once there is a grid.
    #[must_use]
    pub const fn viewport(&self) -> Option<&Viewport> {
        self.viewport.as_ref()
    }

    /// The tick focus and the selection.
    #[must_use]
    pub const fn navigation(&self) -> &Navigation {
        &self.navigation
    }

    /// The one status line.
    #[must_use]
    pub const fn status(&self) -> Option<&Message> {
        self.session.line()
    }

    /// The inspector's content.
    #[must_use]
    pub fn readout(&self) -> Readout {
        readout(self.grid(), &self.navigation)
    }

    /// Update grid was pressed: the request to send through the bridge, or
    /// `None` when a settings problem or a latched failure is shown instead.
    pub fn update_grid(&mut self) -> Option<Submission> {
        match self.session.press(&self.settings) {
            Press::Send(submission) => Some(*submission),
            Press::NotSent => None,
        }
    }

    /// An answer arrived for press `sequence`. A successful answer to a changed
    /// request clears the selection, resets the tick focus and returns the
    /// viewport to Fit range, without moving the browser's keyboard focus; an
    /// error, a stale answer or an answer to an identical request changes none
    /// of them.
    pub fn receive(&mut self, sequence: u64, answer: BridgeAnswer) -> Answered {
        let answered = self.session.answer(sequence, answer);
        if let Effect::GridReplaced { request_changed } = answered.effect
            && let Some(grid) = self.session.displayed()
            && (request_changed || self.viewport.is_none())
        {
            let viewport = Viewport::fit(grid);
            self.navigation.reset(grid, &viewport);
            self.viewport = Some(viewport);
        }
        answered
    }

    /// Presses Update grid, calls the bridge and applies its answer at once
    /// (for a bridge that answers synchronously, and for tests).
    pub fn submit(&mut self, bridge: &mut dyn Bridge) -> Option<Answered> {
        let submission = self.update_grid()?;
        let answer = bridge.call(&submission.text);
        Some(self.receive(submission.sequence, answer))
    }

    /// Zoom in: halves the visible span. The selection is kept.
    pub fn zoom_in(&mut self) {
        self.zoom(Viewport::zoom_in);
    }

    /// Zoom out: doubles the visible span. The selection is kept.
    pub fn zoom_out(&mut self) {
        self.zoom(Viewport::zoom_out);
    }

    /// Fit range: shows the whole range. The selection is kept.
    pub fn fit_range(&mut self) {
        self.zoom(Viewport::fit_range);
    }

    fn zoom(&mut self, change: fn(&mut Viewport)) {
        if let (Some(grid), Some(viewport)) = (self.session.displayed(), self.viewport.as_mut()) {
            change(viewport);
            self.navigation.zoomed(grid, viewport);
        }
    }

    /// The timeline gained the browser's keyboard focus.
    pub fn focus_gained(&mut self) {
        match (self.session.displayed(), self.viewport.as_ref()) {
            (Some(grid), Some(viewport)) => self.navigation.focus_gained(grid, viewport),
            // No grid yet: remember only that the timeline holds the focus, so
            // the first grid puts the tick focus on frame 0 of the first row.
            _ => self.navigation.hold_focus_without_grid(),
        }
    }

    /// The timeline lost the browser's keyboard focus.
    pub fn focus_lost(&mut self) {
        self.navigation.focus_lost();
    }

    /// A key pressed while the timeline has focus. Returns whether it was
    /// handled (so the page can stop its default action).
    pub fn key(&mut self, key: Key) -> bool {
        match (self.session.displayed(), self.viewport.as_ref()) {
            (Some(grid), Some(viewport)) => self.navigation.key(key, grid, viewport),
            _ => false,
        }
    }

    /// A click at a canvas position. Returns the selected tick's index, or
    /// `None` when nothing was near enough (or there is no grid).
    pub fn click_at(&mut self, canvas_x: f64, canvas_y: f64, layout: &Layout) -> Option<usize> {
        let (grid, viewport) = (self.session.displayed()?, self.viewport.as_ref()?);
        let track_x = layout.track_x(canvas_x);
        let row = track_x.and(layout.row_at(canvas_y));
        self.navigation.click(
            row,
            track_x.unwrap_or(f64::NAN),
            layout.track_width,
            grid,
            viewport,
        )
    }
}
