//! `GridSession` and `Submission` (BR7.3, BR7.4) with the bridge-call guard and
//! the latched bridge failure (NFR10.12, NFR10.13).
//!
//! Every Update grid press takes the next sequence number; only the newest
//! press may change the displayed grid or the status line. A press whose
//! fields cannot be read supersedes any pending request and makes no call.
//!
//! The bridge is a replaceable seam ([`Bridge`]): the page calls the real
//! WebAssembly module through it, and tests use a stub that returns a document,
//! fails to start or traps. The **guard** is [`GridSession::answer`]: a failed
//! start ([`BridgeAnswer::StartFailed`]) or a trapped call
//! ([`BridgeAnswer::Trapped`]) is the error answer for the submission that made
//! the call, shown as the shared `internal-failure` error. It keeps the
//! displayed grid, and it latches the bridge as failed so later presses show
//! the same error without calling the bridge until the page is reloaded. The
//! detail for the browser console is returned, never written here.

use std::collections::BTreeMap;

use timetravel_contract::{
    ContractError, GridRequest, GridResult, Outcome, decode_outcome, encode_request,
};

use crate::bridge_gate::{BridgeGate, RequestKind};
use crate::estimate::range_extent;
use crate::grid::{DisplayedGrid, PositionKey, Tick};
use crate::membership::{Members, MembershipState, UncheckedReason};
use crate::message::{LATCHED_ENGINE_FAILURE, Message, texts};
use crate::planner::{
    Action, FetchKind, Plan, PlanInput, RequestMemory, RowPlan, RowSegment, RowState,
    WindowRequest, first_window, member_request, pin_request, plan as plan_view,
};
use crate::ratio::Ratio;
use crate::rows::{AddRefusal, RowList};
use crate::settings::SettingsDraft;
use crate::tiles::{
    Neighbour, StopSearch, TickRef, Tile, TileStore, UnavailableGroup, UnavailableSpan,
};
use crate::viewport::Viewport;

/// The track width, in CSS pixels, until the page reports the canvas's own.
const DEFAULT_TRACK_PX: u32 = 1_200;

/// What the bridge call gave back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BridgeAnswer {
    /// The outcome document (a result or an error), as text.
    Document(String),
    /// The WebAssembly module could not load or start; the detail is for the
    /// console.
    StartFailed(String),
    /// The call trapped; the detail is for the console.
    Trapped(String),
    /// The answer text was over the cap (8,388,608 UTF-16 code units, checked in
    /// the worker before posting); the detail carries the length. A failure of
    /// that one request only: the bridge is not latched (PD4a, SC5).
    TooLarge(String),
    /// Recorded mode only (U7): no recorded response matches the request; the
    /// detail is the exact request text, for the console line (FS D3). Never a
    /// latch and never an engine failure.
    #[cfg(feature = "recorded")]
    NoRecording(String),
}

/// A recorded-mode answer: the answer the gate takes and the name of the
/// fixture that gave it (FS L3, frontend-components C2). The contract's result
/// text stays exactly the stored outcome; the name travels beside it.
#[cfg(feature = "recorded")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedAnswer {
    /// What the gate receives: the encoded outcome of a hit, or `NoRecording`.
    pub answer: BridgeAnswer,
    /// The fixture that answered; `None` for a miss.
    pub source: Option<String>,
}

/// The replaceable seam through which a session reaches the bridge, one request
/// text in and one answer out.
pub trait Bridge {
    /// Sends one request as text.
    fn call(&mut self, request_text: &str) -> BridgeAnswer;
}

/// One request to send, numbered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submission {
    /// The press's sequence number.
    pub sequence: u64,
    /// The request built from the settings.
    pub request: GridRequest,
    /// The request as the text the bridge takes.
    pub text: String,
}

/// What a press led to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Press {
    /// Send this request through the bridge and give its answer to
    /// [`GridSession::answer`].
    Send(Box<Submission>),
    /// Nothing is sent: a settings problem or a latched bridge failure is shown.
    NotSent,
}

/// What an answer changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// The answer was not the newest press's: nothing changed.
    Ignored,
    /// One error line is shown; the grid is unchanged.
    ErrorShown,
    /// The displayed grid was replaced.
    GridReplaced {
        /// Whether the built request differs from the previous displayed one
        /// (whole numbers by value, the tempo text as typed); with no previous
        /// grid it is `true`.
        request_changed: bool,
    },
}

/// The outcome of applying one answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    /// What changed.
    pub effect: Effect,
    /// A line for the browser console. Present only for a failed start or a
    /// trapped call of the newest press: the only console output there is.
    pub console_detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Pending {
    sequence: u64,
    request: GridRequest,
}

/// An event U5 reports to U6 (FD R4; frontend-components "Events U5 reports").
/// U5 never reports tile loads or evictions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// An Update grid succeeded. `changed` is whether the settings or range
    /// differ from the applied ones; U6 clears the selection when it is true
    /// and keeps it otherwise.
    SettingsApplied {
        /// Whether the applied settings changed.
        changed: bool,
    },
    /// A row was removed.
    RowsRemoved {
        /// The removed division.
        division: u64,
        /// The committed rows that remain, in order.
        remaining: Vec<u64>,
    },
    /// An Add was accepted.
    RowsAdded {
        /// The added division.
        division: u64,
    },
    /// A status in `members` changed. U6 ignores one carrying an older row-set
    /// number (R4a).
    MembershipChanged {
        /// The current `rowset`.
        rowset: u64,
    },
}

/// One request for the worker: the gate's id, what it is for and the contract
/// request text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outgoing {
    /// The gate's id (a counter starting at 1; 0 while the request waits).
    pub id: u64,
    /// What it is for.
    pub kind: RequestKind,
    /// The request text the bridge takes.
    pub text: String,
    /// What the answer is for, and the state it was sent under (W6).
    meta: Meta,
}

impl Outgoing {
    /// Whether this is a plain window request: kind `Window` and not the pinned
    /// selection tile's fetch, which is also of kind `Window` (FD N7; PD "How
    /// the injection reaches the lifecycle"). A boolean, so no private type is
    /// exposed.
    #[must_use]
    pub const fn is_plain_window(&self) -> bool {
        matches!(self.meta.purpose, Purpose::Window { .. })
    }
}

/// A live answer between receipt and apply: the bridge's answer as it came, or
/// what parsing it gave (PD4).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Held {
    Raw(BridgeAnswer),
    Parsed(Result<GridResult, ContractError>),
    /// A recorded miss (U7): the exact request text, for the console line.
    #[cfg(feature = "recorded")]
    Missed(String),
}

/// What an answer is for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Purpose {
    /// An Update grid's first window.
    Update {
        number: u64,
        request: Box<GridRequest>,
        window: WindowRequest,
    },
    /// A window the planner asked for.
    Window { window: WindowRequest },
    /// The pinned selection tile (W4).
    Pin {
        window: WindowRequest,
        position: PositionKey,
    },
    /// The fetch a tentative row needs.
    Row { window: WindowRequest },
    /// A one-row membership query (R4).
    Member {
        window: WindowRequest,
        division: u64,
        position: PositionKey,
    },
}

impl Purpose {
    /// The window the request asks for.
    const fn window(&self) -> &WindowRequest {
        match self {
            Self::Update { window, .. }
            | Self::Window { window }
            | Self::Pin { window, .. }
            | Self::Row { window }
            | Self::Member { window, .. } => window,
        }
    }

    /// Whether the request is a window, row or membership fetch (not an
    /// Update): its key is held while it is being handled.
    const fn is_fetch(&self) -> bool {
        !matches!(self, Self::Update { .. })
    }
}

/// The state a request was sent under: an answer built under an older epoch or
/// row set, or before a newer update, is stale (W6).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Meta {
    epoch: u64,
    rowset: u64,
    /// The newest update number when the request was made.
    update: u64,
    purpose: Purpose,
    /// The fixture that answered the request, set by a recorded answer; `None`
    /// live (U7, FS S1). Plain data, never read in the shipped viewer.
    source: Option<String>,
}

