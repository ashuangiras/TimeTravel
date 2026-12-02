//! The viewer page: the skip link, the settings bar, the two live regions, the
//! timeline controls, the row labels, the Canvas 2D timeline and the inspector
//! (frontend-components.md, logical-components.md "Page structure").
//!
//! The logic lives in `timetravel-viewer-core`; this module forwards what the
//! person does to one [`ViewerState`] and shows what it says. Engine and error
//! text only ever goes into a text node (a `{value}` in the view) or onto the
//! canvas as drawn text, never into markup (NFR10.9, SC1). The one console write
//! is in the bridge guard, for a failed start or a trapped call. Requests go to
//! the worker, and answers come back, through [`Scheduler`].

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use timetravel_viewer_core::{
    AddOutcome, COUNTS_OPTIONS, GROUPING_OPTIONS, Hit, Key, Layout, METER_OPTIONS, MessageBoard,
    NOTHING_SELECTED, RemoveFocus, RemoveOutcome, SettingsDraft, SettingsField, ViewerState,
};
use wasm_bindgen::JsCast;

use crate::pointer::Pointer;
use crate::scheduler::Scheduler;

/// The id of the alert region, which an invalid field points to.
const ALERT_AREA_ID: &str = "alert-area";

/// The instructions the canvas's accessible description points at (the design
/// names the keys of Bolt 6, + - 0, Shift and Home or End, which U6 adds: this
/// text says only what works now).
const TIMELINE_INSTRUCTIONS: &str = "Rows of ticks, in the order of the row labels. Press Left, Right, Up or Down to move between ticks, and Enter to select the focused tick. With a mouse, drag to pan, scroll to zoom at the pointer, and use the bar under the rows to move.";

/// The heading of the single-frame inset (FD T7).
const SINGLE_FRAME_HEADING: &str = "Single-frame zoom";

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

/// Gives keyboard focus to the element with this `data-testid`, if it exists.
fn focus_testid(testid: &str) {
    let selector = format!("[data-testid=\"{testid}\"]");
    let element = document().query_selector(&selector).ok().flatten();
    if let Some(element) =
        element.and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        element.focus().ok();
    }
}

/// The settings field a problem names, as the testid of its input.
const fn field_testid(field: SettingsField) -> &'static str {
    match field {
        SettingsField::SampleRate => "settings-sample-rate-input",
        SettingsField::StartBar => "settings-start-bar-input",
        SettingsField::BarsToShow => "settings-bars-input",
    }
}

/// Presses Update grid: numbers the update and sends its first window to the
/// worker, so only the newest update can change the result or the status. Focus
/// goes to the first invalid field (S1), or stays on Update grid, which is never
/// disabled (U1).
fn update_grid(
    state: RwSignal<ViewerState>,
    settings: RwSignal<SettingsDraft>,
    scheduler: Scheduler,
) {
    let outgoing = state
        .try_update(|view| {
            view.settings = settings.get_untracked();
            view.update_grid()
        })
        .flatten();
    match state.with_untracked(ViewerState::invalid_field) {
        Some(field) => focus_testid(field_testid(field)),
        None => focus_testid("update-grid-button"),
    }
    if let Some(outgoing) = outgoing {
        scheduler.send(outgoing);
    }
    scheduler.request_draw();
}

/// One text field of the settings bar. An invalid one carries the text marker
/// "Problem:" and points at the alert region (S1).
#[component]
fn SettingsText(
    label: &'static str,
    testid: &'static str,
    size: &'static str,
    field: Option<SettingsField>,
    state: RwSignal<ViewerState>,
    initial: String,
    on_input: impl Fn(String) + Copy + 'static,
) -> impl IntoView {
    let invalid = move || field.is_some() && state.with(ViewerState::invalid_field) == field;
    view! {
        <label>
            <span>
                {label} <Show when=invalid>
                    <span class="problem-mark" data-testid=format!("{testid}-problem")>
                        " Problem:"
                    </span>
                </Show>
            </span>
            <input
                class="mono"
                size=size
                data-testid=testid
                prop:value=initial
                aria-invalid=move || invalid().then_some("true")
                aria-describedby=move || invalid().then_some(ALERT_AREA_ID)
                on:input=move |event| on_input(event_target_value(&event))
            />
        </label>
    }
}

