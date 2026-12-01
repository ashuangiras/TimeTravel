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

use timetravel_contract::{ContractError, GridRequest, Outcome, decode_outcome, encode_request};

use crate::grid::DisplayedGrid;
use crate::message::{LATCHED_ENGINE_FAILURE, Message};
use crate::settings::SettingsDraft;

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

/// The grid session: numbering, the displayed grid, the status line and the
/// latched bridge failure.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GridSession {
    latest: u64,
    pending: Option<Pending>,
    displayed: Option<DisplayedGrid>,
    line: Option<Message>,
    latched: Option<ContractError>,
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
        };
        Answered {
            effect,
            console_detail,
        }
    }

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
