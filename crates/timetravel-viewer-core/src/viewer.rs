//! `ViewerState`: the settings, the grid session and the navigation put
//! together, with the rules that reach across them (BR7.4).
//!
//! The Leptos interface holds one of these, forwards what the person does to
//! it and draws what it says. Nothing here touches a browser.
//!
//! This is the **interim arrangement** of Bolt 5 (FD "Existing U1 behaviour
//! that changes"): U1's `Navigation` and `ViewerState` read the loaded tiles
//! through the session's read model, with U1's behaviour kept and no key
//! behaviour added. The selection is decided here only as U1 did (a changed
//! request clears it, an unchanged one keeps it); U6 replaces this with its
//! own design.

use crate::board::MessageBoard;
use crate::bridge_gate::RequestKind;
use crate::drawing_plan::{DrawingInput, DrawingPlan, Shape, drawing_plan};
use crate::grid::PositionKey;
use crate::hit::{Hit, HitInput, WheelStep, canvas_hit_test};
use crate::inspector::{Readout, readout};
use crate::layout::Layout;
use crate::message::{Message, texts};
use crate::navigation::{Evidence, Key, Navigation};
use crate::planner::{Plan, RowState};
use crate::ratio::Ratio;
use crate::rows::{RemoveFocus, focus_after_remove};
use crate::session::{
    AddOutcome, Answered, Applied, Bridge, BridgeAnswer, Disposition, Effect, Event, GridSession,
    Outgoing, ReadModel, Received, RemoveOutcome, UpdateStart,
};
use crate::settings::{SettingsDraft, SettingsField};
use crate::tiles::TickRef;
use crate::viewport::{Viewport, Zoom};

/// A row of the row list as the page shows it: the label, the Remove control's
/// accessible name and the words for the row's state (FD T1, R5; frontend
/// components, RowLabels).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowLabel {
    /// The division.
    pub division: u64,
    /// The visible label, "1/5 beat".
    pub text: String,
    /// The Remove button's accessible name, "Remove 1/5 beat row".
    pub remove_name: String,
    /// The words for the row's state over the view (the same words as on the
    /// canvas), empty when the row shows ticks.
    pub description: String,
}