#[component]
fn SettingsBar(
    settings: RwSignal<SettingsDraft>,
    state: RwSignal<ViewerState>,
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
    let button_text = Memo::new(move |_| state.with(ViewerState::update_button_text));
    view! {
        <form
            on:submit=move |event: ev::SubmitEvent| {
                event.prevent_default();
                on_update();
            }
        >
            <div class="fields" role="group" aria-label="Settings">
                <SettingsText
                    label="Tempo (BPM)"
                    testid="settings-tempo-input"
                    size="6"
                    field=None
                    state
                    initial=initial.tempo.clone()
                    on_input=move |value| settings.update(|draft| draft.tempo = value)
                />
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
                <SettingsText
                    label="Sample rate (Hz)"
                    testid="settings-sample-rate-input"
                    size="8"
                    field=Some(SettingsField::SampleRate)
                    state
                    initial=initial.sample_rate.clone()
                    on_input=move |value| settings.update(|draft| draft.sample_rate = value)
                />
                <SettingsText
                    label="Start bar"
                    testid="settings-start-bar-input"
                    size="4"
                    field=Some(SettingsField::StartBar)
                    state
                    initial=initial.start_bar.clone()
                    on_input=move |value| settings.update(|draft| draft.start_bar = value)
                />
                <SettingsText
                    label="Bars to show"
                    testid="settings-bars-input"
                    size="4"
                    field=Some(SettingsField::BarsToShow)
                    state
                    initial=initial.bars_to_show.clone()
                    on_input=move |value| settings.update(|draft| draft.bars_to_show = value)
                />
                <button type="submit" class="primary" data-testid="update-grid-button">
                    {move || button_text.get()}
                </button>
            </div>
        </form>
    }
}

