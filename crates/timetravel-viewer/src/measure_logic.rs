//! The decisions of the measurement build that need no browser (LC56, LC57):
//! which request an injection arm is consumed by, what the arms and the held
//! request remember, and when the focus-frame token is armed and drawn. They are
//! pure state machines so that native tests can pin them; the page-facing code
//! that writes marks and reaches the worker is in `inject.rs` and `measure.rs`.
//!
//! This module is compiled only for the measurement build (the `measure`
//! feature) and for the crate's own tests, never for the shipped viewer, and it
//! holds no JavaScript name: the shipped-output check searches for those.

#![cfg_attr(not(feature = "measure"), allow(dead_code))]

use timetravel_viewer_core::RequestKind;

/// The one fixed refused request `failNextWindow()` sends in place of the real
/// window request (PD "How the injection reaches the lifecycle"): the raw
/// `tempo 0000000120` limit regression of `fixtures/raw/`, which the real engine
/// refuses at contract 0.1 with `limit-exceeded` (`tempo-whole-digits`). The
/// refusal is the engine's own answer through the real worker, so it is an
/// ordinary failed answer, never a trap or a failed start (nothing latches).
pub const REFUSED_FIXTURE: &str = r#"{"version":"0.1","tempo":{"value":"0000000120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;

/// The longest hold an arm accepts, in milliseconds: ten minutes, far above any
/// check, so a mistyped value cannot park a request for hours.
pub const MAX_HOLD_MS: f64 = 600_000.0;

/// A request is eligible for an arm only when it is a plain window: kind
/// `Window` and not the pinned selection tile's fetch (which is also of kind
/// `Window`). A row, pin, membership or update request leaves every arm alone.
#[must_use]
pub fn eligible(kind: RequestKind, plain_window: bool) -> bool {
    kind == RequestKind::Window && plain_window
}

/// What a consumed request carries out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Taken {
    /// Hold the worker's answer back this long before the session is told.
    pub delay_ms: Option<u32>,
    /// Postpone the apply task this long (the held request's id is in
    /// [`Arms::held_apply`]).
    pub hold_ms: Option<u32>,
    /// Send the refused fixture instead of the request's own text.
    pub fail: bool,
}

/// The three one-shot arms, the count of injections and the held request.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arms {
    delay: Option<u32>,
    hold: Option<u32>,
    fail: bool,
    /// Arms made plus arms consumed since the page loaded; `clear` never resets
    /// it, so a performance run that finds it above zero is discarded.
    count: u64,
    /// The id of the request whose apply is postponed: at most one, because each
    /// arm is one-shot. Cleared when the request is applied or discarded.
    held_apply: Option<(u64, u32)>,
}

/// A hold in whole milliseconds, if the value is a usable one.
#[must_use]
pub fn hold_ms(value: f64) -> Option<u32> {
    if value.is_finite() && (0.0..=MAX_HOLD_MS).contains(&value) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Some(value.round() as u32)
    } else {
        None
    }
}

impl Arms {
    /// Arms a delay of the next plain window's delivery. Returns whether the
    /// value was usable.
    pub fn arm_delay(&mut self, ms: f64) -> bool {
        let Some(ms) = hold_ms(ms) else {
            return false;
        };
        self.delay = Some(ms);
        self.count += 1;
        true
    }

    /// Arms a postponed apply of the next plain window's answer.
    pub fn arm_hold(&mut self, ms: f64) -> bool {
        let Some(ms) = hold_ms(ms) else {
            return false;
        };
        self.hold = Some(ms);
        self.count += 1;
        true
    }

    /// Arms a refused answer for the next plain window.
    pub fn arm_fail(&mut self) {
        self.fail = true;
        self.count += 1;
    }

    /// Disarms every arm. The count and a request already held are kept: a hold
    /// that is under way ends by itself.
    pub fn clear(&mut self) {
        self.delay = None;
        self.hold = None;
        self.fail = false;
    }

    /// The count of arms made and consumed since the page loaded.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// Whether any arm is waiting.
    #[cfg(test)]
    #[must_use]
    pub const fn armed(&self) -> bool {
        self.delay.is_some() || self.hold.is_some() || self.fail
    }

    /// The request with this id is about to be sent. An eligible request consumes
    /// every armed arm (each is one-shot); any other leaves them all armed.
    pub fn take(&mut self, id: u64, eligible: bool) -> Taken {
        if !eligible {
            return Taken::default();
        }
        let taken = Taken {
            delay_ms: self.delay.take(),
            hold_ms: self.hold.take(),
            fail: std::mem::take(&mut self.fail),
        };
        self.count += u64::from(taken.delay_ms.is_some())
            + u64::from(taken.hold_ms.is_some())
            + u64::from(taken.fail);
        if let Some(ms) = taken.hold_ms {
            self.held_apply = Some((id, ms));
        }
        taken
    }