/// Everything the viewer knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ViewerState {
    /// What is typed into the settings bar.
    pub settings: SettingsDraft,
    session: GridSession,
    navigation: Navigation,
    board: MessageBoard,
    invalid_field: Option<SettingsField>,
    focus_after_remove: Option<RemoveFocus>,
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

    /// The viewport, once there is a grid.
    #[must_use]
    pub const fn viewport(&self) -> Option<&Viewport> {
        self.session.viewport()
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

    /// What the polite status region and the alert region show (FD M1).
    #[must_use]
    pub const fn board(&self) -> &MessageBoard {
        &self.board
    }

    /// The field Update grid found invalid last time (S1): focus goes to it and
    /// it carries the "Problem:" marker. `None` once an Update grid is
    /// accepted.
    #[must_use]
    pub const fn invalid_field(&self) -> Option<SettingsField> {
        self.invalid_field
    }

    /// Whether an Update grid is pending: the button then reads "Updating ...".
    #[must_use]
    pub fn update_pending(&self) -> bool {
        self.session.update_pending()
    }

    /// The text of Update grid.
    #[must_use]
    pub fn update_button_text(&self) -> String {
        if self.update_pending() {
            texts::updating_button()
        } else {
            "Update grid".to_owned()
        }
    }

    /// Takes in the messages the session has added since the board last looked.
    fn refresh_board(&mut self) {
        self.board.refresh(self.session.messages());
    }

    /// The inspector's content.
    #[must_use]
    pub fn readout(&self) -> Readout {
        let model = self.viewport().map(|_| &self.session as &dyn ReadModel);
        readout(model, &self.navigation)
    }

    /// The rows as the page lists them (committed rows only: a tentative row
    /// is not shown until its fetch succeeds, R2), each with the words for its
    /// state.
    #[must_use]
    pub fn row_labels(&self) -> Vec<RowLabel> {
        let plan = self.session.plan();
        let unchecked = self.unchecked_rows();
        self.session
            .row_list()
            .committed()
            .iter()
            .map(|&division| {
                let mut words: Vec<String> = Vec::new();
                let segments = plan
                    .rows
                    .iter()
                    .find(|row| row.division == division)
                    .map_or(&[][..], |row| row.segments.as_slice());
                for segment in segments {
                    let text = match &segment.state {
                        RowState::Ticks => {
                            for text in self.unavailable_words(division, segment) {
                                if !words.contains(&text) {
                                    words.push(text);
                                }
                            }
                            continue;
                        }
                        RowState::Dense => texts::dense(),
                        RowState::Waiting => texts::waiting(),
                        RowState::LoadFailed => texts::load_failed(),
                        RowState::OverBudget { text, .. } => text.clone(),
                    };
                    if !words.contains(&text) {
                        words.push(text);
                    }
                }
                if unchecked.contains(&division) {
                    words.push(texts::row_unverified());
                }
                RowLabel {
                    division,
                    text: format!("1/{division} beat"),
                    remove_name: format!("Remove 1/{division} beat row"),
                    description: words.join(" "),
                }
            })
            .collect()
    }

    /// The track width the view uses has changed (or is first known).
    pub fn set_track_width(&mut self, width: u32) {
        self.session.set_track_width(width);
        self.refresh_board();
    }

    /// The track width the view uses, in whole CSS pixels.
    #[must_use]
    pub const fn track_width(&self) -> u32 {
        self.session.track_width()
    }

    /// Whether the view is at the single-frame floor (T7): the inset shows.
    #[must_use]
    pub fn at_floor(&self) -> bool {
        self.viewport().is_some_and(Viewport::at_floor)
    }

    /// The canvas geometry for the rows shown now (the height follows the
    /// number of rows, 0 to 12, and the inset at the floor; the track follows
    /// the canvas's real width).
    #[must_use]
    pub fn layout(&self) -> Layout {
        let track = match self.session.track_width() {
            0 => Layout::STANDARD.track_width,
            width => f64::from(width),
        };
        Layout {
            track_width: track,
            ..Layout::STANDARD
        }
        .with_rows(self.session.row_list().committed().len())
        .with_inset(self.at_floor())
    }

    /// The plan of the committed rows only (a tentative row is not shown, R2).
    fn shown_plan(&self) -> Plan {
        let mut plan = self.session.plan();
        let committed = self.session.row_list().committed();
        plan.rows.retain(|row| committed.contains(&row.division));
        plan
    }

    /// The selected tick as the drawing and the pin read it: the engine's
    /// coordinate and the shown row the marker sits on (the focused row when
    /// the focus is on this tick, else the first row that reaches it).
    fn selected_ref(&self) -> Option<TickRef> {
        let selection = self.navigation.selection()?;
        let committed = self.session.row_list().committed();
        let focused = self
            .navigation
            .focus()
            .filter(|focus| focus.key == selection.key)
            .and_then(|focus| committed.get(focus.row).copied())
            .filter(|division| selection.divisions.contains(division));
        let division = focused.or_else(|| {
            selection
                .divisions
                .iter()
                .copied()
                .find(|division| committed.contains(division))
        })?;
        Some(TickRef {
            coordinate: selection.key.clone(),
            division: u32::try_from(division).ok()?,
        })
    }

    /// The selected tick as the session pins it (W4): while the selection is
    /// retained as unverified no shown row may reach it, yet its bar's tile and
    /// the membership queries are still needed to decide it again.
    fn pinned_ref(&self) -> Option<TickRef> {
        self.selected_ref().or_else(|| {
            let selection = self.navigation.selection()?;
            let division = *self.session.row_list().committed().first()?;
            Some(TickRef {
                coordinate: selection.key.clone(),
                division: u32::try_from(division).ok()?,
            })
        })
    }

    /// The focused tick as the drawing reads it.
    fn focused_ref(&self) -> Option<TickRef> {
        let focus = self.navigation.focus()?;
        let division = *self.session.row_list().committed().get(focus.row)?;
        Some(TickRef {
            coordinate: focus.key.clone(),
            division: u32::try_from(division).ok()?,
        })
    }

    /// The drawing plan for the state (FD T1 to T11): everything the page
    /// draws. The selected tick is marked on every shown row that reaches it,
    /// as U1 drew it, until U6 replaces the interim arrangement.
    #[must_use]
    pub fn drawing(&self) -> DrawingPlan {
        let Some(viewport) = self.viewport() else {
            return DrawingPlan::default();
        };
        let (plan, layout) = (self.shown_plan(), self.layout());
        let (focus, selection) = (self.focused_ref(), self.selected_ref());
        let mut drawing = drawing_plan(&DrawingInput {
            view: viewport,
            tiles: self.session.tiles(),
            plan: &plan,
            layout: &layout,
            previous: self.session.is_previous(),
            focus: focus.as_ref(),
            selection: selection.as_ref(),
        });
        self.mark_every_reaching_row(&mut drawing, focus.as_ref(), selection.as_ref());
        drawing
    }

    /// The selected position is on every shown row that reaches it: those
    /// ticks are taller and carry the marker, like the one the plan marked.
    fn mark_every_reaching_row(
        &self,
        drawing: &mut DrawingPlan,
        focus: Option<&TickRef>,
        selection: Option<&TickRef>,
    ) {
        let (Some(selected), Some(guide)) = (
            selection,
            drawing.shapes.iter().find_map(|shape| match shape {
                Shape::GuideLine { x } => Some(*x),
                _ => None,
            }),
        ) else {
            return;
        };
        let Some(reaching) = self
            .navigation
            .selection()
            .map(|selection| selection.divisions.clone())
        else {
            return;
        };
        let committed = self.session.row_list().committed();
        let shown = |division: u64| {
            division != u64::from(selected.division) && committed.contains(&division)
        };
        let mut extra = Vec::new();
        for shape in &mut drawing.shapes {
            if let Shape::Tick { division, x, tall } = shape
                && reaching.contains(division)
                && shown(*division)
                && (*x - guide).abs() < 1e-9
            {
                *tall = true;
                extra.push(Shape::SelectionMarker {
                    division: *division,
                    x: *x,
                    also_focused: focus.is_some_and(|focus| {
                        u64::from(focus.division) == *division
                            && focus.coordinate == selected.coordinate
                    }),
                });
            }
        }
        drawing.shapes.extend(extra);
    }

    /// The hit test at a canvas point, run once (FD T12): a loaded tick near
    /// enough, an unavailable span, a click in a row's label column (the label
    /// text itself is a DOM element whose clicks reach the canvas) or nothing.
    #[must_use]
    pub fn hit_at(&self, canvas_x: f64, canvas_y: f64) -> Hit {
        let Some(viewport) = self.viewport() else {
            return Hit::None;
        };
        let (plan, layout) = (self.shown_plan(), self.layout());
        let hit = canvas_hit_test(
            &HitInput {
                view: viewport,
                tiles: self.session.tiles(),
                rows: &plan.rows,
                layout: &layout,
            },
            canvas_x,
            canvas_y,
        );
        if hit == Hit::None
            && canvas_x.is_finite()
            && canvas_x >= 0.0
            && canvas_x < layout.label_width
            && let Some(&division) = layout
                .row_at(canvas_y)
                .and_then(|row| self.session.row_list().committed().get(row))
        {
            return Hit::RowLabel { division };
        }
        hit
    }

    /// The handler the page registers at set-up (contract H2): U6's `Navigation`
    /// takes the hit. Until Bolt 6 this is U1's click through the interim port:
    /// a tick becomes the selection and the tick focus, anything else changes
    /// nothing but the timeline taking focus. Returns the selected tick's
    /// identity.
    pub fn publish_hit(&mut self, hit: &Hit) -> Option<PositionKey> {
        let selected = match hit {
            Hit::Tick { division, tick } => {
                let row = self
                    .session
                    .row_list()
                    .committed()
                    .iter()
                    .position(|row| row == division)?;
                let viewport = self.session.viewport()?;
                self.navigation
                    .click_tick(row, &tick.coordinate, &self.session, viewport)
                    .then(|| tick.coordinate.clone())
            }
            Hit::Span { .. } | Hit::RowLabel { .. } | Hit::None => {
                self.focus_gained();
                None
            }
        };
        self.after_selection_change();
        selected
    }

    /// The selected tick, as the pinned selection tile and the membership
    /// queries need it (W4): the session follows the selection.
    fn after_selection_change(&mut self) {
        self.apply_membership_events();
        let wanted = self.pinned_ref();
        let current = self.session.pinned().map(|tick| &tick.coordinate);
        if wanted.as_ref().map(|tick| &tick.coordinate) != current {
            self.session.set_pin(wanted);
            self.apply_membership_events();
        }
        self.refresh_board();
    }

    /// The rows whose membership of the selected tick is not checked while none
    /// of the rows checked reaches it: the selection is then retained as
    /// unverified and names them (R4).
    fn unchecked_rows(&self) -> Vec<u64> {
        match self.navigation.evidence(&self.session) {
            Some(Evidence::Unchecked(rows)) => rows,
            _ => Vec::new(),
        }
    }

    /// The membership evidence changed: the interim rule decides the selection
    /// again (R4). The events are drained so they do not pile up; U6 reads them.
    fn apply_membership_events(&mut self) {
        let mut changed = false;
        for event in self.session.take_events() {
            changed |= matches!(event, Event::MembershipChanged { .. });
        }
        if changed && self.navigation.decide_selection(&self.session) {
            self.session.announce(Message::selection_cleared());
        }
    }

    /// The unavailable spans' explanations of a row over a segment of bars in
    /// view: the same words as the hatched spans on the canvas (T1).
    fn unavailable_words(
        &self,
        division: u64,
        segment: &crate::planner::RowSegment,
    ) -> Vec<String> {
        let Some(viewport) = self.viewport() else {
            return Vec::new();
        };
        let Some(far) = viewport.origin().checked_add(viewport.visible_span()) else {
            return Vec::new();
        };
        self.session
            .tiles()
            .unavailable_spans(division, viewport.origin(), &far)
            .into_iter()
            .filter(|span| segment.first_bar <= span.bar && span.bar <= segment.last_bar)
            .map(|span| texts::unavailable(division, &span.frames_per_step))
            .collect()
    }

    /// The exact view (origin and span), to start a gesture from.
    #[must_use]
    pub fn view_snapshot(&self) -> Option<(Ratio, Ratio)> {
        self.viewport()
            .map(|view| (view.origin().clone(), view.visible_span().clone()))
    }

    /// Applies a change of view; the planner looks at it at the next frame
    /// (PD5), not here. Returns whether the view changed.
    fn move_view(&mut self, change: impl FnOnce(&mut Viewport) -> bool) -> bool {
        self.session.viewport_mut().is_some_and(change)
    }

    /// A drag: the view is the one at the press, panned by the whole `dx` since
    /// the press (T4).
    pub fn drag_from(&mut self, start: &(Ratio, Ratio), dx: i32) -> bool {
        self.move_view(|view| {
            let restored = view.set_view(start.0.clone(), start.1.clone());
            view.pan_by(dx) || restored
        })
    }

    /// A drag of the scrollbar thumb: the view at the press moved by `dx` (T11).
    pub fn drag_thumb_from(&mut self, start: &(Ratio, Ratio), dx: i32) -> bool {
        self.move_view(|view| {
            let restored = view.set_view(start.0.clone(), start.1.clone());
            view.drag_thumb(dx) || restored
        })
    }

    /// A click on the scrollbar track at a pixel of the track (T11).
    pub fn click_scroll_track(&mut self, x: i32) -> bool {
        self.move_view(|view| view.click_track(x))
    }

    /// One wheel notch: one factor-of-two step anchored on the pointer (T3).
    pub fn wheel(&mut self, step: WheelStep, layout: &Layout) -> bool {
        let track_x = (f64::from(step.x) - layout.label_width)
            .clamp(0.0, layout.track_width)
            .floor() as i32;
        let zoom = if step.zoom_in { Zoom::In } else { Zoom::Out };
        let changed = self.move_view(|view| {
            view.anchor_at(track_x)
                .is_some_and(|anchor| view.zoom_at(&anchor, zoom))
        });
        if changed && let Some(viewport) = self.session.viewport() {
            self.navigation.zoomed(&self.session, viewport);
        }
        changed
    }

    /// Sets the view directly: the measurement build's hook (NFR4.4); the
    /// change is clamped like any other (T5).
    pub fn set_view(&mut self, origin: Ratio, span: Ratio) -> bool {
        let changed = self.move_view(|view| view.set_view(origin, span));
        if changed {
            self.session.view_changed();
            self.refresh_board();
        }
        changed
    }

    /// The view moved and the planner must look at it: the page calls this
    /// once per frame, however many pointer events there were (PD5).
    pub fn view_changed(&mut self) {
        self.session.view_changed();
        self.refresh_board();
    }

    /// Update grid was pressed: the request now in the worker, or `None` when a
    /// settings problem or a latched failure is shown instead, or when the
    /// worker is busy and the update waits (the page sends it when the running
    /// call has answered, with [`Self::next_outgoing`]).
    pub fn update_grid(&mut self) -> Option<Outgoing> {
        let problem = self
            .settings
            .build_request_for(self.session.row_list().committed())
            .err();
        self.invalid_field = problem.map(|problem| problem.field());
        let sent = match self.session.begin_update(&self.settings) {
            UpdateStart::Started { .. } => self.session.next_outgoing(),
            UpdateStart::Invalid | UpdateStart::Latched => None,
        };
        self.refresh_board();
        sent
    }

    /// The next request for the worker, if it is free and one waits.
    pub fn next_outgoing(&mut self) -> Option<Outgoing> {
        let sent = self.session.next_outgoing();
        self.refresh_board();
        sent
    }

    /// Add was chosen with `text` in the Add field (R1, R2, R6). The outcome
    /// says whether the row was added, refused or must wait; a refusal and the
    /// wait text are in the board.
    pub fn add_row(&mut self, text: &str) -> AddOutcome {
        self.board.dismiss_alerts();
        let outcome = self.session.add_row(text);
        self.after_selection_change();
        outcome
    }

    /// Remove was chosen on the row with this division (R3, R5, R6). The
    /// interim selection rule runs here (see `Navigation::row_removed`); where
    /// focus goes is in [`Self::focus_after_remove`].
    pub fn remove_row(&mut self, division: u64) -> RemoveOutcome {
        self.board.dismiss_alerts();
        let before = self.session.rows();
        let outcome = self.session.remove_row(division);
        if matches!(outcome, RemoveOutcome::Removed { .. }) {
            self.focus_after_remove = Some(focus_after_remove(&before, division));
            if let (Some(index), Some(viewport)) = (
                before.iter().position(|&row| row == division),
                self.session.viewport().cloned(),
            ) {
                if self.navigation.row_removed(index, &self.session, &viewport) {
                    self.session
                        .announce(Message::row_removed_selection_cleared(division));
                } else if let Some(Evidence::Unchecked(rows)) =
                    self.navigation.evidence(&self.session)
                {
                    self.session.announce(Message::selection_unverified(&rows));
                }
            }
        }
        self.after_selection_change();
        outcome
    }

    /// Where keyboard focus goes after the last Remove (R5), once.
    pub fn take_focus_after_remove(&mut self) -> Option<RemoveFocus> {
        self.focus_after_remove.take()
    }

    /// The worker answered request `id` (PD3): the session says whether the
    /// answer is live or superseded, and a trap or failed start latches the
    /// bridge here. The page then takes a live answer in with
    /// [`Self::answer_parsed`] and [`Self::answer_applied`], as separate tasks.
    pub fn answer_received(&mut self, id: u64, answer: BridgeAnswer) -> Received {
        let received = self.session.receive(id, answer);
        self.refresh_board();
        received
    }

    /// The parse task (PD4): reads the live answer's text.
    pub fn answer_parsed(&mut self, id: u64) -> bool {
        self.session.parse(id)
    }

    /// The apply task (PD4): re-checks the staleness rules (W6), stores the
    /// result and runs the interim selection rule. A successful answer to a
    /// changed request clears the selection, resets the tick focus and returns
    /// the viewport to Fit range, without moving the browser's keyboard focus;
    /// an error, a stale answer or an answer to an identical request changes
    /// none of them.
    pub fn answer_applied(&mut self, id: u64) -> Answered {
        let before = self.session.viewport().cloned();
        let applied = self.session.apply(id);
        let mut request_changed = None;
        let mut membership = false;
        for event in self.session.take_events() {
            match event {
                Event::SettingsApplied { changed } => request_changed = Some(changed),
                Event::MembershipChanged { .. } => membership = true,
                _ => {}
            }
        }
        if let Some(changed) = request_changed {
            self.settings_applied(changed, before);
        }
        if membership && self.navigation.decide_selection(&self.session) {
            self.session.announce(Message::selection_cleared());
        }
        self.after_selection_change();
        let effect = match applied {
            Applied::GridUpdated => Effect::GridReplaced {
                request_changed: request_changed.unwrap_or(true),
            },
            Applied::UpdateFailed => Effect::ErrorShown,
            _ => Effect::Ignored,
        };
        Answered {
            effect,
            console_detail: None,
        }
    }

    /// The worker answered request `id`: the answer is received, applied when
    /// it is live (parse and apply together, for a caller with no tasks to
    /// separate, and for tests), and the interim selection rule runs.
    pub fn receive(&mut self, id: u64, answer: BridgeAnswer) -> Answered {
        let received = self.answer_received(id, answer);
        let mut answered = if received.disposition == Disposition::Live {
            self.answer_parsed(id);
            self.answer_applied(id)
        } else {
            Answered {
                effect: Effect::Ignored,
                console_detail: None,
            }
        };
        if received.console_detail.is_some() {
            answered.effect = Effect::ErrorShown;
            answered.console_detail = received.console_detail;
        }
        answered
    }

    /// The interim selection rule after a successful update: a changed request
    /// resets the navigation; an identical one keeps the selection, the tick
    /// focus and the view as they were.
    fn settings_applied(&mut self, changed: bool, before: Option<Viewport>) {
        match before {
            Some(old) if !changed => {
                if let Some(view) = self.session.viewport_mut() {
                    view.set_view(old.origin().clone(), old.visible_span().clone());
                }
            }
            _ => {
                if let Some(viewport) = self.session.viewport() {
                    self.navigation.reset(&self.session, viewport);
                }
            }
        }
    }

    /// Presses Update grid, calls the bridge for every request the session
    /// sends and applies each answer at once (for a bridge that answers
    /// synchronously, and for tests). The result is the update's own answer;
    /// `None` when nothing was sent.
    pub fn submit(&mut self, bridge: &mut dyn Bridge) -> Option<Answered> {
        let mut next = self.update_grid();
        let mut update_answer = None;
        while let Some(outgoing) = next {
            let answer = bridge.call(&outgoing.text);
            let answered = self.receive(outgoing.id, answer);
            if outgoing.kind == RequestKind::Update {
                update_answer = Some(answered);
            }
            next = self.next_outgoing();
        }
        update_answer
    }

    /// Zoom in: halves the visible span, keeping the origin. The selection is
    /// kept.
    pub fn zoom_in(&mut self) {
        self.zoom(|viewport| {
            let anchor = viewport.origin().clone();
            viewport.zoom_at(&anchor, Zoom::In)
        });
    }

    /// Zoom out: doubles the visible span, keeping the origin. The selection is
    /// kept.
    pub fn zoom_out(&mut self) {
        self.zoom(|viewport| {
            let anchor = viewport.origin().clone();
            viewport.zoom_at(&anchor, Zoom::Out)
        });
    }

    /// Fit range: shows the whole range. The selection is kept.
    pub fn fit_range(&mut self) {
        self.zoom(Viewport::fit_range);
    }

    fn zoom(&mut self, change: impl FnOnce(&mut Viewport) -> bool) {
        let Some(viewport) = self.session.viewport_mut() else {
            return;
        };
        change(viewport);
        self.session.view_changed();
        self.refresh_board();
        if let Some(viewport) = self.session.viewport() {
            self.navigation.zoomed(&self.session, viewport);
        }
    }

    /// The timeline gained the browser's keyboard focus.
    pub fn focus_gained(&mut self) {
        match self.session.viewport() {
            Some(viewport) => self.navigation.focus_gained(&self.session, viewport),
            // No grid yet: remember only that the timeline holds the focus, so
            // the first grid puts the tick focus on frame 0 of the first row.
            None => self.navigation.hold_focus_without_grid(),
        }
    }

    /// The timeline lost the browser's keyboard focus.
    pub fn focus_lost(&mut self) {
        self.navigation.focus_lost();
    }

    /// A key pressed while the timeline has focus. Returns whether it was
    /// handled (so the page can stop its default action).
    pub fn key(&mut self, key: Key) -> bool {
        let handled = match self.session.viewport() {
            Some(viewport) => self.navigation.key(key, &self.session, viewport),
            None => false,
        };
        if handled {
            self.after_selection_change();
        }
        handled
    }

    /// A click at a canvas position. Returns the selected tick's identity, or
    /// `None` when nothing was near enough (or there is no grid).
    pub fn click_at(
        &mut self,
        canvas_x: f64,
        canvas_y: f64,
        layout: &Layout,
    ) -> Option<PositionKey> {
        let viewport = self.session.viewport()?;
        let track_x = layout.track_x(canvas_x);
        let row = track_x.and(layout.row_at(canvas_y));
        let selected = self.navigation.click(
            row,
            track_x.unwrap_or(f64::NAN),
            layout.track_width,
            &self.session,
            viewport,
        );
        self.after_selection_change();
        selected
    }
}