/// What Update grid led to (U1, S4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStart {
    /// A field is invalid: nothing is sent, the grid, label and selection are
    /// unchanged.
    Invalid,
    /// The bridge is latched: the latched wording is shown, nothing is sent.
    Latched,
    /// The update is numbered and its first window is queued (W1).
    Started {
        /// The update's number.
        number: u64,
    },
}

/// What Add led to (R1, R2, R6, W5c).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddOutcome {
    /// Refused by R1; the rows do not change.
    Refused(AddRefusal),
    /// An update is pending or a row fetch is in flight (R6): nothing changed.
    Wait,
    /// The bridge is latched and the row needs a fetch: refused at once with the
    /// latched wording, no tentative row.
    Latched,
    /// Accepted. `fetch` is whether a row fetch is needed (a tentative row);
    /// otherwise it was committed at once.
    Added {
        /// Whether the row waits for a fetch.
        fetch: bool,
    },
}

/// What Remove led to (R3, R6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveOutcome {
    /// An update is pending or a row fetch is in flight (R6): nothing changed.
    Wait,
    /// The row is not a committed row: nothing changed.
    NotARow,
    /// The row was removed locally, with no engine request.
    Removed {
        /// The committed rows that remain.
        remaining: Vec<u64>,
    },
}

/// What the page does with an answer that has just arrived (PD3, PD4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposition {
    /// A live answer: parse and apply it next.
    Live,
    /// Superseded or stale: dropped without parsing.
    Discarded,
}

/// The outcome of reporting that an answer was received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Received {
    /// What to do with the answer.
    pub disposition: Disposition,
    /// A line for the console: present for a trap or a failed start, even in a
    /// superseded call (the latch is a fact about the bridge).
    pub console_detail: Option<String>,
}

/// What applying a live answer changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// Re-checked at apply time and found stale: nothing changed.
    Discarded,
    /// An update succeeded: the first tile, the new epoch.
    GridUpdated,
    /// An update failed: the displayed grid stays.
    UpdateFailed,
    /// A window or pinned tile was stored.
    TileStored,
    /// A window or row fetch failed: its key is in `failed`.
    FetchFailed,
    /// A row fetch succeeded: the tentative row is committed.
    RowCommitted,
    /// A row fetch failed: the tentative row was dropped.
    RowDropped,
    /// A membership query was resolved.
    MemberResolved,
    /// A membership query failed or was over the cap: the row stays
    /// `Unverified`.
    MemberFailed,
}

/// What U6's `Navigation` may ask of the loaded tiles. Read only and exact.
pub trait ReadModel {
    /// The committed divisions in order.
    fn rows(&self) -> Vec<u64>;
    /// Whether a tile holds the row for the bar.
    fn loaded(&self, division: u64, bar: u64) -> bool;
    /// The loaded ticks of a row in the visible span, in order.
    fn visible_ticks(&self, division: u64, view: &Viewport) -> Vec<&Tick>;
    /// The neighbouring loaded tick after an exact time, or `Beyond`.
    fn tick_after(&self, division: u64, time: &Ratio) -> Neighbour<'_>;
    /// The neighbouring loaded tick before an exact time, or `Beyond`.
    fn tick_before(&self, division: u64, time: &Ratio) -> Neighbour<'_>;
    /// The loaded tick with this identity, from the engine's own coordinate.
    fn tick(&self, key: &PositionKey) -> Option<&Tick>;
    /// The fixture that answered the **drawn** tile the tick is read from (FS
    /// S3, S4); `None` for a live tile, and for a tick only the pinned tile
    /// holds (a pinned tile's source is never a label).
    fn tick_source(&self, key: &PositionKey) -> Option<String>;
    /// The divisions that reach the position, from the engine's own lists.
    fn membership(&self, position: &PositionKey) -> Vec<u64>;
    /// `Reaches`, `DoesNotReach` or `Unverified` from the engine's answers only.
    fn membership_state(&self, position: &PositionKey, division: u64) -> MembershipState;
    /// The T1 state of a row, with its text.
    fn row_state(&self, division: u64) -> Option<RowPlan>;
    /// The unavailable groups of a row.
    fn spans(&self, division: u64) -> Vec<UnavailableGroup>;
    /// The range start and its length `B × L`, from a loaded tile.
    fn range(&self) -> Option<(Ratio, Ratio)>;
    /// The exact bar length `L`, from a loaded tile.
    fn frames_per_bar(&self) -> Option<Ratio>;
    /// The neighbouring stop of a row after an exact time (FD N1): strict for a
    /// tick or span origin, `inclusive` for a status stop's anchor. One of
    /// `Stop`, `Beyond { wanted_bar }`, `Blocked` and `RangeEnd`.
    fn stop_after(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_>;
    /// The neighbouring stop of a row before an exact time; the mirror image.
    fn stop_before(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_>;
    /// The loaded unavailable spans of a row that intersect `[from, to)`,
    /// ascending, each with its bar, group, start, end and exact step.
    fn spans_between(&self, division: u64, from: &Ratio, to: &Ratio) -> Vec<UnavailableSpan>;
    /// The words of a row's state: with `Some(bar)` the segment of that bar
    /// (none when the bar shows ticks or is not in the plan); with `None` the
    /// row-level text of FD F1.
    fn status_text(&self, division: u64, bar: Option<u64>) -> Option<String>;
    /// Why a row's membership of a position is not known.
    fn unchecked_reason(&self, position: &PositionKey, division: u64) -> UncheckedReason;
    /// The current row-set number.
    fn rowset(&self) -> u64;
    /// The window-failure counter's value (FD N7).
    fn failure_serial(&self) -> u64;
    /// The greatest serial among window failures covering the bar for the row.
    fn failure_covering(&self, division: u64, bar: u64) -> Option<u64>;
    /// Whether a load that stores tiles and covers the bar for the row is
    /// wanted, waiting, in flight or received and not yet applied (FD N3).
    fn load_outstanding(&self, division: u64, bar: u64) -> bool;
}

/// The grid session: numbering, the displayed grid, the status line and the
/// latched bridge failure; from U5 also the tiles, rows, the gate and the one
/// latch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GridSession {
    latest: u64,
    pending: Option<Pending>,
    displayed: Option<DisplayedGrid>,
    line: Option<Message>,
    latched: Option<ContractError>,
    // U5 state.
    /// The settings of the last successful Update grid.
    applied: Option<GridRequest>,
    rows: RowList,
    tiles: TileStore,
    members: Members,
    memory: RequestMemory,
    viewport: Option<Viewport>,
    gate: BridgeGate<Outgoing>,
    epoch: u64,
    events: Vec<Event>,
    log: Vec<Message>,
    track_width: u32,
    /// The numbered updates not yet answered.
    updates: Vec<u64>,
    /// The requests in the worker, by gate id.
    inflight: BTreeMap<u64, Meta>,
    /// Live answers received and not yet applied (the `handling` set's data),
    /// raw or already parsed (PD4: parse and apply are separate tasks).
    received: BTreeMap<u64, (Meta, Held)>,
    pin: Option<TickRef>,
    previous: bool,
    last_visible: Option<(u64, u64)>,
    /// Recorded mode (U7): only selects wording, changes no rule.
    #[cfg(feature = "recorded")]
    recorded: bool,
    /// The fixtures used by the displayed grid, in the order first applied.
    #[cfg(feature = "recorded")]
    used: Vec<String>,
    /// The request texts of applied misses not yet written to the console.
    #[cfg(feature = "recorded")]
    misses: Vec<String>,
    /// The membership queries that missed (no recorded response), so that a
    /// failed check reads in recorded words and an error outcome does not.
    #[cfg(feature = "recorded")]
    missed_checks: Vec<WindowRequest>,
    /// The selected position whose check-miss alert was raised: the identical
    /// line is not added again for the same selection (FS X4).
    #[cfg(feature = "recorded")]
    check_alerted: Option<PositionKey>,
}

/// The shared `internal-failure` error the guard builds for a bridge failure:
/// a bridge that did not load cannot return one, and a trapped call returns
/// nothing. A trap uses the proposed latched wording.
fn guard_error(start_failed: bool) -> ContractError {
    if start_failed {
        return ContractError::wasm_start_failure();
    }
    let mut body = (*ContractError::engine_failure()).clone();
    body.message = LATCHED_ENGINE_FAILURE.to_owned();
    body.into()
}

impl GridSession {
    /// A session with no grid and no message.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The newest sequence number taken.
    #[must_use]
    pub const fn latest_sequence(&self) -> u64 {
        self.latest
    }