    /// The postponement of this request's apply, if it is the held one.
    #[must_use]
    pub fn apply_wait(&self, id: u64) -> Option<u32> {
        self.held_apply
            .filter(|(held, _)| *held == id)
            .map(|(_, ms)| ms)
    }

    /// The request is applied or was discarded: it no longer holds anything.
    /// Returns whether it was the held one.
    pub fn release(&mut self, id: u64) -> bool {
        if self.held_apply.is_some_and(|(held, _)| held == id) {
            self.held_apply = None;
            true
        } else {
            false
        }
    }

    /// The id of the request whose apply is postponed, if any.
    #[cfg(test)]
    #[must_use]
    pub fn held(&self) -> Option<u64> {
        self.held_apply.map(|(id, _)| id)
    }
}

/// What the focus-frame mark reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn {
    /// The key press whose state change this draw shows.
    pub seq: u64,
    /// Earlier presses whose measurement was replaced before it was drawn.
    pub superseded: Vec<u64>,
}

/// What `tt:move-completed` reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completed {
    /// The press that started the move, if the page knows it.
    pub seq: Option<u64>,
    /// How many times the move was re-targeted to a later bar.
    pub retargets: u32,
}

/// The press counter, the re-target counter and the focus-frame token (PD
/// "What `tt:focus-frame` ends on").
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyMarks {
    seq: u64,
    /// The press that left a pending move waiting for a window.
    pending: Option<u64>,
    retargets: u32,
    /// The press whose state change the next draw shows.
    token: Option<u64>,
    superseded: Vec<u64>,
}

/// How many replaced measurements are listed with one focus-frame mark.
const SUPERSEDED_LIMIT: usize = 8;

