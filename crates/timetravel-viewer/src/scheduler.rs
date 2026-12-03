//! The page's scheduler (PD4, PD5, PD9): one draw per animation frame when
//! something changed, the planner once per frame however many events there
//! were, and the three tasks that take an engine answer in.
//!
//! Nothing here decides anything about the viewer: it passes the worker's
//! answers to [`ViewerState`], and asks it for the next request when the
//! worker is free. Events between two frames are coalesced into one planner run
//! and one draw. A response is taken in by three separate tasks, **received**
//! (the session says whether the answer is live or superseded, and a trap
//! latches the bridge), **parsed** and **applied**, each started by its own
//! `setTimeout(0)` so that a frame can run between them and none waits behind
//! another.
//!
//! The frame's order (FD N3, N7): the width, the planner and the request it
//! wants sent, `retry_pending` for a move that waits (always after the planner,
//! so a press survives each stage of a load: planned, queued, running, received
//! and not yet applied), `refresh_selection`, the queued blocked-move line as
//! the last refresh of the board, and one draw.

use std::cell::Cell;
use std::time::Duration;

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use timetravel_viewer_core::{
    BridgeAnswer, Disposition, Outgoing, RetryOutcome, ViewerState, sanitize_track_width,
};

use crate::{bridge, draw};

/// The page's call to the worker for one request. The shipped build calls the
/// bridge with the request's text; the measurement build goes through the test
/// injection, which acts only on an armed plain window request.
#[cfg(not(feature = "measure"))]
async fn call_worker(outgoing: &Outgoing) -> BridgeAnswer {
    bridge::call_bridge(&outgoing.text).await
}

#[cfg(feature = "measure")]
async fn call_worker(outgoing: &Outgoing) -> BridgeAnswer {
    crate::inject::call(outgoing).await
}

/// How long the apply task of an answer waits after the parse task: nothing in
/// the shipped build, a held apply in the measurement build.
#[cfg(not(feature = "measure"))]
const fn apply_wait(_id: u64) -> Duration {
    Duration::ZERO
}

#[cfg(feature = "measure")]
fn apply_wait(id: u64) -> Duration {
    crate::inject::apply_wait(id)
}

/// The hover preview as the page shows it (FD H2, I4): the text and the
/// pointer's place on the canvas in CSS pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct HoverPreview {
    /// The preview's words (a tick or a span, never anything else).
    pub text: String,
    /// The pointer's x on the canvas.
    pub x: i32,
    /// The pointer's y on the canvas.
    pub y: i32,
}

/// What the scheduler remembers between frames.
#[derive(Default)]
struct Flags {
    /// The pointer moved with no button down: the place it was last seen, asked
    /// of the hit test once at the next frame (FD H2).
    hover: Cell<Option<(i32, i32)>>,
    /// Something that is drawn has changed since the last draw.
    draw: Cell<bool>,
    /// The view has changed since the planner last ran.
    plan: Cell<bool>,
    /// An animation frame is already asked for.
    frame: Cell<bool>,
    /// The canvas's width may have changed (a resize or the first layout).
    width: Cell<bool>,
    /// An answer was received or applied since the last frame (applied, failed,
    /// discarded, stale or trapped): a pending move is retried and the
    /// selection is decided again (FD N3, S3).
    retry: Cell<bool>,
}

/// The scheduler of one page. It is `Copy`: it holds handles only.
#[derive(Clone, Copy)]
pub struct Scheduler {
    state: RwSignal<ViewerState>,
    canvas: NodeRef<html::Canvas>,
    flags: StoredValue<Flags, LocalStorage>,
    hover: RwSignal<Option<HoverPreview>>,
}

impl Scheduler {
    /// A scheduler for the page's state and its timeline canvas.
    pub fn new(state: RwSignal<ViewerState>, canvas: NodeRef<html::Canvas>) -> Self {
        Self {
            state,
            canvas,
            flags: StoredValue::new_local(Flags::default()),
            hover: RwSignal::new(None),
        }
    }

    /// The hover preview the page shows, if any. It lives apart from the
    /// viewer's state, so showing or hiding it never redraws the timeline.
    pub fn hover(self) -> RwSignal<Option<HoverPreview>> {
        self.hover
    }

    /// The pointer moved over the canvas with no button down: the hit test is
    /// asked once at the next animation frame, however many moves came (FD H2).
    pub fn request_hover(self, x: i32, y: i32) {
        self.flags.with_value(|flags| flags.hover.set(Some((x, y))));
        self.ensure_frame();
    }

    /// The preview goes away (FD H2): the pointer left or pressed, or a key, a
    /// wheel turn or a scroll came. Changes neither focus nor selection.
    pub fn clear_hover(self) {
        self.flags.with_value(|flags| flags.hover.set(None));
        if self.hover.with_untracked(Option::is_some) {
            self.hover.set(None);
        }
        self.state.update_untracked(|view| view.set_hover(None));
    }