    /// The sequence number of the request awaiting an answer, if any.
    #[must_use]
    pub fn pending(&self) -> Option<u64> {
        self.pending.as_ref().map(|pending| pending.sequence)
    }

    /// The displayed grid.
    #[must_use]
    pub const fn displayed(&self) -> Option<&DisplayedGrid> {
        self.displayed.as_ref()
    }

    /// The one status line.
    #[must_use]
    pub const fn line(&self) -> Option<&Message> {
        self.line.as_ref()
    }

    /// Whether the bridge has failed and is latched until the page reloads.
    #[must_use]
    pub const fn is_latched(&self) -> bool {
        self.latched.is_some()
    }

    /// Update grid was pressed. The press takes the next sequence number.
    pub fn press(&mut self, draft: &SettingsDraft) -> Press {
        self.latest += 1;
        let sequence = self.latest;
        // Any earlier request is superseded whatever this press leads to, so
        // its answer will be ignored.
        self.pending = None;
        let request = match draft.build_request() {
            Ok(request) => request,
            Err(problem) => {
                self.line = Some(Message::settings_problem(&problem));
                return Press::NotSent;
            }
        };
        if let Some(error) = &self.latched {
            self.line = Some(Message::engine_error(error));
            return Press::NotSent;
        }
        let text = encode_request(&request);
        self.pending = Some(Pending {
            sequence,
            request: request.clone(),
        });
        self.line = Some(Message::updating());
        Press::Send(Box::new(Submission {
            sequence,
            request,
            text,
        }))
    }

    fn show_error(&mut self, error: &ContractError) -> Effect {
        self.line = Some(Message::engine_error(error));
        Effect::ErrorShown
    }

    /// An answer arrived for press `sequence`. Only the newest press's answer
    /// may change anything.
    pub fn answer(&mut self, sequence: u64, answer: BridgeAnswer) -> Answered {
        let is_newest = sequence == self.latest
            && self
                .pending
                .as_ref()
                .is_some_and(|pending| pending.sequence == sequence);
        let Some(pending) = self.pending.take_if(|_| is_newest) else {
            return Answered {
                effect: Effect::Ignored,
                console_detail: None,
            };
        };
        let (effect, console_detail) = match answer {
            BridgeAnswer::StartFailed(detail) => (
                self.latch(true),
                Some(format!("TimeTravel: the engine could not start: {detail}")),
            ),
            BridgeAnswer::Trapped(detail) => (
                self.latch(false),
                Some(format!("TimeTravel: the engine call failed: {detail}")),
            ),
            BridgeAnswer::Document(text) => (self.apply_document(&text, pending.request), None),
            // An over-size answer fails only this request and never latches
            // (PD4a); it is shown like any engine failure.
            BridgeAnswer::TooLarge(_) => (self.show_error(&ContractError::engine_failure()), None),
            // The press/answer path is the pre-gate entry that the recorded page
            // never uses (its requests go through the gate, where a miss is
            // handled); a miss arriving here is shown as a failed engine.
            #[cfg(feature = "recorded")]
            BridgeAnswer::NoRecording(_) => {
                (self.show_error(&ContractError::engine_failure()), None)
            }
        };
        Answered {
            effect,
            console_detail,
        }
    }

    // ---- U5: windows, rows, the gate and the one latch ----------------------
    // (FD U1 to U5, R1 to R7, W1 to W7; PD2 to PD4a; SC9.)

    /// Records a message in the one list (M1) and as the status line.
    fn say(&mut self, message: Message) {
        self.line = Some(message.clone());
        self.log.push(message);
    }

    /// Records a message that the viewer's selection rule makes (U6 supplies it
    /// to Messages; in the interim port the viewer does): it joins the one list
    /// like every other.
    pub fn announce(&mut self, message: Message) {
        self.say(message);
    }

    /// Records a failed fetch as "Problem" and "Code" lines, once (M4).
    fn say_failure(&mut self, error: &ContractError) {
        self.say(Message::problem_line(error));
        self.say(Message::code_line(error));
    }

    /// The number of beat groups in a bar (`g`) of the applied settings.
    fn groups(&self) -> Option<u64> {
        let groups = self.applied.as_ref()?.beat_grouping.len();
        u64::try_from(groups).ok()
    }

    /// The first bar and the number of bars of the applied range.
    fn range_bars(&self) -> Option<(u64, u64)> {
        let applied = self.applied.as_ref()?;
        Some((applied.start_bar.to_u64()?, applied.bar_count.to_u64()?))
    }

    /// The track width the view uses.
    const fn track(&self) -> u32 {
        if self.track_width == 0 {
            DEFAULT_TRACK_PX
        } else {
            self.track_width
        }
    }

    /// Builds a queued request for the worker.
    fn outgoing(&self, kind: RequestKind, purpose: Purpose, request: &GridRequest) -> Outgoing {
        let text = encode_request(&purpose.window().to_grid_request(request));
        Outgoing {
            id: 0,
            kind,
            text,
            meta: Meta {
                epoch: self.epoch,
                rowset: self.rows.rowset(),
                update: self.latest,
                purpose,
                source: None,
            },
        }
    }

    /// Update grid with the rows of the list (U1, S1 to S4): numbers the update,
    /// supersedes any window or row fetch and drops a tentative row (U2b), and
    /// queues the first window (W1) at Update priority. A newer Update replaces
    /// a waiting one.
    pub fn begin_update(&mut self, draft: &SettingsDraft) -> UpdateStart {
        let request = match draft.build_request_for(self.rows.committed()) {
            Ok(request) => request,
            Err(problem) => {
                self.say(Message::settings_problem(&problem));
                return UpdateStart::Invalid;
            }
        };
        if let Some(error) = self.latched.clone() {
            self.say(Message::engine_error(&error));
            return UpdateStart::Latched;
        }
        self.latest += 1;
        let number = self.latest;
        self.updates.push(number);
        // U2b: the fetches in flight are superseded, whatever the update's fate.
        self.gate.supersede_in_worker(&[
            RequestKind::Update,
            RequestKind::Row,
            RequestKind::Window,
            RequestKind::Member,
        ]);
        if self.rows.rollback_tentative().is_some() {
            self.say(Message::row_change_cancelled());
        }
        self.say(Message::updating_grid(self.epoch > 0));
        let (Some(groups), Some(start), Some(count)) = (
            u64::try_from(request.beat_grouping.len()).ok(),
            request.start_bar.to_u64(),
            request.bar_count.to_u64(),
        ) else {
            // The checks above keep these in range; an impossible value is
            // reported like any engine failure.
            self.updates.retain(|&held| held != number);
            self.say(Message::engine_error(&ContractError::engine_failure()));
            return UpdateStart::Invalid;
        };
        let window = first_window(groups, start, count, self.rows.committed());
        let queued = self.outgoing(
            RequestKind::Update,
            Purpose::Update {
                number,
                request: Box::new(request.clone()),
                window,
            },
            &request,
        );
        self.forget_waiting_update();
        self.gate.offer(RequestKind::Update, queued);
        UpdateStart::Started { number }
    }

    /// An Update that waits in the slot and is about to be replaced or cleared
    /// is never sent, so its number stops counting as pending.
    fn forget_waiting_update(&mut self) {
        if self.gate.waiting_kind() != Some(RequestKind::Update) {
            return;
        }
        let number = match self.gate.waiting().map(|queued| &queued.meta.purpose) {
            Some(Purpose::Update { number, .. }) => Some(*number),
            _ => None,
        };
        if let Some(number) = number {
            self.updates.retain(|held| *held != number);
        }
    }

