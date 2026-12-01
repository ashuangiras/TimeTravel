//! `Submission` numbering, the newest-only and settings-problem rules, the
//! bridge-call guard and the latched failure (BR7.3, BR7.4, S8, S16, S25,
//! NFR10.12, NFR10.13). The bridge is a replaceable seam: these tests use a
//! stub for the failure modes and the real native text entry for the rest.

use std::collections::VecDeque;

mod common;

use timetravel_contract::decode_request;
use timetravel_viewer_core::{
    Bridge, BridgeAnswer, Effect, GridSession, Message, MessageKind, Press, SettingsDraft,
};

/// A bridge that gives scripted answers and records every request text.
#[derive(Default)]
struct StubBridge {
    answers: VecDeque<BridgeAnswer>,
    calls: Vec<String>,
}

impl StubBridge {
    fn answering(answers: impl IntoIterator<Item = BridgeAnswer>) -> Self {
        Self {
            answers: answers.into_iter().collect(),
            calls: Vec::new(),
        }
    }
}

impl Bridge for StubBridge {
    fn call(&mut self, request_text: &str) -> BridgeAnswer {
        self.calls.push(request_text.to_owned());
        self.answers
            .pop_front()
            .unwrap_or_else(|| BridgeAnswer::Trapped("the stub ran out of answers".to_owned()))
    }
}

/// The real engine through the bridge's plain Rust entry.
struct RealBridge;

impl Bridge for RealBridge {
    fn call(&mut self, request_text: &str) -> BridgeAnswer {
        BridgeAnswer::Document(timetravel_bridge::handle_request(request_text))
    }
}

fn typed(change: impl FnOnce(&mut SettingsDraft)) -> SettingsDraft {
    let mut draft = SettingsDraft::default();
    change(&mut draft);
    draft
}

fn line(session: &GridSession) -> String {
    session.line().map(Message::line).unwrap_or_default()
}

fn send(press: Press) -> timetravel_viewer_core::Submission {
    match press {
        Press::Send(submission) => *submission,
        Press::NotSent => panic!("expected a request to be sent"),
    }
}

#[test]
fn session_a_press_with_readable_fields_is_numbered_and_sends_the_request() {
    let mut session = GridSession::new();
    assert_eq!(session.line(), None, "no message before the first press");
    let submission = send(session.press(&SettingsDraft::default()));
    assert_eq!(submission.sequence, 1);
    assert_eq!(session.pending(), Some(1));
    assert_eq!(line(&session), "Updating grid...");
    // The text the bridge receives is the shared encoding of the request.
    assert_eq!(
        decode_request(submission.text.as_bytes()).expect("decodes"),
        submission.request
    );
    assert!(session.displayed().is_none(), "the timeline stays empty");
}

#[test]
fn session_the_real_engine_answers_the_default_settings_with_the_two_bar_grid() {
    let mut session = GridSession::new();
    let answered = session
        .submit(&SettingsDraft::default(), &mut RealBridge)
        .expect("a request was sent");
    assert_eq!(
        answered.effect,
        Effect::GridReplaced {
            request_changed: true
        }
    );
    assert_eq!(answered.console_detail, None);
    assert_eq!(line(&session), "Grid updated.");
    assert_eq!(session.pending(), None);
    let grid = session.displayed().expect("a grid");
    assert_eq!(grid.range_length().to_string(), "192000");
    // Exactly what the two-bar fixture records for the same request.
    assert_eq!(grid, &common::two_bar_grid());
}

#[test]
fn session_an_unreadable_field_shows_the_settings_problem_and_makes_no_call() {
    let mut session = GridSession::new();
    let mut bridge = StubBridge::default();
    let draft = typed(|draft| draft.start_bar = "1.0".to_owned());
    assert!(session.submit(&draft, &mut bridge).is_none());
    assert!(bridge.calls.is_empty(), "no engine call is made");
    assert_eq!(
        line(&session),
        "Settings problem. Start bar must be a whole number, written with digits only."
    );
    assert_eq!(session.latest_sequence(), 1, "the press is numbered anyway");
    assert_eq!(session.pending(), None);
}

