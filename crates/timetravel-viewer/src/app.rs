//! The viewer page: the settings bar, the status line, the timeline controls,
//! the Canvas 2D timeline and the inspector (frontend-components.md).
//!
//! The logic lives in `timetravel-viewer-core`; this module forwards what the
//! person does to one [`ViewerState`] and shows what it says. Engine and error
//! text only ever goes into a text node (a `{value}` in the view) or onto the
//! canvas as drawn text, never into markup (NFR10.9). The one console write is
//! in the bridge guard, for a failed start or a trapped call.

use leptos::ev;
use leptos::prelude::*;
use timetravel_viewer_core::{
    COUNTS_OPTIONS, GROUPING_OPTIONS, Key, Layout, METER_OPTIONS, Message, NOTHING_SELECTED,
    SettingsDraft, ViewerState,
};

use crate::{bridge, draw};

/// The accessible name of the timeline.
const TIMELINE_LABEL: &str = "Timeline: five rows of ticks, from 1/2 beat to 1/6 beat. Press Left, Right, Up or Down to move between ticks, and Enter to select the focused tick.";

fn key_of(event: &ev::KeyboardEvent) -> Option<Key> {
    // Shortcut keys and panning belong to U6; only the plain keys act here.
    if event.ctrl_key() || event.alt_key() || event.meta_key() || event.shift_key() {
        return None;
    }
    match event.key().as_str() {
        "ArrowLeft" => Some(Key::Left),
        "ArrowRight" => Some(Key::Right),
        "ArrowUp" => Some(Key::Up),
        "ArrowDown" => Some(Key::Down),
        "Enter" => Some(Key::Enter),
        _ => None,
    }
}

/// Presses Update grid: numbers the press, sends the request through the
/// bridge guard and applies the answer, so only the newest press can change
/// the result or the status.
fn update_grid(state: RwSignal<ViewerState>, settings: RwSignal<SettingsDraft>) {
    let submission = state
        .try_update(|view| {
            view.settings = settings.get_untracked();
            view.update_grid()
        })
        .flatten();
    let Some(submission) = submission else { return };
    leptos::task::spawn_local(async move {
        let answer = bridge::call_bridge(&submission.text).await;
        let answered = state.try_update(|view| view.receive(submission.sequence, answer));
        if let Some(detail) = answered.and_then(|answered| answered.console_detail) {
            bridge::log_bridge_failure(&detail);
        }
    });
}

#[component]
fn SettingsBar(
    settings: RwSignal<SettingsDraft>,
    on_update: impl Fn() + Copy + 'static,
) -> impl IntoView {
    let initial = settings.get_untracked();
    let counts = COUNTS_OPTIONS
        .iter()
        .map(|option| view! { <option value=option.id>{option.label}</option> })
        .collect_view();
    let meters = METER_OPTIONS
        .iter()
        .map(|option| view! { <option value=option.id>{option.id}</option> })
        .collect_view();
    let groupings = GROUPING_OPTIONS
        .iter()
        .map(|option| view! { <option value=option.id>{option.id}</option> })
        .collect_view();
    view! {
        <form
            on:submit=move |event: ev::SubmitEvent| {
                event.prevent_default();
                on_update();
            }
        >
            <div class="fields" role="group" aria-label="Settings">
                <label>
                    "Tempo (BPM)"
                    <input
                        class="mono"
                        size="6"
                        data-testid="settings-tempo-input"
                        prop:value=initial.tempo.clone()
                        on:input=move |event| {
                            settings.update(|draft| draft.tempo = event_target_value(&event))
                        }
                    />
                </label>
                <label>
                    "Counts"
                    <select
                        data-testid="settings-counts-select"
                        on:change=move |event| {
                            settings.update(|draft| {
                                draft.set_counts(&event_target_value(&event));
                            })
                        }
                    >
                        {counts}
                    </select>
                </label>
                <label>
                    "Meter"
                    <select
                        data-testid="settings-meter-select"
                        on:change=move |event| {
                            settings.update(|draft| {
                                draft.set_meter(&event_target_value(&event));
                            })
                        }
                    >
                        {meters}
                    </select>
                </label>
                <label>
                    "Grouping"
                    <select
                        data-testid="settings-grouping-select"
                        on:change=move |event| {
                            settings.update(|draft| {
                                draft.set_grouping(&event_target_value(&event));
                            })
                        }
                    >
                        {groupings}
                    </select>
                </label>
                <label>
                    "Sample rate (Hz)"
                    <input
                        class="mono"
                        size="8"
                        data-testid="settings-sample-rate-input"
                        prop:value=initial.sample_rate.clone()
                        on:input=move |event| {
                            settings.update(|draft| draft.sample_rate = event_target_value(&event))
                        }
                    />
                </label>
                <label>
                    "Start bar"
                    <input
                        class="mono"
                        size="4"
                        data-testid="settings-start-bar-input"
                        prop:value=initial.start_bar.clone()
                        on:input=move |event| {
                            settings.update(|draft| draft.start_bar = event_target_value(&event))
                        }
                    />
                </label>
                <label>
                    "Bars to show"
                    <input
                        class="mono"
                        size="4"
                        data-testid="settings-bars-input"
                        prop:value=initial.bars_to_show.clone()
                        on:input=move |event| {
                            settings.update(|draft| draft.bars_to_show = event_target_value(&event))
                        }
                    />
                </label>
                <button type="submit" class="primary" data-testid="update-grid-button">
                    "Update grid"
                </button>
            </div>
        </form>
    }
}