    /// Add (W-E): R1, then R6, then R2. A tentative row's fetch is queued at Row
    /// priority and supersedes a live window or membership fetch.
    pub fn add_row(&mut self, text: &str) -> AddOutcome {
        let division = match self.rows.check_add(text) {
            Ok(division) => division,
            Err(refusal) => {
                self.say(Message::add_refused(&refusal));
                return AddOutcome::Refused(refusal);
            }
        };
        if self.rows.must_wait(self.update_pending()) {
            self.say(Message::please_wait());
            return AddOutcome::Wait;
        }
        let needs_fetch = self.row_needs_fetch(division);
        if needs_fetch && let Some(error) = self.latched.clone() {
            self.say(Message::engine_error(&error));
            return AddOutcome::Latched;
        }
        if needs_fetch {
            self.rows.add_tentative(division);
        } else {
            self.rows.add_committed(division);
        }
        self.row_list_changed();
        self.events.push(Event::RowsAdded { division });
        if needs_fetch {
            self.say(Message::rows_updating());
        }
        self.replan();
        AddOutcome::Added { fetch: needs_fetch }
    }

    /// Whether the planner would fetch for a new row (R2): it is eligible, fits
    /// the budget and no loaded tile holds it. Nothing to fetch before the first
    /// grid. A failed key does not count: a row change clears it.
    fn row_needs_fetch(&self, division: u64) -> bool {
        let mut probe = self.rows.clone();
        probe.add_tentative(division);
        let mut memory = self.memory.clone();
        memory.clear_failed();
        self.plan_for(&probe.all(), probe.tentative(), &memory)
            .is_some_and(|plan| {
                matches!(
                    plan.action,
                    Action::Fetch {
                        kind: FetchKind::Row,
                        ..
                    }
                )
            })
    }

    /// What every row change does besides changing the list (R2, R3, R4a): the
    /// live window or membership fetch is superseded and `failed` is cleared.
    fn row_list_changed(&mut self) {
        self.gate
            .supersede_in_worker(&[RequestKind::Window, RequestKind::Member]);
        self.memory.clear_failed();
    }

    /// Remove (W-F): R6, then R3. Local; no engine request. Supersedes a live
    /// window or membership fetch; reports `RowsRemoved`.
    pub fn remove_row(&mut self, division: u64) -> RemoveOutcome {
        if self.rows.must_wait(self.update_pending()) {
            self.say(Message::please_wait());
            return RemoveOutcome::Wait;
        }
        let Some(remaining) = self.rows.remove(division) else {
            return RemoveOutcome::NotARow;
        };
        self.row_list_changed();
        self.members.drop_row(division);
        self.events.push(Event::RowsRemoved {
            division,
            remaining: remaining.clone(),
        });
        self.say(Message::row_removed(division));
        self.replan();
        RemoveOutcome::Removed { remaining }
    }

    /// The view changed: runs the planner for the latest view and sets or
    /// withdraws its window or row fetch in the waiting slot (PD2). Also queues
    /// the pinned tile and membership queries (W4, R4).
    pub fn view_changed(&mut self) {
        self.replan();
    }

    /// The track width changed (a resize): the floor is recomputed and the view
    /// widened if it is narrower (T7).
    pub fn set_track_width(&mut self, width: u32) {
        self.track_width = width;
        if let Some(view) = self.viewport.as_mut() {
            view.set_track_width(width);
        }
        self.replan();
    }

    /// The track width the view and the planner use, in whole CSS pixels.
    #[must_use]
    pub const fn track_width(&self) -> u32 {
        self.track_width
    }

    /// The selected tick the session is pinning (supplied by the viewer).
    #[must_use]
    pub const fn pinned(&self) -> Option<&TickRef> {
        self.pin.as_ref()
    }

    /// U6 supplies the selected tick (read only here); `None` when the
    /// selection is gone. A new position resets `members`.
    pub fn set_pin(&mut self, tick: Option<TickRef>) {
        // A different selection, or none, ends the once of the check-miss alert
        // (FS X4: once per selection): the same tick chosen again later is a new one.
        #[cfg(feature = "recorded")]
        if self.pin.as_ref().map(|pinned| &pinned.coordinate)
            != tick.as_ref().map(|new| &new.coordinate)
        {
            self.check_alerted = None;
        }
        self.members
            .select(tick.as_ref().map(|tick| tick.coordinate.clone()));
        if tick.is_none() {
            self.tiles.clear_pinned();
        }
        self.pin = tick;
        self.fill_members();
        self.replan();
    }

    /// Fills the statuses from the pinned tile and tells U6 if any changed
    /// (R4 (1)).
    fn fill_members(&mut self) {
        let rowset = self.rows.rowset();
        let rows = self.rows.all();
        let changed = self
            .tiles
            .pinned()
            .is_some_and(|tile| self.members.fill_from_pinned(tile, &rows, rowset));
        if changed {
            self.events.push(Event::MembershipChanged { rowset });
        }
    }

    /// The next request for the worker, if the worker is free and one waits
    /// (the gate's `take_next`).
    pub fn next_outgoing(&mut self) -> Option<Outgoing> {
        let sent = self.gate.take_next()?;
        let mut outgoing = sent.payload;
        outgoing.id = sent.id;
        if outgoing.meta.purpose.is_fetch() {
            self.memory
                .begin_handling(outgoing.meta.purpose.window().clone());
        }
        if let Purpose::Window { window } = &outgoing.meta.purpose {
            self.say(Message::loading_ticks(window.first_bar, window.last_bar()));
        }
        self.inflight.insert(sent.id, outgoing.meta.clone());
        Some(outgoing)
    }

    /// Whether the answer for a request built under `meta` is still wanted
    /// (W6): an Update only while it is the newest; anything else only under the
    /// same epoch and row set, with no newer update since, and for the same
    /// selected position.
    fn is_current(&self, meta: &Meta) -> bool {
        match &meta.purpose {
            Purpose::Update { number, .. } => *number == self.latest,
            purpose => {
                let same_state = meta.epoch == self.epoch
                    && meta.rowset == self.rows.rowset()
                    && meta.update == self.latest;
                let same_position = match purpose {
                    Purpose::Pin { position, .. } | Purpose::Member { position, .. } => {
                        self.members.position() == Some(position)
                    }
                    Purpose::Row { .. } => self.rows.tentative().is_some(),
                    _ => true,
                };
                same_state && same_position
            }
        }
    }

    /// The worker answered request `id` (PD3): reports whether the answer is
    /// live or superseded. A trap or a failed start latches the bridge here,
    /// whether or not the request was superseded, and clears the waiting slot;
    /// an over-size answer fails the request without latching.
    pub fn receive(&mut self, id: u64, answer: BridgeAnswer) -> Received {
        let discarded = |console_detail| Received {
            disposition: Disposition::Discarded,
            console_detail,
        };
        let Some(done) = self.gate.complete(id) else {
            return discarded(None);
        };
        let meta = self.inflight.remove(&id);
        // The latch is a fact about the bridge, not about the request.
        let console_detail = match &answer {
            BridgeAnswer::StartFailed(detail) => Some(self.latch_bridge(true, detail)),
            BridgeAnswer::Trapped(detail) => Some(self.latch_bridge(false, detail)),
            BridgeAnswer::Document(_) | BridgeAnswer::TooLarge(_) => None,
            #[cfg(feature = "recorded")]
            BridgeAnswer::NoRecording(_) => None,
        };
        let live = console_detail.is_none()
            && !done.superseded
            && meta.as_ref().is_some_and(|meta| self.is_current(meta));
        let Some(meta) = meta else {
            self.replan();
            return discarded(console_detail);
        };
        if live {
            self.received.insert(id, (meta, Held::Raw(answer)));
        } else {
            self.finish_without_applying(&meta, console_detail.is_some());
        }
        self.replan();
        if live {
            Received {
                disposition: Disposition::Live,
                console_detail: None,
            }
        } else {
            discarded(console_detail)
        }
    }

    /// Latches the bridge (the one latch, SC9): the latched wording is shown,
    /// the waiting request is cleared and none is ever sent again. Returns the
    /// line for the browser console.
    fn latch_bridge(&mut self, start_failed: bool, detail: &str) -> String {
        let error = guard_error(start_failed);
        self.say(Message::engine_error(&error));
        self.latched = Some(error);
        self.forget_waiting_update();
        self.gate.clear_waiting();
        if start_failed {
            format!("TimeTravel: the engine could not start: {detail}")
        } else {
            format!("TimeTravel: the engine call failed: {detail}")
        }
    }

