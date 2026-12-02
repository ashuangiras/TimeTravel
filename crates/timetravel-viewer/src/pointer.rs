//! Pointer interaction with the timeline canvas (FD T3 to T6, T11, T12; SC3;
//! NFR10.4): press, move and release with pointer capture, a click versus a
//! drag at 4 CSS pixels, the wheel, and the scrollbar.
//!
//! This module reads events, sanitizes their values with the viewer logic's own
//! functions (finite, inside the box, a non-zero `deltaY`; a captured drag may
//! leave the box), and forwards plain values to [`ViewerState`]. It decides no
//! musical or view arithmetic. A click runs the hit test **once**, at the
//! release point, and publishes the result to the handler registered at start-up
//! (contract H2), which until Bolt 6 is U1's click through the interim port; a
//! drag publishes no hit. A pointer move with no button down is not a gesture:
//! it asks the scheduler for the hover preview once per animation frame (FD H2),
//! and a press, the wheel and leaving the canvas take the preview away. The
//! planner is asked to look at the view once per animation frame by the
//! scheduler, however many pointer events there were. U5 adds no key behaviour.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use timetravel_viewer_core::{
    Gesture, GestureEnd, Hit, Layout, Ratio, ViewerState, sanitize_drag, sanitize_press,
    sanitize_wheel,
};

use crate::scheduler::Scheduler;

/// What an active gesture is.
enum Active {
    /// A press on the rows or the ruler: a click until it moves 4 px.
    Canvas {
        pointer: i32,
        gesture: Gesture,
        start: (Ratio, Ratio),
    },
    /// A press on the scrollbar thumb (T11).
    Thumb {
        pointer: i32,
        press_x: i32,
        start: (Ratio, Ratio),
    },
}

impl Active {
    const fn pointer(&self) -> i32 {
        match self {
            Self::Canvas { pointer, .. } | Self::Thumb { pointer, .. } => *pointer,
        }
    }
}

/// The pointer handlers of one timeline canvas. `Copy`: handles only.
#[derive(Clone, Copy)]
pub struct Pointer {
    state: RwSignal<ViewerState>,
    canvas: NodeRef<html::Canvas>,
    scheduler: Scheduler,
    on_hit: Callback<Hit>,
    active: StoredValue<Option<Active>, LocalStorage>,
}

impl Pointer {
    /// The handlers for the page's state and canvas; `on_hit` is the handler
    /// registered at start-up, to which every click's hit is published.
    pub fn new(
        state: RwSignal<ViewerState>,
        canvas: NodeRef<html::Canvas>,
        scheduler: Scheduler,
        on_hit: Callback<Hit>,
    ) -> Self {
        Self {
            state,
            canvas,
            scheduler,
            on_hit,
            active: StoredValue::new_local(None),
        }
    }

    fn layout(self) -> Layout {
        self.state.with_untracked(ViewerState::layout)
    }

    /// The pointer's place on the canvas in CSS pixels (not yet sanitized).
    fn place(self, event: &ev::PointerEvent) -> Option<(f64, f64)> {
        let canvas = self.canvas.get_untracked()?;
        let rect = canvas.get_bounding_client_rect();
        Some((
            f64::from(event.client_x()) - rect.left(),
            f64::from(event.client_y()) - rect.top(),
        ))
    }

    fn capture(self, event: &ev::PointerEvent, on: bool) {
        if let Some(canvas) = self.canvas.get_untracked() {
            let id = event.pointer_id();
            if on {
                canvas.set_pointer_capture(id).ok();
            } else {
                canvas.release_pointer_capture(id).ok();
            }
        }
    }

    /// The view changed by a pointer: the planner looks at it at the next frame.
    fn changed(self) {
        self.scheduler.request_plan();
    }

    /// `pointerdown`: starts a gesture (the primary button only). A press hides
    /// the hover preview (FD H2).
    pub fn down(self, event: &ev::PointerEvent) {
        self.scheduler.clear_hover();
        if event.button() != 0 || !event.is_primary() {
            return;
        }
        let layout = self.layout();
        let box_size = (layout.width(), layout.height());
        let Some((x, y)) = self
            .place(event)
            .and_then(|(x, y)| sanitize_press(x, y, box_size))
        else {
            return;
        };
        let Some(start) = self.state.with_untracked(ViewerState::view_snapshot) else {
            return;
        };
        let pointer = event.pointer_id();
        let on_strip = f64::from(y) >= layout.scrollbar_top()
            && f64::from(y) < layout.scrollbar_top() + Layout::SCROLLBAR_HEIGHT;
        let track_x = f64::from(x) - layout.label_width;
        if on_strip && (0.0..layout.track_width).contains(&track_x) {
            self.press_scrollbar(event, (pointer, x, track_x as i32), start);
            return;
        }
        self.active.set_value(Some(Active::Canvas {
            pointer,
            gesture: Gesture::press(x, y),
            start,
        }));
        self.capture(event, true);
    }