    /// Asks the hit test about the place the pointer last was and shows the
    /// words of a tick or a span there; any other hit shows nothing. The
    /// viewer's state is not notified: nothing on the canvas changes.
    fn show_hover(self, x: i32, y: i32) {
        let text = self
            .state
            .try_update_untracked(|view| {
                let hit = view.hit_at(f64::from(x), f64::from(y));
                view.set_hover(Some(hit));
                view.hover_text()
            })
            .flatten();
        let next = text.map(|text| HoverPreview { text, x, y });
        if self.hover.with_untracked(|shown| *shown != next) {
            self.hover.set(next);
        }
    }

    /// Something that is drawn has changed: draw at the next animation frame
    /// (one draw per frame however often this is called).
    pub fn request_draw(self) {
        self.flags.with_value(|flags| flags.draw.set(true));
        self.ensure_frame();
    }

    /// The view has changed: run the planner at the next animation frame (once
    /// per frame, however many pointer events there were), then draw.
    pub fn request_plan(self) {
        self.flags.with_value(|flags| flags.plan.set(true));
        self.request_draw();
    }

    /// An answer came back or was applied (or failed): at the next animation
    /// frame a pending move is retried, after the planner, and the selection is
    /// decided again (FD N3, S3).
    fn request_retry(self) {
        self.flags.with_value(|flags| flags.retry.set(true));
        self.ensure_frame();
    }

    fn ensure_frame(self) {
        let first = self.flags.with_value(|flags| !flags.frame.replace(true));
        if first {
            request_animation_frame(move || self.frame());
        }
    }

    /// The animation frame (FD N3, N7; PD5), in this order: the width, the
    /// planner and the request it wants sent, `retry_pending` (after the planner,
    /// never before), `refresh_selection`, the queued blocked-move line as the
    /// **last** refresh of the board, and one draw if anything changed.
    fn frame(self) {
        let (mut plan, mut draw, width, answered) = self.flags.with_value(|flags| {
            flags.frame.set(false);
            (
                flags.plan.replace(false),
                flags.draw.replace(false),
                flags.width.replace(false),
                flags.retry.replace(false),
            )
        });
        if width && self.sync_width() {
            plan = true;
            draw = true;
        }
        // The planner runs before every retry (FD N3), so an answer that comes
        // while a move waits asks for the planner too.
        if answered && self.move_pending() {
            plan = true;
        }
        if plan {
            self.state.update(ViewerState::view_changed);
            self.pump();
        }
        if plan || answered {
            draw |= self.retry_move();
        }
        if answered {
            self.state.update(ViewerState::refresh_selection);
            draw = true;
        }
        draw |= self.queued_line();
        // The hover preview: one hit test per frame, with the view as it is now
        // (FD H2). It draws nothing.
        if let Some((x, y)) = self.flags.with_value(|flags| flags.hover.take()) {
            self.show_hover(x, y);
        }
        if draw {
            self.draw_now();
        }
    }

    /// Whether a move waits for a load.
    fn move_pending(self) -> bool {
        self.state
            .with_untracked(|view| view.navigation().pending().is_some())
    }

    /// Retries the pending move, if there is one; every call ends in one
    /// outcome (FD N3). Returns whether this frame must draw. `Completed`,
    /// `Dropped` and `Exited` change what is shown, so they draw in this same
    /// frame; `Advanced` re-targeted the move and revealed a nearer edge, so the
    /// planner looks again at the next frame; `Waiting` changes nothing.
    fn retry_move(self) -> bool {
        if !self.move_pending() {
            return false;
        }
        let outcome = self.state.try_update(ViewerState::retry_pending).flatten();
        match outcome {
            Some(RetryOutcome::Completed) => {
                #[cfg(feature = "measure")]
                crate::measure::move_completed();
                // The completed move revealed its stop: what the planner wants
                // may have changed, and it was told inside the viewer.
                self.pump();
                true
            }
            Some(RetryOutcome::Dropped | RetryOutcome::Exited) => true,
            Some(RetryOutcome::Advanced) => {
                #[cfg(feature = "measure")]
                crate::measure::move_advanced();
                self.pump();
                self.flags.with_value(|flags| flags.plan.set(true));
                self.ensure_frame();
                true
            }
            Some(RetryOutcome::Waiting) | None => false,
        }
    }

    /// Appends the queued blocked-move line to the message list, as the last
    /// refresh of this frame's board (FD N7). Done without notifying the page
    /// unless a line was added, so a frame with nothing queued changes nothing.
    fn queued_line(self) -> bool {
        let added = self
            .state
            .try_update_untracked(ViewerState::append_blocked_line)
            .unwrap_or(false);
        if added {
            self.state.notify();
        }
        added
    }

    /// The canvas's width changed (a resize, or the first layout): the track
    /// the view and the planner use follows it, rounded down to whole CSS
    /// pixels. A width that is not a number or below one pixel is ignored
    /// (SC3, NFR10.4).
    pub fn request_width_check(self) {
        self.flags.with_value(|flags| flags.width.set(true));
        self.ensure_frame();
    }