    /// An answer that will not be applied: its key stops being held, an Update
    /// stops being pending, and a bridge failure drops what it was for.
    fn finish_without_applying(&mut self, meta: &Meta, bridge_failed: bool) {
        if meta.purpose.is_fetch() {
            self.memory.end_handling(meta.purpose.window());
        }
        match &meta.purpose {
            Purpose::Update { number, .. } => {
                self.updates.retain(|held| held != number);
                if bridge_failed && *number == self.latest {
                    self.previous = self.epoch > 0;
                }
            }
            Purpose::Row { .. } if bridge_failed && self.is_current(meta) => {
                self.drop_tentative_row();
            }
            _ => {}
        }
    }

    /// The tentative row is dropped: the rows stay as they were and the failure
    /// is announced (R2).
    fn drop_tentative_row(&mut self) {
        if self.rows.rollback_tentative().is_some() {
            self.say(Message::row_change_failed());
        }
        self.memory.clear_failed();
    }

    /// The parse task of PD4: reads the text of a live answer into a result (or
    /// the error it carries) and keeps it with the answer. The request's key is
    /// still held; nothing else changes. `false` when the answer is not held
    /// (it was applied, or never live). [`Self::apply`] parses an answer that
    /// was not parsed here, so a caller that has no task to separate may skip
    /// this step.
    pub fn parse(&mut self, id: u64) -> bool {
        let Some((_, held)) = self.received.get_mut(&id) else {
            return false;
        };
        if let Held::Raw(answer) = held {
            let taken = std::mem::replace(answer, BridgeAnswer::Document(String::new()));
            // A recorded miss is told from an engine failure here: it keeps the
            // request text and is never an error outcome (U7, FS X).
            #[cfg(feature = "recorded")]
            if let BridgeAnswer::NoRecording(text) = taken {
                *held = Held::Missed(text);
                return true;
            }
            let outcome = match taken {
                BridgeAnswer::Document(text) => match decode_outcome(&text) {
                    Ok(Outcome::GridResult(result)) => Ok(result),
                    Ok(Outcome::Error(error)) => Err(error),
                    Err(_) => Err(ContractError::engine_failure()),
                },
                // An over-size answer fails only this request (PD4a).
                BridgeAnswer::TooLarge(_)
                | BridgeAnswer::StartFailed(_)
                | BridgeAnswer::Trapped(_) => Err(ContractError::engine_failure()),
                // Taken above; the arm only keeps the match complete.
                #[cfg(feature = "recorded")]
                BridgeAnswer::NoRecording(_) => Err(ContractError::engine_failure()),
            };
            *held = Held::Parsed(outcome);
        }
        true
    }

    /// The number of positions in the parsed result of a live answer that is
    /// held between the parse and the apply tasks; `None` if the answer is not
    /// held, is not parsed yet or parsed to an error. A read-only figure for
    /// the measurement build's `tt:parsed` mark (NFR3.3).
    #[must_use]
    pub fn parsed_positions(&self, id: u64) -> Option<usize> {
        match self.received.get(&id) {
            Some((_, Held::Parsed(Ok(result)))) => Some(result.positions.len()),
            _ => None,
        }
    }

    /// Applies a live answer (PD4), parsing it first if [`Self::parse`] has not
    /// run: the staleness rules of W6 are checked again here (epoch, row-set
    /// number, update number, and whether the bars and rows are already held);
    /// a result that has become stale is discarded.
    pub fn apply(&mut self, id: u64) -> Applied {
        if !self.parse(id) {
            return Applied::Discarded;
        }
        let Some((meta, held)) = self.received.remove(&id) else {
            return Applied::Discarded;
        };
        if meta.purpose.is_fetch() {
            self.memory.end_handling(meta.purpose.window());
        }
        if !self.is_current(&meta) {
            if let Purpose::Update { number, .. } = &meta.purpose {
                self.updates.retain(|held| held != number);
            }
            self.replan();
            return Applied::Discarded;
        }
        let applied = match held {
            Held::Parsed(Ok(result)) => self.apply_result(&meta, result),
            Held::Parsed(Err(error)) => self.apply_failure(&meta, &error),
            #[cfg(feature = "recorded")]
            Held::Missed(text) => self.apply_miss(&meta, text),
            // Parsing ran above, so an answer that is still raw cannot be here.
            Held::Raw(_) => Applied::Discarded,
        };
        self.replan();
        applied
    }

    /// A readable result for a request: Update, window, pinned tile, row or
    /// membership query.
    fn apply_result(&mut self, meta: &Meta, result: GridResult) -> Applied {
        let window = meta.purpose.window().clone();
        let Ok(tile) = Tile::new(window.clone(), result) else {
            return self.apply_failure(meta, &ContractError::engine_failure());
        };
        // The tile records the fixture that answered it (U7, FS S1); live, none.
        let tile = tile.with_source(meta.source.clone());
        match &meta.purpose {
            Purpose::Update {
                number, request, ..
            } => {
                let applied = self.apply_update(*number, request.as_ref(), tile);
                if applied == Applied::GridUpdated {
                    self.restart_used(meta);
                }
                applied
            }
            Purpose::Window { window } => {
                self.store_tile(tile);
                self.note_used(meta);
                // The line that said this window was loading ends (M4); any
                // other line, a newer window's or a failure, stays.
                if self.line == Some(Message::loading_ticks(window.first_bar, window.last_bar())) {
                    self.say(Message::loading_done());
                    self.line = None;
                }
                Applied::TileStored
            }
            Purpose::Pin { .. } => {
                // Evidence, not a drawn tick: never a used fixture (A15).
                self.tiles.set_pinned(tile);
                self.fill_members();
                Applied::TileStored
            }
            Purpose::Row { .. } => {
                self.rows.commit_tentative();
                self.store_tile(tile);
                self.note_used(meta);
                // "Updating rows. ..." ends with the fetch it described (R2).
                if self.line == Some(Message::rows_updating()) {
                    self.say(Message::loading_done());
                    self.line = None;
                }
                Applied::RowCommitted
            }
            Purpose::Member {
                division, position, ..
            } => {
                let state = crate::membership::state_from_tile(&tile, position, *division);
                let rowset = self.rows.rowset();
                if self.members.record(*division, state, meta.rowset, rowset) {
                    self.events.push(Event::MembershipChanged { rowset });
                }
                Applied::MemberResolved
            }
        }
    }

    /// A successful Update grid sets the used fixtures to its initial fixture
    /// alone (FS S2); live, there is none.
    #[cfg(feature = "recorded")]
    fn restart_used(&mut self, meta: &Meta) {
        self.used = meta.source.iter().cloned().collect();
    }

    #[cfg(not(feature = "recorded"))]
    const fn restart_used(&self, _meta: &Meta) {}

    /// A drawn answer (a window or a row) adds its fixture to the used list, once
    /// (FS S2).
    #[cfg(feature = "recorded")]
    fn note_used(&mut self, meta: &Meta) {
        if let Some(source) = &meta.source
            && !self.used.contains(source)
        {
            self.used.push(source.clone());
        }
    }

    #[cfg(not(feature = "recorded"))]
    const fn note_used(&self, _meta: &Meta) {}

    /// Stores a window tile; one dropped to make room goes into `suppressed`
    /// when every other tile was in view too (W7). Reports nothing to U6.
    fn store_tile(&mut self, tile: Tile) {
        let visible = self.last_visible.unwrap_or((u64::MAX, u64::MAX));
        if let Some(evicted) = self.tiles.insert(tile, visible)
            && evicted.was_in_view
        {
            self.memory.suppress(evicted.key);
        }
    }

