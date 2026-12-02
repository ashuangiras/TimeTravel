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

use std::cell::Cell;
use std::time::Duration;

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use timetravel_viewer_core::{
    BridgeAnswer, Disposition, Outgoing, ViewerState, sanitize_track_width,
};

use crate::{bridge, draw};

/// What the scheduler remembers between frames.
#[derive(Default)]
struct Flags {
    /// Something that is drawn has changed since the last draw.
    draw: Cell<bool>,
    /// The view has changed since the planner last ran.
    plan: Cell<bool>,
    /// An animation frame is already asked for.
    frame: Cell<bool>,
    /// The canvas's width may have changed (a resize or the first layout).
    width: Cell<bool>,
}

/// The scheduler of one page. It is `Copy`: it holds handles only.
#[derive(Clone, Copy)]
pub struct Scheduler {
    state: RwSignal<ViewerState>,
    canvas: NodeRef<html::Canvas>,
    flags: StoredValue<Flags, LocalStorage>,
}

impl Scheduler {
    /// A scheduler for the page's state and its timeline canvas.
    pub fn new(state: RwSignal<ViewerState>, canvas: NodeRef<html::Canvas>) -> Self {
        Self {
            state,
            canvas,
            flags: StoredValue::new_local(Flags::default()),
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

    fn ensure_frame(self) {
        let first = self.flags.with_value(|flags| !flags.frame.replace(true));
        if first {
            request_animation_frame(move || self.frame());
        }
    }

    /// The animation frame: the planner once if the view changed, the request
    /// it wants sent if the worker is free, then one draw if anything changed.
    fn frame(self) {
        let (mut plan, mut draw, width) = self.flags.with_value(|flags| {
            flags.frame.set(false);
            (
                flags.plan.replace(false),
                flags.draw.replace(false),
                flags.width.replace(false),
            )
        });
        if width && self.sync_width() {
            plan = true;
            draw = true;
        }
        if plan {
            self.state.update(ViewerState::view_changed);
            self.pump();
        }
        if draw {
            self.draw_now();
        }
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

    /// Sends one request the session handed out and takes its answer in.
    pub fn send(self, outgoing: Outgoing) {
        #[cfg(feature = "measure")]
        crate::measure::sent(outgoing.id, outgoing.kind);
        spawn_local(async move {
            let answer = bridge::call_bridge(&outgoing.text).await;
            self.received(outgoing.id, answer);
        });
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
        set_timeout(move || self.applied(id), Duration::ZERO);
    }

    /// Task 3, apply: the staleness rules are checked again, the result is
    /// stored, the planner has run inside the session, and a draw follows at the
    /// next frame.
    fn applied(self, id: u64) {
        self.state.update(|view| {
            view.answer_applied(id);
        });
        #[cfg(feature = "measure")]
        self.state
            .with_untracked(|view| crate::measure::applied(id, view));
        self.request_draw();
        self.pump();
    }
}