/// The one polite status region and the one alert region, both fed by the one
/// message list (M1). Every batch of messages is a new set of elements, so a
/// line is announced once when it appears, and again only when it is said again.
#[component]
fn StatusLines(state: RwSignal<ViewerState>) -> impl IntoView {
    let board = Memo::new(move |_| state.with(|view| view.board().clone()));
    let statuses = move || {
        board.with(|board: &MessageBoard| {
            board
                .status()
                .map(|message| (board.generation(), 0_usize, message.line()))
                .into_iter()
                .collect::<Vec<_>>()
        })
    };
    let alerts = move || {
        board.with(|board: &MessageBoard| {
            board
                .alerts()
                .iter()
                .enumerate()
                .map(|(index, message)| (board.generation(), index, message.line()))
                .collect::<Vec<_>>()
        })
    };
    view! {
        <div class="status-area">
            <div
                class="status"
                class:has-text=move || board.with(|board| board.status().is_some())
                role="status"
                data-testid="status-line"
            >
                <For each=statuses key=|line| (line.0, line.1) let:line>
                    <span>{line.2}</span>
                </For>
            </div>
            <div
                id=ALERT_AREA_ID
                class="status alert"
                class:has-text=move || board.with(|board| !board.alerts().is_empty())
                role="alert"
                data-testid="error-line"
            >
                <For each=alerts key=|line| (line.0, line.1) let:line>
                    <p class="alert-line">
                        <span class="status-mark" aria-hidden="true">
                            "! "
                        </span>
                        <span data-testid="error-text">{line.2}</span>
                    </p>
                </For>
            </div>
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

/// The labels of the rows, each with its Remove button: real elements beside
/// the canvas, in the order of the rows (Tab order: after Timeline controls,
/// before the timeline).
#[component]
fn RowLabels(state: RwSignal<ViewerState>, on_remove: Callback<u64>) -> impl IntoView {
    let labels = Memo::new(move |_| state.with(ViewerState::row_labels));
    view! {
        <div class="row-labels" role="group" aria-label="Rows" data-testid="row-labels">
            <For each=move || labels.get() key=|row| row.division let:row>
                {
                    let division = row.division;
                    let description = move || {
                        labels
                            .with(|all| {
                                all.iter()
                                    .find(|label| label.division == division)
                                    .map(|label| label.description.clone())
                            })
                            .unwrap_or_default()
                    };
                    let described_by = format!("row-{division}-description");
                    let description_id = described_by.clone();
                    view! {
                        <div
                            class="row-label"
                            role="group"
                            aria-label=format!("{} row", row.text)
                            aria-describedby=described_by
                            data-testid=format!("row-{division}")
                        >
                            <span class="row-label-text">{row.text.clone()}</span>
                            <span class="sr-only" id=description_id>
                                {description}
                            </span>
                            <button
                                type="button"
                                class="row-remove"
                                aria-label=row.remove_name.clone()
                                data-testid=format!("row-{division}-remove-button")
                                on:click=move |_| on_remove.run(division)
                            >
                                "Remove"
                            </button>
                        </div>
                    }
                }
            </For>
        </div>
    }
}

#[component]
fn Timeline(
    state: RwSignal<ViewerState>,
    canvas_ref: NodeRef<html::Canvas>,
    on_remove: Callback<u64>,
    pointer: Pointer,
    scheduler: Scheduler,
) -> impl IntoView {
    let layout = Memo::new(move |_| state.with(ViewerState::layout));
    let at_floor = Memo::new(move |_| state.with(ViewerState::at_floor));
    let on_keydown = move |event: ev::KeyboardEvent| {
        let Some(key) = key_of(&event) else { return };
        if state.try_update(|view| view.key(key)).unwrap_or(false) {
            event.prevent_default();
            // A selection pins its bar's tile (W4): send what the session asks.
            scheduler.pump();
        }
    };
    view! {
        <p id="timeline-instructions" class="timeline-instructions" data-testid="timeline-instructions">
            {TIMELINE_INSTRUCTIONS}
        </p>
        <div class="timeline" data-testid="timeline">
            <RowLabels state on_remove />
            <canvas
                node_ref=canvas_ref
                class="timeline-canvas"
                tabindex="0"
                role="group"
                aria-label="Timeline"
                aria-describedby="timeline-instructions"
                data-testid="timeline-canvas"
                style=move || format!("height:{}px", layout.get().height())
                on:keydown=on_keydown
                on:pointerdown=move |event| pointer.down(&event)
                on:pointermove=move |event| pointer.moved(&event)
                on:pointerup=move |event| pointer.up(&event)
                on:pointercancel=move |event| pointer.cancel(&event)
                on:lostpointercapture=move |event| pointer.cancel(&event)
                on:focus=move |_| state.update(ViewerState::focus_gained)
                on:blur=move |_| state.update(ViewerState::focus_lost)
            >
                "The timeline is drawn on a canvas. The selected tick is described in the Selected tick section below."
            </canvas>
            <Show when=move || at_floor.get()>
                <h3
                    class="inset-heading"
                    data-testid="inset-heading"
                    style=move || format!("top:{}px", layout.get().inset_top() + 2.0)
                >
                    {SINGLE_FRAME_HEADING}
                </h3>
            </Show>
        </div>
    }
}

/// Zoom in, Zoom out, Fit range, and the Add field with Add (R1, R2, R6).
#[component]
fn TimelineControls(
    state: RwSignal<ViewerState>,
    scheduler: Scheduler,
    on_add: impl Fn() + Copy + 'static,
    add_text: RwSignal<String>,
) -> impl IntoView {
    let zoom = move |change: fn(&mut ViewerState)| {
        state.update(change);
        scheduler.pump();
        // The planner looks at the new view once more at the next frame, as it
        // does after every change of view (PD5).
        scheduler.request_plan();
    };
    view! {
        <section class="controls" aria-label="Timeline controls">
            <button
                type="button"
                data-testid="zoom-in-button"
                on:click=move |_| zoom(ViewerState::zoom_in)
            >
                "Zoom in"
            </button>
            <button
                type="button"
                data-testid="zoom-out-button"
                on:click=move |_| zoom(ViewerState::zoom_out)
            >
                "Zoom out"
            </button>
            <button
                type="button"
                data-testid="fit-range-button"
                on:click=move |_| zoom(ViewerState::fit_range)
            >
                "Fit range"
            </button>
            <form
                class="add-row"
                on:submit=move |event: ev::SubmitEvent| {
                    event.prevent_default();
                    on_add();
                }
            >
                <label class="inline-label">
                    "Add row 1/"
                    <input
                        class="mono"
                        size="7"
                        inputmode="numeric"
                        autocomplete="off"
                        data-testid="add-row-input"
                        prop:value=move || add_text.get()
                        on:input=move |event| add_text.set(event_target_value(&event))
                    />
                </label>
                <button type="submit" data-testid="add-row-button">
                    "Add"
                </button>
            </form>
        </section>
    }
}

/// The whole page.
#[component]
pub fn App() -> impl IntoView {
    let state = RwSignal::new(ViewerState::new());
    let settings = RwSignal::new(SettingsDraft::default());
    let add_text = RwSignal::new(String::new());
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let scheduler = Scheduler::new(state, canvas_ref);
    // The track the canvas draws is the width the floor and the planner use; it
    // follows the canvas's real width once the page has laid it out.
    state.update_untracked(|view| view.set_track_width(Layout::STANDARD.track_width as u32));
    Effect::new(move |_| scheduler.request_width_check());
    // The listener lives as long as the page does.
    let _resize = window_event_listener(ev::resize, move |_| scheduler.request_width_check());
    // The handler the timeline publishes every click's hit to (contract H2): until
    // Bolt 6 it is U1's click through the interim port, then whatever the
    // selection needs from the engine is sent.
    let on_hit = Callback::new(move |hit: Hit| {
        state.update(|view| {
            view.publish_hit(&hit);
        });
        scheduler.pump();
        scheduler.request_draw();
    });
    let pointer = Pointer::new(state, canvas_ref, scheduler, on_hit);
    // The wheel listener is not passive, so that scrolling is prevented over the
    // canvas only (FD T3): a delegated or window-level listener could not do it.
    canvas_ref.on_load(move |canvas| pointer.install_wheel(&canvas));
    #[cfg(feature = "measure")]
    crate::measure::install_hook(state, scheduler);
    // Anything that changes the state is drawn at the next animation frame.
    Effect::new(move |_| {
        state.track();
        scheduler.request_draw();
    });
    let on_update = move || update_grid(state, settings, scheduler);
    let on_add = move || {
        let text = add_text.get_untracked();
        let outcome = state.try_update(|view| view.add_row(&text));
        if matches!(outcome, Some(AddOutcome::Added { .. })) {
            add_text.set(String::new());
        }
        scheduler.pump();
        scheduler.request_draw();
    };
    let on_remove = Callback::new(move |division: u64| {
        let outcome = state.try_update(|view| view.remove_row(division));
        if !matches!(outcome, Some(RemoveOutcome::Removed { .. })) {
            return;
        }
        let target = state
            .try_update(ViewerState::take_focus_after_remove)
            .flatten();
        scheduler.pump();
        scheduler.request_draw();
        // The row list is redrawn first; focus follows it (R5).
        request_animation_frame(move || match target {
            Some(RemoveFocus::RemoveButton(next)) => {
                focus_testid(&format!("row-{next}-remove-button"));
            }
            Some(RemoveFocus::AddField) => focus_testid("add-row-input"),
            None => {}
        });
    });
    view! {
        <a
            class="skip-link"
            href="#main"
            data-testid="skip-link"
            on:click=move |event: ev::MouseEvent| {
                event.prevent_default();
                focus_testid("main-landmark");
            }
        >
            "Skip to main content"
        </a>
        <header>
            <h1>"TimeTravel"</h1>
            <section aria-labelledby="settings-heading">
                <h2 id="settings-heading">"Timeline settings"</h2>
                <SettingsBar settings state on_update />
            </section>
            <StatusLines state />
        </header>
        <main id="main" tabindex="-1" data-testid="main-landmark">
            <TimelineControls state scheduler on_add add_text />
            <h2>"Timeline"</h2>
            <Timeline state canvas_ref on_remove pointer scheduler />
            <Inspector state />
        </main>
    }
}