    /// A successful Update (U3): the tiles are replaced by the one in the
    /// answer, the epoch rises, `failed` is cleared and the view is Fit range.
    fn apply_update(&mut self, number: u64, request: &GridRequest, tile: Tile) -> Applied {
        self.updates.retain(|held| *held != number);
        let (Some(length), Some((start, count))) = (
            tile.bar_length(),
            request.start_bar.to_u64().zip(request.bar_count.to_u64()),
        ) else {
            return self.apply_update_failure(&ContractError::engine_failure());
        };
        let Some((range_start, range_length)) = tile
            .ruler()
            .first()
            .map(|bar| bar.start.clone())
            .zip(range_extent(&length, count))
        else {
            return self.apply_update_failure(&ContractError::engine_failure());
        };
        let changed = self.applied.as_ref().is_none_or(|held| {
            let (mut held, mut now) = (held.clone(), request.clone());
            held.divisions.clear();
            now.divisions.clear();
            held != now
        });
        self.applied = Some(request.clone());
        self.epoch += 1;
        self.tiles.clear();
        self.memory.clear_failed();
        self.memory.clear_suppressed();
        self.last_visible = Some((start, start.saturating_add(count.saturating_sub(1))));
        self.store_tile(tile);
        self.viewport = Some(Viewport::for_range(range_start, range_length, self.track()));
        self.previous = false;
        // The pinned tile and the statuses belong to the old epoch.
        let position = self.members.position().cloned();
        self.members.select(None);
        self.members.select(position);
        self.events.push(Event::SettingsApplied { changed });
        self.say(Message::updated());
        Applied::GridUpdated
    }

    /// A failed answer (U4, W5b, R2, R4).
    fn apply_failure(&mut self, meta: &Meta, error: &ContractError) -> Applied {
        match &meta.purpose {
            Purpose::Update { number, .. } => {
                self.updates.retain(|held| held != number);
                self.apply_update_failure(error)
            }
            Purpose::Window { window } => {
                // Only a window failure raises the alert, so only a window
                // failure takes a serial (FD N7).
                self.memory.mark_window_failed(window.clone());
                self.say(Message::ticks_not_loaded());
                self.say_failure(error);
                Applied::FetchFailed
            }
            Purpose::Pin { window, .. } => {
                self.memory.mark_failed(window.clone());
                self.say_failure(error);
                Applied::FetchFailed
            }
            Purpose::Row { window } => {
                self.drop_tentative_row();
                self.memory.mark_failed(window.clone());
                self.say_failure(error);
                Applied::RowDropped
            }
            Purpose::Member { window, .. } => {
                self.memory.mark_failed(window.clone());
                // An error outcome is a failed check in engine words, not a miss.
                #[cfg(feature = "recorded")]
                self.missed_checks.retain(|missed| missed != window);
                self.say_failure(error);
                Applied::MemberFailed
            }
        }
    }

    /// A recorded miss (U7, FS X1 to X4): each request kind keeps its live
    /// failure behaviour with recorded wording, none latches the bridge or marks
    /// an engine failure, and the exact request text is kept once for the console
    /// line (D3). Reached only for an answer that is current (X7).
    #[cfg(feature = "recorded")]
    fn apply_miss(&mut self, meta: &Meta, request_text: String) -> Applied {
        self.misses.push(request_text);
        match &meta.purpose {
            Purpose::Update { number, .. } => {
                self.updates.retain(|held| held != number);
                // X1: the displayed grid stays as the previous result; with no
                // grid yet the status says so. No "Code:" line.
                self.previous = self.epoch > 0;
                self.say(Message::recorded_update_miss());
                if self.epoch == 0 {
                    self.say(Message::grid_not_computed());
                }
                Applied::UpdateFailed
            }
            Purpose::Window { window } => {
                // X2: only a window failure takes a serial (FD N7).
                self.memory.mark_window_failed(window.clone());
                self.say(Message::recorded_window_miss(
                    window.first_bar,
                    window.last_bar(),
                ));
                Applied::FetchFailed
            }
            Purpose::Pin { window, position } => {
                // X4, a pin miss: it adds no evidence and erases none.
                self.memory.mark_failed(window.clone());
                self.say_check_miss(position);
                Applied::FetchFailed
            }
            Purpose::Row { window } => {
                // X3: the tentative row is dropped and the previous rows stay.
                if self.rows.rollback_tentative().is_some() {
                    self.say(Message::recorded_row_miss());
                }
                self.memory.clear_failed();
                self.memory.mark_failed(window.clone());
                Applied::RowDropped
            }
            Purpose::Member {
                window, position, ..
            } => {
                // X4, a membership miss: that row's reason becomes the failed
                // check; evidence held for other rows is untouched.
                self.memory.mark_failed(window.clone());
                if !self.missed_checks.contains(window) {
                    self.missed_checks.push(window.clone());
                }
                self.say_check_miss(position);
                Applied::MemberFailed
            }
        }
    }

    /// The check-miss alert of X4, once per selection: the identical line is not
    /// added again for the same selected position until the selection changes or
    /// is cleared (`set_pin` forgets it then).
    #[cfg(feature = "recorded")]
    fn say_check_miss(&mut self, position: &PositionKey) {
        if self.check_alerted.as_ref() == Some(position) {
            return;
        }
        self.check_alerted = Some(position.clone());
        self.say(Message::recorded_check_miss());
    }

    /// A failed Update (U4): the displayed grid stays, as a "Previous result"
    /// if there is one; the engine's message, then its code.
    fn apply_update_failure(&mut self, error: &ContractError) -> Applied {
        self.previous = self.epoch > 0;
        self.say(Message::engine_error(error));
        if self.epoch == 0 {
            self.say(Message::grid_not_computed());
        }
        Applied::UpdateFailed
    }

    /// The events for U6, oldest first, drained.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// The one list of messages, oldest first (M1).
    #[must_use]
    pub fn messages(&self) -> &[Message] {
        &self.log
    }

    /// The row list.
    #[must_use]
    pub const fn row_list(&self) -> &RowList {
        &self.rows
    }

    /// The loaded tiles.
    #[must_use]
    pub const fn tiles(&self) -> &TileStore {
        &self.tiles
    }

    /// The membership statuses of the selected position.
    #[must_use]
    pub const fn members(&self) -> &Members {
        &self.members
    }

    /// The failed, suppressed and in-handling request keys.
    #[must_use]
    pub const fn memory(&self) -> &RequestMemory {
        &self.memory
    }

    /// The view, once a first tile has arrived.
    #[must_use]
    pub const fn viewport(&self) -> Option<&Viewport> {
        self.viewport.as_ref()
    }

    /// The view, to be changed by pan and zoom; call
    /// [`Self::view_changed`] afterwards.
    pub fn viewport_mut(&mut self) -> Option<&mut Viewport> {
        self.viewport.as_mut()
    }

    /// The counter that rises at every successful Update grid.
    #[must_use]
    pub const fn epoch(&self) -> u64 {
        self.epoch
    }

    /// The row-set number (the row list's).
    #[must_use]
    pub const fn rowset(&self) -> u64 {
        self.rows.rowset()
    }

    /// Whether an update is pending.
    #[must_use]
    pub fn update_pending(&self) -> bool {
        !self.updates.is_empty()
    }

    /// Whether the displayed grid is a "Previous result".
    #[must_use]
    pub const fn is_previous(&self) -> bool {
        self.previous
    }

    /// The gate (one request in the worker, one waiting).
    #[must_use]
    pub const fn gate(&self) -> &BridgeGate<Outgoing> {
        &self.gate
    }

    /// The ids of the live answers received and not yet applied, ascending: the
    /// stage between the worker's answer and the apply task (PD4). Read only;
    /// the gate gives the other stages (`in_worker`, `waiting_kind`).
    #[must_use]
    pub fn received_unapplied(&self) -> Vec<u64> {
        self.received.keys().copied().collect()
    }

    /// The planner's plan for the given rows and memory, or `None` before the
    /// first grid.
    fn plan_for(
        &self,
        rows: &[u64],
        tentative: Option<u64>,
        memory: &RequestMemory,
    ) -> Option<Plan> {
        let (start_bar, bar_count) = self.range_bars()?;
        let view = self.viewport.as_ref()?;
        Some(plan_view(&PlanInput {
            groups: self.groups()?,
            start_bar,
            bar_count,
            rows,
            tentative,
            view,
            tiles: &self.tiles,
            pin: self.pin.as_ref().map(|tick| tick.coordinate.bar()),
            memory,
        }))
    }

