//! `ViewerState`: the settings, the grid session and the navigation put
//! together, with the rules that reach across them (BR7.4).
//!
//! The Leptos interface holds one of these, forwards what the person does to
//! it and draws what it says. Nothing here touches a browser.
//!
//! U6's [`Navigation`] decides the focus, the selection and the pending move;
//! this module feeds it U5's events and the read model, hands its
//! announcements to the one message list, keeps the session's pin on the
//! selected tick, and runs the page-facing wrappers (`retry_pending`,
//! `refresh_selection`, `take_blocked_line`) the frame order calls (FD N3, N7).

use crate::board::MessageBoard;
use crate::bridge_gate::RequestKind;
use crate::drawing_plan::{DrawingInput, DrawingPlan, FocusMark, Shape, drawing_plan};
use crate::grid::PositionKey;
use crate::hit::{Hit, HitInput, WheelStep, canvas_hit_test};
use crate::inspector::{Readout, readout};
use crate::layout::Layout;
use crate::message::{Message, texts};
use crate::navigation::{Evidence, FocusSource, Key, KeyPress, Navigation, RetryOutcome};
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
    /// Whether a selection announcement (cleared or unverified) was made since
    /// the page last took the blocked-move line: such a line then waits one
    /// frame, so a once-only announcement is never replaced (FD N7).
    selection_announced: bool,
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

    /// The focus, the selection and the pending move.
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
                        RowState::LoadFailed => self.session.load_failed_words(),
                        RowState::OverBudget { text, .. } => text.clone(),
                    };
                    if !words.contains(&text) {
                        words.push(text);
                    }
                }
                if words.is_empty()
                    && !segments.is_empty()
                    && ReadModel::status_text(&self.session, division, None).as_deref()
                        == Some(texts::no_tick_in_view().as_str())
                {
                    // Every bar in view shows ticks, none of them lies in view
                    // (FD F1): the row's own words, spoken with the label.
                    words.push(texts::no_tick_in_view());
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

    /// The selected tick as the drawing reads it: the engine's coordinate and
    /// the shown row the marker sits on (the row it was selected on while that
    /// row still reaches it, else the first shown row that reaches it). An
    /// unverified selection draws nothing: no row has a tick there (FD S4).
    fn selected_ref(&self) -> Option<TickRef> {
        let selection = self.navigation.selection()?;
        if selection.unverified {
            return None;
        }
        let committed = self.session.row_list().committed();
        let on = u64::from(selection.pin.division);
        let division = if committed.contains(&on) && selection.shared_by.contains(&on) {
            on
        } else {
            selection
                .shared_by
                .iter()
                .copied()
                .find(|division| committed.contains(division))?
        };
        Some(TickRef {
            coordinate: selection.position.clone(),
            division: u32::try_from(division).ok()?,
        })
    }

    /// The focus as the drawing reads it: a tick of a shown row, an unavailable
    /// span or a row's status.
    fn focused_ref(&self) -> Option<FocusMark> {
        let focus = self.navigation.focus()?;
        match &focus.stop {
            FocusMark::Tick(tick)
                if !self
                    .session
                    .row_list()
                    .committed()
                    .contains(&u64::from(tick.division)) =>
            {
                None
            }
            stop => Some(stop.clone()),
        }
    }

    /// The drawing plan for the state (FD T1 to T11): everything the page
    /// draws. The selected tick is marked on every shown row that reaches it,
    /// as U1 drew it.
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
        // A load-failed bar carries the session's words (recorded wording in
        // recorded mode, the engine's otherwise).
        let load_failed = self.session.load_failed_words();
        for shape in &mut drawing.shapes {
            if let Shape::LoadFailed { text, .. } = shape {
                text.clone_from(&load_failed);
            }
        }
        drawing
    }

    /// The selected position is on every shown row that reaches it: those
    /// ticks are taller and carry the marker, like the one the plan marked.
    fn mark_every_reaching_row(
        &self,
        drawing: &mut DrawingPlan,
        focus: Option<&FocusMark>,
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
            .map(|selection| selection.shared_by.clone())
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
                    also_focused: focus.is_some_and(|focus| match focus {
                        FocusMark::Tick(focus) => {
                            u64::from(focus.division) == *division
                                && focus.coordinate == selected.coordinate
                        }
                        FocusMark::Span { .. } | FocusMark::Status { .. } => false,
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
    /// takes the hit (FD H1). A tick becomes the selection and the focus; a span
    /// takes the focus and leaves the selection; a row label focuses the row
    /// without moving the view; nothing lands the first stop when none was
    /// stored. Returns the selected tick's identity when the hit selected one.
    pub fn publish_hit(&mut self, hit: &Hit) -> Option<PositionKey> {
        self.session.viewport()?;
        self.with_navigation(|navigation, model, view| navigation.click_hit(hit, model, view));
        self.after_selection_change();
        match hit {
            Hit::Tick { tick, .. } => self
                .navigation
                .selection()
                .filter(|selection| selection.position == tick.coordinate)
                .map(|selection| selection.position.clone()),
            Hit::Span { .. } | Hit::RowLabel { .. } | Hit::None => None,
        }
    }

    /// Runs one `Navigation` operation against the session's read model and a
    /// copy of the view; a changed view is written back and the planner is told
    /// (one exact change, like every other view operation). `None` before the
    /// first grid.
    fn with_navigation<R>(
        &mut self,
        operation: impl FnOnce(&mut Navigation, &GridSession, &mut Viewport) -> R,
    ) -> Option<R> {
        let before = self.session.viewport()?.clone();
        let mut view = before.clone();
        let result = operation(&mut self.navigation, &self.session, &mut view);
        if view != before {
            if let Some(slot) = self.session.viewport_mut() {
                *slot = view;
            }
            self.view_changed();
        }
        Some(result)
    }

    /// The events U5 reported go to `Navigation`; what it announces joins the
    /// one message list (FD S2, S3, A1).
    fn dispatch_events(&mut self) {
        let events = self.session.take_events();
        self.dispatch(events);
    }

    fn dispatch(&mut self, events: Vec<Event>) {
        for event in events {
            let Some(view) = self.session.viewport().cloned() else {
                continue;
            };
            let change = self.navigation.on_event(&event, &self.session, &view);
            self.announce(change.announcement);
        }
    }

    /// Adds a selection announcement to the message list, once.
    fn announce(&mut self, announcement: Option<Message>) {
        if let Some(message) = announcement {
            self.session.announce(message);
            self.selection_announced = true;
        }
    }

    /// The selected tick, as the pinned selection tile and the membership
    /// queries need it (W4): the session follows the selection, which stays
    /// pinned while it is retained as unverified (FD S4). Events the pin
    /// produces (the pinned tile may already be loaded) are decided in turn.
    fn after_selection_change(&mut self) {
        for _ in 0..4 {
            self.dispatch_events();
            let wanted = self
                .navigation
                .selection()
                .map(|selection| selection.pin.clone());
            let current = self.session.pinned().map(|tick| &tick.coordinate);
            if wanted.as_ref().map(|tick| &tick.coordinate) == current {
                break;
            }
            self.session.set_pin(wanted);
        }
        self.refresh_board();
    }

    /// The rows whose membership of the selected tick is not checked while none
    /// of the rows checked reaches it: the selection is then retained as
    /// unverified and names them (R4).
    fn unchecked_rows(&self) -> Vec<u64> {
        match self.navigation.evidence(&self.session) {
            Some(Evidence::Unchecked(rows)) => rows.iter().map(|row| row.division).collect(),
            _ => Vec::new(),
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

    /// Applies a change of view made by the person (a drag, the scrollbar, the
    /// wheel, a measurement hook); the planner looks at it at the next frame
    /// (PD5), not here. A change that is not a pending move's own is a
    /// navigation action: the move is invalidated (FD N3, A1). Returns whether
    /// the view changed.
    fn move_view(&mut self, change: impl FnOnce(&mut Viewport) -> bool) -> bool {
        let changed = self.session.viewport_mut().is_some_and(change);
        if changed {
            self.navigation.view_changed_by_other();
        }
        changed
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
        self.move_view(|view| {
            view.anchor_at(track_x)
                .is_some_and(|anchor| view.zoom_at(&anchor, zoom))
        })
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

    /// Remove was chosen on the row with this division (R3, R5, R6). `Navigation`
    /// decides the selection and moves a focus in the removed row from the
    /// `RowsRemoved` event (FD S2, S3); where keyboard focus goes is in
    /// [`Self::focus_after_remove`].
    pub fn remove_row(&mut self, division: u64) -> RemoveOutcome {
        self.board.dismiss_alerts();
        let before = self.session.rows();
        let outcome = self.session.remove_row(division);
        if matches!(outcome, RemoveOutcome::Removed { .. }) {
            self.focus_after_remove = Some(focus_after_remove(&before, division));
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
    /// result and gives `Navigation` the events (FD S2). A successful answer to
    /// a changed request clears the selection, resets the focus and returns the
    /// viewport to Fit range, without moving the browser's keyboard focus; an
    /// error, a stale answer or an answer to an identical request changes none
    /// of them. The selection is decided again afterwards, because a failed
    /// membership query pushes no event (FD S3).
    pub fn answer_applied(&mut self, id: u64) -> Answered {
        let before = self.session.viewport().cloned();
        let applied = self.session.apply(id);
        let events = self.session.take_events();
        let request_changed = events.iter().find_map(|event| match event {
            Event::SettingsApplied { changed } => Some(*changed),
            _ => None,
        });
        if request_changed == Some(false)
            && let (Some(old), Some(view)) = (before, self.session.viewport_mut())
        {
            // An identical request keeps the view as it was.
            view.set_view(old.origin().clone(), old.visible_span().clone());
        }
        self.dispatch(events);
        self.refresh_selection();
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
    /// separate, and for tests), and the selection is decided again.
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

    /// Zoom in: halves the visible span around the focus, as the `+` key does
    /// (FD Z1): a focused tick keeps its place on the track, a focused span its
    /// midpoint, and with nothing focused the view centre. The selection is
    /// kept.
    pub fn zoom_in(&mut self) {
        self.zoom_button(Zoom::In);
    }

    /// Zoom out: doubles the visible span around the focus, as the `-` key
    /// does. The selection is kept.
    pub fn zoom_out(&mut self) {
        self.zoom_button(Zoom::Out);
    }

    /// Fit range: shows the whole range. The selection is kept.
    pub fn fit_range(&mut self) {
        self.zoom(Viewport::fit_range);
    }

    /// The Zoom buttons: `Navigation` does the step, anchored on the focus, and
    /// invalidates a pending move (FD N3, A1). With no grid nothing happens.
    fn zoom_button(&mut self, zoom: Zoom) {
        if self
            .with_navigation(|navigation, model, view| navigation.zoom_step(zoom, model, view))
            .is_some()
        {
            self.session.view_changed();
            self.refresh_board();
            self.after_selection_change();
        }
    }

    fn zoom(&mut self, change: impl FnOnce(&mut Viewport) -> bool) {
        let Some(viewport) = self.session.viewport_mut() else {
            return;
        };
        change(viewport);
        self.session.view_changed();
        self.refresh_board();
        // Zoom in, Zoom out and Fit range are navigation actions: a pending
        // move is invalidated (FD N3, A1).
        self.navigation.view_changed_by_other();
    }

    /// The timeline gained the browser's keyboard focus (Tab, Shift+Tab or the
    /// skip link): a stored focus off screen is revealed, with none stored the
    /// first stop is landed (FD F6).
    pub fn focus_gained(&mut self) {
        self.focus_gained_by(FocusSource::Keyboard);
    }

    /// The timeline gained the browser's focus by this source (FD F6): only a
    /// keyboard entry reveals a stored focus; a press on the canvas lands
    /// nothing, the click that follows decides.
    pub fn focus_gained_by(&mut self, source: FocusSource) {
        if self
            .with_navigation(|navigation, model, view| navigation.focus_gained(source, model, view))
            .is_none()
        {
            // No grid yet: remember only that the timeline holds the focus, so
            // the first grid puts the focus on its first stop (BR7.4).
            self.navigation.hold_focus_without_grid();
        }
        self.after_selection_change();
    }

    /// The timeline lost the browser's keyboard focus: a pending move is
    /// invalidated (FD F5).
    pub fn focus_lost(&mut self) {
        self.navigation.focus_lost();
    }

    /// A key pressed while the timeline has focus. Returns whether it was
    /// handled (so the page can stop its default action).
    pub fn key(&mut self, key: Key) -> bool {
        self.key_press(&KeyPress::of(key))
    }

    /// A key press with its modifiers (FD K1, K2). Returns whether it was
    /// handled, so the page stops the browser's default action only for a
    /// handled key.
    pub fn key_press(&mut self, press: &KeyPress) -> bool {
        let handled = self
            .with_navigation(|navigation, model, view| navigation.key(press, model, view))
            .unwrap_or(false);
        if handled {
            self.after_selection_change();
        }
        handled
    }

    /// The page's retry of a pending move (FD N3): called **after** the planner
    /// has run, after every applied, failed, discarded, stale or trapped answer
    /// and every view change. `None` when no move is pending; otherwise the one
    /// outcome. A completed move reveals its stop, which changes the view; the
    /// planner is told here.
    pub fn retry_pending(&mut self) -> Option<RetryOutcome> {
        let outcome = self
            .with_navigation(|navigation, model, view| navigation.retry_pending(model, view))
            .flatten();
        if outcome.is_some() {
            self.after_selection_change();
        }
        outcome
    }

    /// Decides the selection again from the engine's evidence (FD S3); the page
    /// calls it after every applied or failed answer, because a failed
    /// membership query pushes no event.
    pub fn refresh_selection(&mut self) {
        let change = self.navigation.refresh_selection(&self.session);
        self.announce(change.announcement);
        self.after_selection_change();
    }

    /// The queued blocked-move line (FD N7), appended to the one message list at
    /// the end of the frame's batch, after the planner, `next_outgoing`,
    /// `retry_pending` and `refresh_selection`. When a selection announcement
    /// was made since the last call the line waits for the next frame. Returns
    /// whether a line was added.
    pub fn append_blocked_line(&mut self) -> bool {
        let shared = std::mem::take(&mut self.selection_announced);
        let Some(line) = self.navigation.take_blocked_line(shared) else {
            return false;
        };
        self.session.announce(line);
        self.refresh_board();
        true
    }

    /// The pointer moved over the canvas with no button down (`Some`), or left,
    /// pressed, or a key or wheel turn removed the preview (`None`): for the
    /// hover preview only (FD H2).
    pub fn set_hover(&mut self, hit: Option<Hit>) {
        self.navigation.set_hover(hit);
    }

    /// The hover preview's text (FD I4), if the pointer is over a tick or span.
    #[must_use]
    pub fn hover_text(&self) -> Option<String> {
        let hit = self.navigation.hover()?;
        crate::inspector::hover_text(&self.session, hit)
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

/// The recorded-mode surface of the viewer (U7): the mode, the recorded answer's
/// receipt, the misses for the console line, the banner and the start-up alert.
#[cfg(feature = "recorded")]
impl ViewerState {
    /// Turns recorded mode on (the page does it once at start-up, FS M2).
    pub fn set_recorded(&mut self, on: bool) {
        self.session.set_recorded(on);
    }

    /// The recorded answer to request `id` arrived: the same receipt as
    /// [`Self::answer_received`], with the fixture's name kept for the tile.
    pub fn answer_received_recorded(
        &mut self,
        id: u64,
        answer: crate::session::RecordedAnswer,
    ) -> Received {
        let received = self.session.receive_recorded(id, answer);
        self.refresh_board();
        received
    }

    /// The request texts of the misses applied since the last call, for the
    /// console line (FS D3).
    pub fn take_recorded_misses(&mut self) -> Vec<String> {
        self.session.take_recorded_misses()
    }

    /// The banner's lines (FS B1 to B3); `None` in live mode, where there is no
    /// banner. The text depends only on the mode and the used fixtures.
    #[must_use]
    pub fn banner_lines(&self) -> Option<Vec<String>> {
        self.session
            .is_recorded()
            .then(|| crate::message::recorded_texts::banner_lines(self.session.used()))
    }

    /// The recorded set could not be built (FS M5): the alert joins the one
    /// message list. Recorded mode stays on.
    pub fn recorded_startup_failed(
        &mut self,
        kind: timetravel_contract::RecordedSetErrorKind,
        names: &[String],
    ) {
        self.session
            .announce(Message::recorded_startup_failure(kind, names));
        self.refresh_board();
    }
}