    /// A press on the scrollbar strip: on the thumb it starts a thumb drag, on
    /// the track outside the thumb the view moves one visible span toward the
    /// press (T11).
    fn press_scrollbar(self, event: &ev::PointerEvent, at: (i32, i32, i32), start: (Ratio, Ratio)) {
        let (pointer, press_x, track_x) = at;
        let on_thumb = self.state.with_untracked(|view| {
            view.viewport().is_some_and(|view| {
                let bar = view.scrollbar();
                let x = f64::from(track_x);
                x >= bar.thumb_start && x < bar.thumb_start + bar.thumb_width
            })
        });
        if on_thumb {
            self.active.set_value(Some(Active::Thumb {
                pointer,
                press_x,
                start,
            }));
            self.capture(event, true);
        } else {
            let moved = self
                .state
                .try_update(|view| view.click_scroll_track(track_x))
                .unwrap_or(false);
            if moved {
                self.changed();
            }
        }
    }

    /// `pointermove`: while a gesture is active, a captured pointer may leave
    /// the box (its point is clamped into it); a click becomes a drag at 4 px.
    pub fn moved(self, event: &ev::PointerEvent) {
        let layout = self.layout();
        let box_size = (layout.width(), layout.height());
        let Some((x, y)) = self
            .place(event)
            .and_then(|(x, y)| sanitize_drag(x, y, box_size))
        else {
            return;
        };
        let pointer = event.pointer_id();
        // No gesture and no button down: the pointer is only passing over the
        // canvas, so the hover preview asks the hit test at the next frame
        // (FD H2); a drag shows none.
        if event.buttons() == 0 && self.active.with_value(Option::is_none) {
            self.scheduler.request_hover(x, y);
            return;
        }
        self.scheduler.clear_hover();
        let mut pan: Option<(Ratio, Ratio, i32, bool)> = None;
        self.active.update_value(|active| match active {
            Some(Active::Canvas {
                pointer: id,
                gesture,
                start,
            }) if *id == pointer => {
                if let Some(dx) = gesture.moved(x, y) {
                    pan = Some((start.0.clone(), start.1.clone(), dx, false));
                }
            }
            Some(Active::Thumb {
                pointer: id,
                press_x,
                start,
            }) if *id == pointer => {
                pan = Some((start.0.clone(), start.1.clone(), x - *press_x, true));
            }
            _ => {}
        });
        let Some((origin, span, dx, thumb)) = pan else {
            return;
        };
        let start = (origin, span);
        let moved = self
            .state
            .try_update(|view| {
                if thumb {
                    view.drag_thumb_from(&start, dx)
                } else {
                    view.drag_from(&start, dx)
                }
            })
            .unwrap_or(false);
        if moved {
            self.changed();
        }
    }

    /// `pointerup`: a release below 4 px is a click, whose hit is published
    /// once; a drag publishes nothing.
    pub fn up(self, event: &ev::PointerEvent) {
        let Some(active) = self.take(event) else {
            return;
        };
        self.capture(event, false);
        let Active::Canvas { gesture, .. } = active else {
            return;
        };
        let layout = self.layout();
        let Some((x, y)) = self
            .place(event)
            .and_then(|(x, y)| sanitize_drag(x, y, (layout.width(), layout.height())))
        else {
            return;
        };
        if let GestureEnd::Click { x, y } = gesture.release(x, y) {
            let hit = self
                .state
                .with_untracked(|view| view.hit_at(f64::from(x), f64::from(y)));
            self.on_hit.run(hit);
        }
    }

    /// `pointercancel` and a lost capture: the gesture ends with no hit.
    pub fn cancel(self, event: &ev::PointerEvent) {
        // Nothing is published and the view stays where the drag left it.
        let _ = self.take(event);
    }

    /// Takes the active gesture of this pointer, if there is one.
    fn take(self, event: &ev::PointerEvent) -> Option<Active> {
        let pointer = event.pointer_id();
        let mut taken = None;
        self.active.update_value(|active| {
            if active.as_ref().is_some_and(|a| a.pointer() == pointer) {
                taken = active.take();
            }
        });
        taken
    }

    /// Listens for the wheel on the canvas itself with a non-passive listener,
    /// so that the page's scroll can be prevented over the canvas only.
    pub fn install_wheel(self, canvas: &web_sys::HtmlCanvasElement) {
        use wasm_bindgen::JsCast;
        let handler = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::WheelEvent)>::new(
            move |event: web_sys::WheelEvent| self.wheel(&event),
        );
        let options = web_sys::AddEventListenerOptions::new();
        options.set_passive(false);
        canvas
            .add_event_listener_with_callback_and_add_event_listener_options(
                "wheel",
                handler.as_ref().unchecked_ref(),
                &options,
            )
            .ok();
        handler.forget();
    }

    /// `pointerleave`: the pointer left the canvas, so the hover preview goes
    /// (FD H2).
    pub fn leave(self) {
        self.scheduler.clear_hover();
    }

    /// `wheel`: one factor-of-two step per notch, anchored on the pointer. The
    /// page's own scroll is prevented only here, over the canvas. The hover
    /// preview goes with the first notch (FD H2).
    pub fn wheel(self, event: &web_sys::WheelEvent) {
        event.prevent_default();
        self.scheduler.clear_hover();
        let Some(canvas) = self.canvas.get_untracked() else {
            return;
        };
        let rect = canvas.get_bounding_client_rect();
        let layout = self.layout();
        let Some(step) = sanitize_wheel(
            f64::from(event.client_x()) - rect.left(),
            f64::from(event.client_y()) - rect.top(),
            event.delta_y(),
            (layout.width(), layout.height()),
        ) else {
            return;
        };
        let moved = self
            .state
            .try_update(|view| view.wheel(step, &layout))
            .unwrap_or(false);
        if moved {
            self.changed();
        }
    }
}