#[test]
fn session_only_the_newest_press_may_change_the_result_or_the_status() {
    let mut session = GridSession::new();
    let first = send(session.press(&SettingsDraft::default()));
    let second = send(session.press(&SettingsDraft::default()));
    assert_eq!((first.sequence, second.sequence), (1, 2));

    // The older answer arrives while the newer one is pending: ignored.
    let document = timetravel_bridge::handle_request(&first.text);
    let ignored = session.answer(1, BridgeAnswer::Document(document.clone()));
    assert_eq!(ignored.effect, Effect::Ignored);
    assert!(session.displayed().is_none());
    assert_eq!(line(&session), "Updating grid...");
    assert_eq!(session.pending(), Some(2));

    // The newer one is applied; a late repeat of the older one is ignored too.
    let applied = session.answer(2, BridgeAnswer::Document(document.clone()));
    assert!(matches!(applied.effect, Effect::GridReplaced { .. }));
    assert_eq!(
        session.answer(1, BridgeAnswer::Document(document)).effect,
        Effect::Ignored
    );
    assert_eq!(line(&session), "Grid updated.");
}

#[test]
fn session_a_settings_problem_supersedes_a_pending_request() {
    // S16: press, then fix nothing and press again with a bad Start bar.
    let mut session = GridSession::new();
    session
        .submit(&SettingsDraft::default(), &mut RealBridge)
        .expect("sent");
    let kept = session.displayed().cloned().expect("a grid is displayed");

    let pending = send(session.press(&SettingsDraft::default()));
    assert_eq!(session.pending(), Some(pending.sequence));
    let bad = typed(|draft| draft.start_bar = "x".to_owned());
    assert!(matches!(session.press(&bad), Press::NotSent));
    assert_eq!(session.pending(), None, "superseded");

    let late = timetravel_bridge::handle_request(&pending.text);
    assert_eq!(
        session
            .answer(pending.sequence, BridgeAnswer::Document(late))
            .effect,
        Effect::Ignored
    );
    assert_eq!(session.displayed(), Some(&kept), "the displayed grid stays");
    assert!(line(&session).starts_with("Settings problem. Start bar"));
}

#[test]
fn session_an_error_answer_shows_one_line_and_keeps_the_grid() {
    let mut session = GridSession::new();
    session
        .submit(&SettingsDraft::default(), &mut RealBridge)
        .expect("sent");
    let kept = session.displayed().cloned().expect("a grid");

    // S5: a tempo that is not digits (from U2 an invalid-field error; U1
    // answered not-yet-supported).
    let draft = typed(|draft| draft.tempo = "abc".to_owned());
    let answered = session.submit(&draft, &mut RealBridge).expect("sent");
    assert_eq!(answered.effect, Effect::ErrorShown);
    assert_eq!(
        answered.console_detail, None,
        "no console output for an error answer"
    );
    assert_eq!(
        line(&session),
        "Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3. (invalid-field)"
    );
    assert_eq!(
        session.line().map(Message::kind),
        Some(MessageKind::EngineError)
    );
    assert_eq!(session.displayed(), Some(&kept));
    assert!(
        !session.is_latched(),
        "an error answer does not latch the bridge"
    );

    // S17: a zero tempo is refused too (from U2 a bar count of 1 with the five
    // rows is a valid request, so it no longer serves as an error case).
    let draft = typed(|draft| draft.tempo = "0".to_owned());
    session.submit(&draft, &mut RealBridge).expect("sent");
    assert!(line(&session).ends_with("(invalid-field)"));
    assert_eq!(session.displayed(), Some(&kept));
}

#[test]
fn session_a_reply_that_is_not_an_outcome_is_an_engine_failure_that_does_not_latch() {
    let mut session = GridSession::new();
    let mut bridge = StubBridge::answering([BridgeAnswer::Document("not json".to_owned())]);
    let answered = session
        .submit(&SettingsDraft::default(), &mut bridge)
        .expect("sent");
    assert_eq!(answered.effect, Effect::ErrorShown);
    assert_eq!(answered.console_detail, None);
    assert_eq!(
        line(&session),
        "The engine failed. Try again. (internal-failure)"
    );
    assert!(!session.is_latched());
}