impl KeyMarks {
    /// A key event reached the handler: the press's sequence number.
    pub fn key_down(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    /// A handled press is finished. `waiting` is whether it left a move waiting
    /// for a window (the token waits for the completed move: the loading frame
    /// does not end the measurement); `changed` is whether it changed the focus,
    /// the selection or the view. A press that changed nothing arms nothing.
    pub fn handled(&mut self, seq: u64, waiting: bool, changed: bool) {
        if waiting {
            self.pending = Some(seq);
            self.retargets = 0;
        } else {
            self.pending = None;
            if changed {
                self.arm(seq);
            }
        }
    }

    /// The pending move was re-targeted to a later bar.
    pub fn advanced(&mut self) {
        self.retargets += 1;
    }

    /// The move landed: the token is armed for the press that started it.
    pub fn completed(&mut self) -> Completed {
        let seq = self.pending.take();
        if let Some(seq) = seq {
            self.arm(seq);
        }
        Completed {
            seq,
            retargets: std::mem::take(&mut self.retargets),
        }
    }

    /// A draw finished: if the token is armed this draw is the focus frame.
    pub fn drawn(&mut self) -> Option<Drawn> {
        let seq = self.token.take()?;
        Some(Drawn {
            seq,
            superseded: std::mem::take(&mut self.superseded),
        })
    }

    fn arm(&mut self, seq: u64) {
        if let Some(replaced) = self.token.replace(seq)
            && self.superseded.len() < SUPERSEDED_LIMIT
        {
            self.superseded.push(replaced);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_refused_fixture_is_the_raw_limit_regression_of_the_fixtures_folder() {
        let file = include_str!("../../../fixtures/raw/limit-regression-tempo-0000000120.json");
        let escaped = REFUSED_FIXTURE.replace('"', "\\\"");
        assert!(
            file.contains(&escaped),
            "the constant must be the fixture's input text"
        );
    }

    #[test]
    fn only_a_plain_window_is_eligible() {
        assert!(eligible(RequestKind::Window, true));
        // A pin fetch is of kind Window too, but is not a plain window.
        assert!(!eligible(RequestKind::Window, false));
        assert!(!eligible(RequestKind::Row, false));
        assert!(!eligible(RequestKind::Member, false));
        assert!(!eligible(RequestKind::Update, false));
        // The purpose alone is not enough either.
        assert!(!eligible(RequestKind::Row, true));
    }

    #[test]
    fn an_arm_is_consumed_by_the_next_plain_window_only() {
        let mut arms = Arms::default();
        assert!(arms.arm_delay(250.0));
        arms.arm_fail();
        assert!(arms.arm_hold(40.0));
        assert_eq!(arms.count(), 3);
        // A pin, row or membership request leaves every arm armed.
        assert_eq!(arms.take(1, false), Taken::default());
        assert_eq!(arms.take(2, false), Taken::default());
        assert!(arms.armed());
        assert_eq!(arms.count(), 3);
        // The plain window takes all three, once.
        let taken = arms.take(3, true);
        assert_eq!(
            taken,
            Taken {
                delay_ms: Some(250),
                hold_ms: Some(40),
                fail: true
            }
        );
        assert!(!arms.armed());
        assert_eq!(arms.count(), 6, "three arms and three consumptions");
        // One-shot: the next plain window finds nothing.
        assert_eq!(arms.take(4, true), Taken::default());
        assert_eq!(arms.count(), 6);
    }

    #[test]
    fn clear_disarms_but_never_resets_the_count() {
        let mut arms = Arms::default();
        arms.arm_fail();
        assert!(arms.arm_delay(10.0));
        arms.clear();
        assert!(!arms.armed());
        assert_eq!(arms.count(), 2);
        assert_eq!(arms.take(1, true), Taken::default());
        assert_eq!(arms.count(), 2, "nothing was consumed");
    }

    #[test]
    fn an_unusable_hold_is_refused_and_counts_nothing() {
        let mut arms = Arms::default();
        for bad in [f64::NAN, f64::INFINITY, -1.0, MAX_HOLD_MS + 1.0] {
            assert!(!arms.arm_delay(bad));
            assert!(!arms.arm_hold(bad));
        }
        assert!(!arms.armed());
        assert_eq!(arms.count(), 0);
        assert_eq!(hold_ms(0.0), Some(0));
        assert_eq!(hold_ms(MAX_HOLD_MS), Some(600_000));
        assert_eq!(hold_ms(12.6), Some(13));
    }

    #[test]
    fn the_held_request_is_one_value_cleared_on_apply_or_discard() {
        let mut arms = Arms::default();
        assert!(arms.arm_hold(30.0));
        let _ = arms.take(7, true);
        assert_eq!(arms.held(), Some(7));
        assert_eq!(arms.apply_wait(7), Some(30));
        assert_eq!(arms.apply_wait(8), None, "another request is not held");
        assert!(!arms.release(8), "another request does not release it");
        assert_eq!(arms.held(), Some(7));
        assert!(arms.release(7));
        assert_eq!(arms.held(), None);
        assert_eq!(arms.apply_wait(7), None);
        // Discarded as superseded: the same release.
        assert!(arms.arm_hold(5.0));
        let _ = arms.take(9, true);
        assert!(arms.release(9));
        assert_eq!(arms.held(), None);
        // `clear` leaves a hold that is under way to end by itself.
        assert!(arms.arm_hold(5.0));
        let _ = arms.take(11, true);
        arms.clear();
        assert_eq!(arms.held(), Some(11));
    }

    #[test]
    fn a_press_that_lands_at_once_arms_the_token_for_the_next_draw() {
        let mut keys = KeyMarks::default();
        let seq = keys.key_down();
        keys.handled(seq, false, true);
        assert_eq!(
            keys.drawn(),
            Some(Drawn {
                seq,
                superseded: vec![]
            })
        );
        assert_eq!(keys.drawn(), None, "the token is cleared by the draw");
    }

    #[test]
    fn a_press_that_changes_nothing_never_arms() {
        let mut keys = KeyMarks::default();
        let seq = keys.key_down();
        keys.handled(seq, false, false);
        assert_eq!(keys.drawn(), None);
    }

    #[test]
    fn an_arrow_that_waits_is_measured_at_the_completed_move_not_the_loading_frame() {
        let mut keys = KeyMarks::default();
        let seq = keys.key_down();
        keys.handled(seq, true, true);
        // The loading frame draws the revealed view: the token is not armed yet.
        assert_eq!(keys.drawn(), None);
        keys.advanced();
        keys.advanced();
        assert_eq!(
            keys.completed(),
            Completed {
                seq: Some(seq),
                retargets: 2
            }
        );
        assert_eq!(
            keys.drawn(),
            Some(Drawn {
                seq,
                superseded: vec![]
            })
        );
    }

    #[test]
    fn a_second_press_replaces_the_token_and_lists_the_first_as_superseded() {
        let mut keys = KeyMarks::default();
        let first = keys.key_down();
        keys.handled(first, false, true);
        let second = keys.key_down();
        keys.handled(second, false, true);
        assert_eq!(
            keys.drawn(),
            Some(Drawn {
                seq: second,
                superseded: vec![first]
            })
        );
        // The list is reported once.
        let third = keys.key_down();
        keys.handled(third, false, true);
        assert_eq!(keys.drawn().map(|drawn| drawn.superseded), Some(vec![]));
    }

    #[test]
    fn a_newer_press_cancels_the_waiting_one_so_its_move_cannot_arm_the_token() {
        let mut keys = KeyMarks::default();
        let waiting = keys.key_down();
        keys.handled(waiting, true, true);
        let newer = keys.key_down();
        keys.handled(newer, false, false);
        let done = keys.completed();
        assert_eq!(done.seq, None);
        assert_eq!(keys.drawn(), None);
    }

    #[test]
    fn the_retarget_count_starts_again_with_each_waiting_press() {
        let mut keys = KeyMarks::default();
        let first = keys.key_down();
        keys.handled(first, true, true);
        keys.advanced();
        let second = keys.key_down();
        keys.handled(second, true, true);
        assert_eq!(keys.completed().retargets, 0);
    }
}