    /// The planner's current plan for the latest view: the action it would take
    /// and the state of every row.
    #[must_use]
    pub fn plan(&self) -> Plan {
        self.plan_for(&self.rows.all(), self.rows.tentative(), &self.memory)
            .unwrap_or(Plan {
                action: Action::Reuse,
                rows: Vec::new(),
                visible_bars: None,
                ruler_wanted: false,
            })
    }

    /// Runs the planner after any change of view, rows, tiles, epoch or answer
    /// and sets or withdraws the waiting slot (PD2, FD W2, W5): its own window or
    /// row fetch, else the next membership query. A pending Update is never
    /// touched. Nothing is planned while an update is pending (the view and
    /// tiles are about to be replaced) or after a latch.
    fn replan(&mut self) {
        if self.latched.is_some() {
            self.forget_waiting_update();
            self.gate.clear_waiting();
            return;
        }
        let Some(applied) = self.applied.clone() else {
            return;
        };
        if self.update_pending() {
            return;
        }
        // W7: `suppressed` is cleared when the visible bars change, and the
        // tiles under the new view count as just used.
        let visible = self
            .plan_for(
                &self.rows.all(),
                self.rows.tentative(),
                &RequestMemory::new(),
            )
            .and_then(|plan| plan.visible_bars);
        if visible != self.last_visible {
            self.memory.clear_suppressed();
            self.last_visible = visible;
            if let Some((first, last)) = visible {
                self.tiles.touch_visible(first, last);
            }
        }
        let wanted = match self.plan().action {
            Action::Fetch { kind, request } => Some(self.planned_fetch(&applied, kind, request)),
            Action::Reuse => None,
        };
        if wanted.is_some() {
            self.gate.plan_slot(wanted);
            return;
        }
        self.gate.plan_slot(None);
        match self.next_member_query() {
            Some(query) => {
                self.gate.offer(RequestKind::Member, query);
            }
            None if self.gate.waiting_kind() == Some(RequestKind::Member) => {
                self.gate.clear_waiting();
            }
            None => {}
        }
    }

    /// The queued request for what the planner wants: a row fetch, the pinned
    /// tile or a window.
    fn planned_fetch(
        &self,
        applied: &GridRequest,
        kind: FetchKind,
        request: WindowRequest,
    ) -> (RequestKind, Outgoing) {
        let (kind, purpose) = match (kind, &self.pin) {
            (FetchKind::Row, _) => (RequestKind::Row, Purpose::Row { window: request }),
            (FetchKind::Window, Some(tick)) if self.pin_window().as_ref() == Some(&request) => (
                RequestKind::Window,
                Purpose::Pin {
                    window: request,
                    position: tick.coordinate.clone(),
                },
            ),
            (FetchKind::Window, _) => (RequestKind::Window, Purpose::Window { window: request }),
        };
        (kind, self.outgoing(kind, purpose, applied))
    }

    /// The request for the pinned tile, if a tick is selected.
    fn pin_window(&self) -> Option<WindowRequest> {
        let tick = self.pin.as_ref()?;
        Some(pin_request(
            self.groups()?,
            tick.coordinate.bar(),
            &self.rows.all(),
        ))
    }

    /// The next membership query: once the pinned tile is loaded, the first
    /// committed row with no status that fits the budget on its own, in
    /// ascending division, unless that query failed or is in flight (R4 (2)).
    fn next_member_query(&self) -> Option<Outgoing> {
        let tick = self.pin.as_ref()?;
        let bar = tick.coordinate.bar();
        self.tiles.pinned().filter(|tile| tile.covers(bar))?;
        let groups = self.groups()?;
        let applied = self.applied.as_ref()?;
        self.members
            .needed_queries(self.rows.committed(), groups)
            .into_iter()
            .filter_map(|division| Some((division, member_request(groups, bar, division)?)))
            .find(|(_, window)| !self.memory.blocks(window))
            .map(|(division, window)| {
                self.outgoing(
                    RequestKind::Member,
                    Purpose::Member {
                        window,
                        division,
                        position: tick.coordinate.clone(),
                    },
                    applied,
                )
            })
    }
}

/// The recorded-mode surface of the session (U7): the flag that only selects
/// wording, the used fixtures, the recorded answer's receipt and the misses kept
/// for the console line.
#[cfg(feature = "recorded")]
impl GridSession {
    /// Turns recorded mode on or off. The flag only selects wording (FS M4).
    pub fn set_recorded(&mut self, on: bool) {
        self.recorded = on;
    }

    /// Whether the session is in recorded mode.
    #[must_use]
    pub const fn is_recorded(&self) -> bool {
        self.recorded
    }

    /// The fixtures used by the displayed grid, in the order they were first
    /// applied; the first is the grid's initial fixture (FS S2). Empty before
    /// the first successful Update grid and in live mode.
    #[must_use]
    pub fn used(&self) -> &[String] {
        &self.used
    }

    /// Reports that the recorded answer to request `id` arrived: like
    /// [`Self::receive`], and the fixture's name is kept with the answer for
    /// the tile it will become (FS S1).
    pub fn receive_recorded(&mut self, id: u64, answer: RecordedAnswer) -> Received {
        let RecordedAnswer { answer, source } = answer;
        let received = self.receive(id, answer);
        if received.disposition == Disposition::Live
            && let Some((meta, _)) = self.received.get_mut(&id)
        {
            meta.source = source;
        }
        received
    }

    /// The exact request texts of the misses applied since the last call, oldest
    /// first, for the console line of FS D3. A miss that was discarded as
    /// superseded is not in the list (X7).
    pub fn take_recorded_misses(&mut self) -> Vec<String> {
        std::mem::take(&mut self.misses)
    }
}

impl ReadModel for GridSession {
    fn rows(&self) -> Vec<u64> {
        self.rows.committed().to_vec()
    }

    fn loaded(&self, division: u64, bar: u64) -> bool {
        self.tiles.holds(bar, division)
    }

    fn visible_ticks(&self, division: u64, view: &Viewport) -> Vec<&Tick> {
        view.origin()
            .checked_add(view.visible_span())
            .map(|far| self.tiles.visible_ticks(division, view.origin(), &far))
            .unwrap_or_default()
    }

    fn tick_after(&self, division: u64, time: &Ratio) -> Neighbour<'_> {
        self.tiles.tick_after(division, time)
    }