#[test]
fn session_a_trapped_call_becomes_an_internal_failure_and_latches_until_reload() {
    let mut session = GridSession::new();
    session
        .submit(&SettingsDraft::default(), &mut RealBridge)
        .expect("sent");
    let kept = session.displayed().cloned().expect("a grid");

    let mut bridge =
        StubBridge::answering([BridgeAnswer::Trapped("unreachable executed".to_owned())]);
    let answered = session
        .submit(&typed(|draft| draft.tempo = "121".to_owned()), &mut bridge)
        .expect("sent");
    assert_eq!(answered.effect, Effect::ErrorShown);
    let detail = answered
        .console_detail
        .expect("a trap is written to the console");
    assert!(detail.contains("unreachable executed"), "{detail}");
    assert_eq!(
        line(&session),
        "The engine failed. Reload the page to try again. (internal-failure)"
    );
    assert!(session.is_latched());
    assert_eq!(
        session.displayed(),
        Some(&kept),
        "the previous grid is kept"
    );

    // Latched: a new press shows the same error and never calls the bridge.
    assert!(matches!(
        session.press(&SettingsDraft::default()),
        Press::NotSent
    ));
    assert_eq!(
        line(&session),
        "The engine failed. Reload the page to try again. (internal-failure)"
    );
    assert_eq!(bridge.calls.len(), 1, "the bridge was not called again");
    assert_eq!(session.latest_sequence(), 3, "the press is still numbered");
    assert_eq!(session.displayed(), Some(&kept));
}

#[test]
fn session_a_failed_start_is_the_wasm_start_failure_error_and_latches() {
    // S25: the viewer is used while the bridge cannot start.
    let mut session = GridSession::new();
    let mut bridge =
        StubBridge::answering([BridgeAnswer::StartFailed("no such module".to_owned())]);
    let answered = session
        .submit(&SettingsDraft::default(), &mut bridge)
        .expect("sent");
    assert_eq!(answered.effect, Effect::ErrorShown);
    assert!(
        answered
            .console_detail
            .expect("console detail")
            .contains("no such module")
    );
    assert_eq!(
        line(&session),
        "The engine could not start in the browser. Reload the page to try again. (internal-failure)"
    );
    assert!(session.is_latched());
    assert!(session.displayed().is_none(), "no grid");
    // Update grid stays usable: pressing again is numbered and shows the error.
    assert!(matches!(
        session.press(&SettingsDraft::default()),
        Press::NotSent
    ));
    assert_eq!(session.latest_sequence(), 2);
}

#[test]
fn session_a_stale_submissions_failure_is_ignored_like_any_stale_answer() {
    let mut session = GridSession::new();
    let first = send(session.press(&SettingsDraft::default()));
    let second = send(session.press(&SettingsDraft::default()));
    let stale = session.answer(
        first.sequence,
        BridgeAnswer::Trapped("late trap".to_owned()),
    );
    assert_eq!(stale.effect, Effect::Ignored);
    assert_eq!(stale.console_detail, None);
    assert!(
        !session.is_latched(),
        "only the newest submission can latch"
    );
    let document = timetravel_bridge::handle_request(&second.text);
    assert!(matches!(
        session
            .answer(second.sequence, BridgeAnswer::Document(document))
            .effect,
        Effect::GridReplaced { .. }
    ));
}

#[test]
fn session_a_settings_problem_is_shown_even_when_the_bridge_is_latched() {
    let mut session = GridSession::new();
    let mut bridge = StubBridge::answering([BridgeAnswer::Trapped("x".to_owned())]);
    session.submit(&SettingsDraft::default(), &mut bridge);
    let bad = typed(|draft| draft.sample_rate = String::new());
    assert!(matches!(session.press(&bad), Press::NotSent));
    assert!(line(&session).starts_with("Settings problem. Sample rate"));
}

#[test]
fn session_the_changed_request_rule_compares_whole_numbers_by_value_and_the_tempo_as_typed() {
    let mut session = GridSession::new();
    let changed = |session: &mut GridSession, draft: &SettingsDraft| -> Effect {
        session.submit(draft, &mut RealBridge).expect("sent").effect
    };
    // No grid yet: the first success counts as changed.
    assert_eq!(
        changed(&mut session, &SettingsDraft::default()),
        Effect::GridReplaced {
            request_changed: true
        }
    );
    // The same settings again: identical.
    assert_eq!(
        changed(&mut session, &SettingsDraft::default()),
        Effect::GridReplaced {
            request_changed: false
        }
    );
    // 01 is 1 by value, and spaces are removed: still identical.
    let same_by_value = typed(|draft| {
        draft.start_bar = " 01 ".to_owned();
        draft.bars_to_show = "02".to_owned();
    });
    assert_eq!(
        changed(&mut session, &same_by_value),
        Effect::GridReplaced {
            request_changed: false
        }
    );
    // 120.0 reads as exactly 120 but is a different request (S10).
    let tempo = typed(|draft| draft.tempo = "120.0".to_owned());
    assert_eq!(
        changed(&mut session, &tempo),
        Effect::GridReplaced {
            request_changed: true
        }
    );
    assert_eq!(
        session.displayed().expect("a grid").request().tempo.value,
        "120.0"
    );
}
