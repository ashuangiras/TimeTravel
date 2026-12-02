//! The bridge gate: one request in the worker and one waiting (FD W5, W5c; PD2,
//! PD3; LC35).
//!
//! The gate is pure and owns **no latch**: it reports outcomes (live,
//! superseded) and the session, the one owner of the latched failure, decides
//! what a trap means. A running engine call cannot be interrupted, so a
//! superseded request still occupies the worker until it answers; its result is
//! then reported as superseded and discarded.
//!
//! Requests share the one waiting slot by priority: an Update grid, then a row
//! fetch, then a window fetch, then a membership query. A request replaces the
//! waiting one when its priority is higher or equal; a lower one is not
//! accepted. The planner owns the slot for its own window and row fetches (it
//! sets or withdraws them on every run) and never withdraws a pending Update or
//! membership query.

/// What a request is for, lowest priority first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RequestKind {
    /// A one-row membership query (R4).
    Member,
    /// A window fetch the planner asked for (W2).
    Window,
    /// A fetch the tentative row of an Add needs (R2).
    Row,
    /// An Update grid's first window (W1).
    Update,
}

/// What happened to a request offered to the waiting slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    /// The slot was empty: the request waits.
    Waiting,
    /// The request replaced the waiting one (higher or equal priority).
    Replaced,
    /// A higher-priority request already waits: this one is not accepted.
    Refused,
}

/// A request handed to the worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent<T> {
    /// The gate's id, a counter starting at 1.
    pub id: u64,
    /// What it is for.
    pub kind: RequestKind,
    /// What the caller attached to it.
    pub payload: T,
}

/// The request currently in the worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InWorker {
    /// Its id.
    pub id: u64,
    /// What it is for.
    pub kind: RequestKind,
    /// Whether it was superseded: its result will be discarded when it
    /// arrives.
    pub superseded: bool,
}

/// How an answer from the worker is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    /// The id answered.
    pub id: u64,
    /// What it was for.
    pub kind: RequestKind,
    /// Whether it was superseded while it ran.
    pub superseded: bool,
}

/// One request in the worker, one waiting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeGate<T> {
    in_worker: Option<InWorker>,
    waiting: Option<(RequestKind, T)>,
    next_id: u64,
}

impl<T> Default for BridgeGate<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> BridgeGate<T> {
    /// An idle gate.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            in_worker: None,
            waiting: None,
            next_id: 1,
        }
    }

    /// Offers a request to the waiting slot by the priority rule.
    pub fn offer(&mut self, kind: RequestKind, payload: T) -> Offer {
        match self.waiting.as_ref().map(|(held, _)| *held) {
            None => {
                self.waiting = Some((kind, payload));
                Offer::Waiting
            }
            Some(held) if kind >= held => {
                self.waiting = Some((kind, payload));
                Offer::Replaced
            }
            Some(_) => Offer::Refused,
        }
    }

    /// The planner's run (PD2): sets the slot to the window or row fetch it
    /// wants, or withdraws its own request when it wants none or the wanted one
    /// changed. A waiting window or row fetch is the planner's own and is
    /// replaced or withdrawn; a waiting membership query is displaced by a
    /// request but never withdrawn; a waiting Update is never replaced or
    /// withdrawn. With nothing wanted there is no offer, and `Refused` is
    /// returned.
    pub fn plan_slot(&mut self, wanted: Option<(RequestKind, T)>) -> Offer {
        let held = self.waiting.as_ref().map(|(held, _)| *held);
        let planners_own = matches!(held, Some(RequestKind::Window | RequestKind::Row));
        let Some((kind, payload)) = wanted else {
            if planners_own {
                self.waiting = None;
            }
            return Offer::Refused;
        };
        match held {
            Some(RequestKind::Update) => Offer::Refused,
            None => {
                self.waiting = Some((kind, payload));
                Offer::Waiting
            }
            // Its own window or row fetch, or a membership query the request
            // displaces.
            Some(_) => {
                self.waiting = Some((kind, payload));
                Offer::Replaced
            }
        }
    }

    /// Moves the waiting request into the worker when the worker is free.
    pub fn take_next(&mut self) -> Option<Sent<T>> {
        if self.in_worker.is_some() {
            return None;
        }
        let (kind, payload) = self.waiting.take()?;
        let id = self.next_id;
        self.next_id += 1;
        self.in_worker = Some(InWorker {
            id,
            kind,
            superseded: false,
        });
        Some(Sent { id, kind, payload })
    }

    /// Marks the request in the worker as superseded when its kind is one of
    /// `kinds`. The call is never interrupted. Returns whether one was marked.
    pub fn supersede_in_worker(&mut self, kinds: &[RequestKind]) -> bool {
        match self.in_worker.as_mut() {
            Some(running) if kinds.contains(&running.kind) => {
                running.superseded = true;
                true
            }
            _ => false,
        }
    }

    /// The worker answered request `id` (live, superseded or failed): reports
    /// it and frees the worker. `None` for an id that is not in the worker.
    pub fn complete(&mut self, id: u64) -> Option<Completion> {
        let running = self.in_worker.take_if(|running| running.id == id)?;
        Some(Completion {
            id,
            kind: running.kind,
            superseded: running.superseded,
        })
    }

    /// Drops the waiting request (a latched failure clears it).
    pub fn clear_waiting(&mut self) {
        self.waiting = None;
    }

    /// The request in the worker, if any.
    #[must_use]
    pub const fn in_worker(&self) -> Option<InWorker> {
        self.in_worker
    }

    /// The kind of the waiting request, if any.
    #[must_use]
    pub fn waiting_kind(&self) -> Option<RequestKind> {
        self.waiting.as_ref().map(|(kind, _)| *kind)
    }

    /// What is attached to the waiting request, if any.
    #[must_use]
    pub fn waiting(&self) -> Option<&T> {
        self.waiting.as_ref().map(|(_, payload)| payload)
    }

    /// Whether the worker is free and nothing waits.
    #[must_use]
    pub const fn is_idle(&self) -> bool {
        self.in_worker.is_none() && self.waiting.is_none()
    }
}