    fn tick_before(&self, division: u64, time: &Ratio) -> Neighbour<'_> {
        self.tiles.tick_before(division, time)
    }

    fn tick(&self, key: &PositionKey) -> Option<&Tick> {
        self.tiles.find(key)
    }

    fn tick_source(&self, key: &PositionKey) -> Option<String> {
        self.tiles.source_of(key).map(str::to_owned)
    }

    fn membership(&self, position: &PositionKey) -> Vec<u64> {
        self.tiles
            .reaching(position)
            .into_iter()
            .filter(|division| self.rows.committed().contains(division))
            .collect()
    }

    fn membership_state(&self, position: &PositionKey, division: u64) -> MembershipState {
        // A removed row, or a position the statuses are not about, has no
        // evidence for the current row set (R4a).
        if self.members.position() != Some(position) || !self.rows.all().contains(&division) {
            return MembershipState::Unverified;
        }
        self.members.status(division)
    }

    fn row_state(&self, division: u64) -> Option<RowPlan> {
        self.plan()
            .rows
            .into_iter()
            .find(|row| row.division == division)
    }

    fn spans(&self, division: u64) -> Vec<UnavailableGroup> {
        self.tiles.unavailable_groups(division)
    }

    fn range(&self) -> Option<(Ratio, Ratio)> {
        self.viewport
            .as_ref()
            .map(|view| (view.range_start().clone(), view.range_length().clone()))
    }

    fn frames_per_bar(&self) -> Option<Ratio> {
        self.tiles.bar_length()
    }

    // ---- U6 additions (FD N1, N3, N7, F1, S4; LC50): read only over the tiles
    // and the live plan, with the window-failure map the one new piece of state.

    fn stop_after(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_> {
        self.search(division, time, inclusive, true)
    }

    fn stop_before(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_> {
        self.search(division, time, inclusive, false)
    }

    fn spans_between(&self, division: u64, from: &Ratio, to: &Ratio) -> Vec<UnavailableSpan> {
        self.tiles.unavailable_spans(division, from, to)
    }

    fn status_text(&self, division: u64, bar: Option<u64>) -> Option<String> {
        let plan = self.plan();
        let row = plan.row(division)?;
        let load_failed = self.load_failed_words();
        if let Some(bar) = bar {
            return segment_text(&segment_of(row, bar)?.state, &load_failed);
        }
        // The row-level text: the first segment that is not `Ticks`, else, when
        // no tick or span of the row lies in view, the new sentence.
        if let Some(text) = row
            .segments
            .iter()
            .find_map(|segment| segment_text(&segment.state, &load_failed))
        {
            return Some(text);
        }
        let view = self.viewport.as_ref()?;
        let far = view.origin().checked_add(view.visible_span())?;
        let in_view = !self
            .tiles
            .visible_ticks(division, view.origin(), &far)
            .is_empty()
            || !self
                .tiles
                .unavailable_spans(division, view.origin(), &far)
                .is_empty();
        (!in_view).then(texts::no_tick_in_view)
    }

    fn unchecked_reason(&self, position: &PositionKey, division: u64) -> UncheckedReason {
        let Some(groups) = self.groups() else {
            return UncheckedReason::NotYetChecked;
        };
        match member_request(groups, position.bar(), division) {
            None => UncheckedReason::TooBigToAsk,
            Some(query) if self.memory.is_failed(&query) => self.failed_check_reason(&query),
            Some(_) => UncheckedReason::NotYetChecked,
        }
    }

    fn rowset(&self) -> u64 {
        self.rows.rowset()
    }

    fn failure_serial(&self) -> u64 {
        self.memory.failure_serial()
    }

    fn failure_covering(&self, division: u64, bar: u64) -> Option<u64> {
        self.memory.failure_covering(division, bar)
    }

    fn load_outstanding(&self, division: u64, bar: u64) -> bool {
        if self.latched.is_some() || self.tiles.holds(bar, division) {
            return false;
        }
        let covers = |window: &WindowRequest| {
            window.bar_count > 0
                && window.first_bar <= bar
                && bar <= window.last_bar()
                && window.divisions.contains(&division)
        };
        // A request that stores tiles (a window or a row fetch, not the pinned
        // tile or a membership query) and whose answer is still wanted.
        let stores = |meta: &Meta| match &meta.purpose {
            Purpose::Window { window } | Purpose::Row { window } => {
                covers(window) && self.is_current(meta)
            }
            _ => false,
        };
        // Received and not yet applied.
        if self.received.values().any(|(meta, _)| stores(meta)) {
            return true;
        }
        // Running, and not superseded.
        if let Some(running) = self.gate.in_worker()
            && !running.superseded
            && self.inflight.get(&running.id).is_some_and(stores)
        {
            return true;
        }
        // Queued in the waiting slot.
        if self
            .gate
            .waiting()
            .is_some_and(|queued| stores(&queued.meta))
        {
            return true;
        }
        // Planned: the live plan wants it, and the planner will queue it (it
        // does nothing while an update is pending).
        if self.update_pending() {
            return false;
        }
        match self.plan().action {
            Action::Fetch { kind, request } => {
                covers(&request)
                    && !(kind == FetchKind::Window
                        && self.pin.is_some()
                        && self.pin_window().as_ref() == Some(&request))
            }
            Action::Reuse => false,
        }
    }
}

/// The words of a segment's state; none for `Ticks`. `load_failed` is the words
/// of a load-failed bar: the engine's, or the recorded variant in recorded mode.
fn segment_text(state: &RowState, load_failed: &str) -> Option<String> {
    match state {
        RowState::Ticks => None,
        RowState::Dense => Some(texts::dense()),
        RowState::Waiting => Some(texts::waiting()),
        RowState::LoadFailed => Some(load_failed.to_owned()),
        RowState::OverBudget { text, .. } => Some(text.clone()),
    }
}

/// The segment of a row's plan that holds a bar.
fn segment_of(row: &RowPlan, bar: u64) -> Option<&RowSegment> {
    row.segments
        .iter()
        .find(|segment| segment.first_bar <= bar && bar <= segment.last_bar)
}

impl GridSession {
    /// The words of a load-failed bar: the engine's, or the recorded variant of
    /// X2 in recorded mode.
    pub(crate) fn load_failed_words(&self) -> String {
        #[cfg(feature = "recorded")]
        if self.recorded {
            return crate::message::recorded_texts::window_load_failed();
        }
        texts::load_failed()
    }

    /// The reason a failed membership query gives: the recorded words when the
    /// query missed, otherwise the engine's failed check.
    fn failed_check_reason(&self, query: &WindowRequest) -> UncheckedReason {
        #[cfg(feature = "recorded")]
        if self.missed_checks.contains(query) {
            return UncheckedReason::NoRecording;
        }
        let _ = query;
        UncheckedReason::CheckFailed
    }

    /// The neighbouring stop of a row, with `Blocked` decided from the live
    /// plan (FD N1): the row is `Dense` in view (the blocking bar is the
    /// origin's own), or the segment of the `wanted_bar` is `Dense`,
    /// `LoadFailed` or `OverBudget`. A `Waiting` bar, or one outside the plan,
    /// stays `Beyond`.
    fn search(
        &self,
        division: u64,
        time: &Ratio,
        inclusive: bool,
        forward: bool,
    ) -> StopSearch<'_> {
        let Some((first, count)) = self.range_bars() else {
            return StopSearch::RangeEnd;
        };
        let range = (first, first.saturating_add(count.saturating_sub(1)));
        let plan = self.plan();
        let row = plan.row(division);
        let dense = row.is_some_and(|row| {
            row.segments
                .iter()
                .any(|segment| segment.state == RowState::Dense)
        });
        if dense && let Some(bar) = self.tiles.origin_bar(time, range) {
            return StopSearch::Blocked { bar };
        }
        let found = if forward {
            self.tiles.stop_after(division, time, inclusive, range)
        } else {
            self.tiles.stop_before(division, time, inclusive, range)
        };
        let StopSearch::Beyond { wanted_bar } = found else {
            return found;
        };
        let blocks = row
            .and_then(|row| segment_of(row, wanted_bar))
            .is_some_and(|segment| {
                matches!(
                    segment.state,
                    RowState::Dense | RowState::LoadFailed | RowState::OverBudget { .. }
                )
            });
        if blocks {
            StopSearch::Blocked { bar: wanted_bar }
        } else {
            found
        }
    }
}

impl GridSession {
    fn latch(&mut self, start_failed: bool) -> Effect {
        let error = guard_error(start_failed);
        let effect = self.show_error(&error);
        self.latched = Some(error);
        effect
    }

    fn apply_document(&mut self, text: &str, request: GridRequest) -> Effect {
        match decode_outcome(text) {
            Ok(Outcome::Error(error)) => self.show_error(&error),
            Ok(Outcome::GridResult(result)) => match DisplayedGrid::new(result, request) {
                Ok(grid) => {
                    let request_changed = self
                        .displayed
                        .as_ref()
                        .is_none_or(|shown| shown.request() != grid.request());
                    self.displayed = Some(grid);
                    self.line = Some(Message::updated());
                    Effect::GridReplaced { request_changed }
                }
                Err(_) => self.show_error(&ContractError::engine_failure()),
            },
            // A reply that is not an outcome at all is a failed engine, but
            // not a trap or a failed start, so the bridge is not latched.
            Err(_) => self.show_error(&ContractError::engine_failure()),
        }
    }

    /// Presses Update grid and, when a request is sent, calls the bridge and
    /// applies its answer at once. `None` when nothing was sent.
    pub fn submit(&mut self, draft: &SettingsDraft, bridge: &mut dyn Bridge) -> Option<Answered> {
        match self.press(draft) {
            Press::Send(submission) => {
                let answer = bridge.call(&submission.text);
                Some(self.answer(submission.sequence, answer))
            }
            Press::NotSent => None,
        }
    }
}