#[component]
fn StatusLines(state: RwSignal<ViewerState>) -> impl IntoView {
    let line = move |wanted_alert: bool| {
        state.with(|view| {
            view.status()
                .filter(|message| message.is_alert() == wanted_alert)
                .map(Message::line)
                .unwrap_or_default()
        })
    };
    view! {
        <div class="status-area">
            <p
                class="status"
                class:has-text=move || !line(false).is_empty()
                role="status"
                data-testid="status-line"
            >
                {move || line(false)}
            </p>
            <p
                class="status alert"
                class:has-text=move || !line(true).is_empty()
                role="alert"
                data-testid="error-line"
            >
                <span class="status-mark" aria-hidden="true">
                    {move || if line(true).is_empty() { "" } else { "! " }}
                </span>
                <span data-testid="error-text">{move || line(true)}</span>
            </p>
        </div>
    }
}

#[component]
fn Inspector(state: RwSignal<ViewerState>) -> impl IntoView {
    let readout = Memo::new(move |_| state.with(ViewerState::readout));
    view! {
        <section class="inspector" aria-labelledby="inspector-heading" data-testid="inspector">
            <h2 id="inspector-heading">"Selected tick"</h2>
            {move || match readout.get().selected {
                None => view! { <p data-testid="inspector-empty">{NOTHING_SELECTED}</p> }.into_any(),
                Some(tick) => {
                    view! {
                        <dl class="readout">
                            <dt>"Position"</dt>
                            <dd data-testid="inspector-position">{tick.bar_beat}</dd>
                            <dt>"Exact position"</dt>
                            <dd data-testid="inspector-exact-position">{tick.exact_position}</dd>
                            <dt>"Elapsed from origin"</dt>
                            <dd data-testid="inspector-elapsed">{tick.elapsed}</dd>
                            <dt>"Frame"</dt>
                            <dd class="frame" data-testid="inspector-frame">{tick.frame}</dd>
                            <dt>"Shared by"</dt>
                            <dd data-testid="inspector-shared-by">{tick.shared_by}</dd>
                        </dl>
                    }
                        .into_any()
                }
            }}
            <p id="inspector-focus-line" aria-live="polite" data-testid="inspector-focus-line">
                {move || readout.get().focus_line}
            </p>
        </section>
    }
}

#[component]
fn Timeline(state: RwSignal<ViewerState>) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let layout = Layout::STANDARD;
    // Redraw when the grid, the viewport, the selection or the focus changes.
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        state.with(|view| draw::draw(&canvas, view));
        #[cfg(feature = "measure")]
        crate::measure::mark_draw_complete(&canvas);
    });
    let on_keydown = move |event: ev::KeyboardEvent| {
        let Some(key) = key_of(&event) else { return };
        if state.try_update(|view| view.key(key)).unwrap_or(false) {
            event.prevent_default();
        }
    };
    let on_click = move |event: ev::MouseEvent| {
        let (x, y) = (f64::from(event.offset_x()), f64::from(event.offset_y()));
        state.update(|view| {
            view.click_at(x, y, &Layout::STANDARD);
        });
    };
    view! {
        <canvas
            node_ref=canvas_ref
            class="timeline-canvas"
            tabindex="0"
            role="group"
            aria-label=TIMELINE_LABEL
            aria-describedby="inspector-focus-line"
            data-testid="timeline-canvas"
            style=format!("width:{}px;height:{}px", layout.width(), layout.height())
            on:keydown=on_keydown
            on:click=on_click
            on:focus=move |_| state.update(ViewerState::focus_gained)
            on:blur=move |_| state.update(ViewerState::focus_lost)
        >
            "The timeline is drawn on a canvas. The selected tick is described in the Selected tick section below."
        </canvas>
    }
}

/// The whole page.
#[component]
pub fn App() -> impl IntoView {
    let state = RwSignal::new(ViewerState::new());
    let settings = RwSignal::new(SettingsDraft::default());
    let on_update = move || update_grid(state, settings);
    view! {
        <header>
            <h1>"TimeTravel"</h1>
            <SettingsBar settings on_update />
            <StatusLines state />
        </header>
        <main>
            <div class="controls" role="group" aria-label="Timeline controls">
                <button
                    type="button"
                    data-testid="zoom-in-button"
                    on:click=move |_| state.update(ViewerState::zoom_in)
                >
                    "Zoom in"
                </button>
                <button
                    type="button"
                    data-testid="zoom-out-button"
                    on:click=move |_| state.update(ViewerState::zoom_out)
                >
                    "Zoom out"
                </button>
                <button
                    type="button"
                    data-testid="fit-range-button"
                    on:click=move |_| state.update(ViewerState::fit_range)
                >
                    "Fit range"
                </button>
            </div>
            <h2>"Timeline"</h2>
            <Timeline state />
            <Inspector state />
        </main>
    }
}