    fn sync_width(self) -> bool {
        let Some(canvas) = self.canvas.get_untracked() else {
            return false;
        };
        let label = self.state.with_untracked(|view| view.layout().label_width);
        let Some(track) = sanitize_track_width(canvas.get_bounding_client_rect().width() - label)
        else {
            return false;
        };
        if track == self.state.with_untracked(ViewerState::track_width) {
            return false;
        }
        self.state.update(|view| view.set_track_width(track));
        true
    }

    fn draw_now(self) {
        let Some(canvas) = self.canvas.get_untracked() else {
            return;
        };
        #[cfg(feature = "measure")]
        crate::measure::draw_start();
        self.state.with_untracked(|view| draw::draw(&canvas, view));
        #[cfg(feature = "measure")]
        {
            crate::measure::draw_end();
            crate::measure::mark_draw_complete(&canvas);
        }
    }

    /// Sends the request that waits for the worker, if the worker is free.
    pub fn pump(self) {
        #[cfg(feature = "measure")]
        self.state.with_untracked(crate::measure::planned);
        let outgoing = self.state.try_update(ViewerState::next_outgoing).flatten();
        if let Some(outgoing) = outgoing {
            self.send(outgoing);
        }
    }

    /// Sends one request the session handed out and takes its answer in. In
    /// recorded mode (U7) the request is answered from the recorded set one
    /// animation frame later and the bridge is never called.
    pub fn send(self, outgoing: Outgoing) {
        #[cfg(feature = "measure")]
        crate::measure::sent(outgoing.id, outgoing.kind);
        spawn_local(async move {
            #[cfg(feature = "recorded")]
            if crate::recorded::is_recorded_mode() {
                let answer = crate::recorded::call_recorded(&outgoing.text).await;
                self.received_recorded(outgoing.id, answer);
                return;
            }
            let answer = call_worker(&outgoing).await;
            self.received(outgoing.id, answer);
        });
    }

    /// Task 1 for a recorded answer: the same receipt as [`Self::received`], with
    /// the fixture's name kept for the tile. A recorded answer never latches the
    /// bridge, so there is no console line here.
    #[cfg(feature = "recorded")]
    fn received_recorded(self, id: u64, answer: timetravel_viewer_core::RecordedAnswer) {
        let Some(received) = self
            .state
            .try_update(|view| view.answer_received_recorded(id, answer))
        else {
            return;
        };
        self.request_draw();
        self.request_retry();
        self.pump();
        if received.disposition == Disposition::Live {
            set_timeout(move || self.parsed(id), Duration::ZERO);
        }
    }

    /// Task 1, the answer arrived: the session reports whether it is live or
    /// superseded; a trap or a failed start latches the bridge and writes the
    /// one console line. The worker is free again, so the next request goes out
    /// at once (W5, "the next available slot"); a live answer is parsed in the
    /// next task.
    fn received(self, id: u64, answer: BridgeAnswer) {
        #[cfg(feature = "measure")]
        crate::measure::received(id, &answer);
        let Some(received) = self
            .state
            .try_update(|view| view.answer_received(id, answer))
        else {
            return;
        };
        if let Some(detail) = &received.console_detail {
            bridge::log_bridge_failure(detail);
        }
        self.request_draw();
        self.request_retry();
        self.pump();
        if received.disposition == Disposition::Live {
            set_timeout(move || self.parsed(id), Duration::ZERO);
        } else {
            #[cfg(feature = "measure")]
            crate::measure::discarded(id);
        }
    }

    /// Task 2, parse: the live answer's text is read; nothing else changes.
    fn parsed(self, id: u64) {
        self.state.update_untracked(|view| {
            view.answer_parsed(id);
        });
        #[cfg(feature = "measure")]
        crate::measure::parsed(
            id,
            self.state
                .with_untracked(|view| view.session().parsed_positions(id)),
        );
        set_timeout(move || self.applied(id), apply_wait(id));
    }

    /// Task 3, apply: the staleness rules are checked again, the result is
    /// stored, the planner has run inside the session, and a draw follows at the
    /// next frame.
    fn applied(self, id: u64) {
        #[cfg(feature = "measure")]
        crate::inject::applying(id);
        self.state.update(|view| {
            view.answer_applied(id);
        });
        // The exact request text of each applied miss goes to the console, once
        // (U7, FS D3). Nothing is drawn or announced for it.
        #[cfg(feature = "recorded")]
        for text in self
            .state
            .try_update_untracked(ViewerState::take_recorded_misses)
            .unwrap_or_default()
        {
            crate::recorded::log_miss(&text);
        }
        #[cfg(feature = "measure")]
        self.state
            .with_untracked(|view| crate::measure::applied(id, view));
        self.request_draw();
        self.request_retry();
        self.pump();
    }
}
