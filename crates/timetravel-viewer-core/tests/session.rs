//! `Submission` numbering, the newest-only and settings-problem rules, the
//! bridge-call guard and the latched failure (BR7.3, BR7.4, S8, S16, S25,
//! NFR10.12, NFR10.13), and from U5 the windows, rows, the gate and the one
//! latch (FD U1 to U5, R2, R3, R6, W5 to W7; scenarios 8 to 8e, 9, 12, 16, 17,
//! 21, 26a, 26b, 27; PD2 to PD4a; SC9). The bridge is a replaceable seam: these
//! tests use a stub for the failure modes and the real native text entry for the
//! rest; the U5 tests drive the session like the page does, holding each
//! answer back until the test delivers it.

use std::collections::VecDeque;

mod common;

use common::{Setup, frames, window};
use timetravel_contract::decode_request;
use timetravel_viewer_core::{
    AddOutcome, Applied, Bridge, BridgeAnswer, Disposition, Effect, Event, Evidence, GridSession,
    Hit, MembershipState, Message, MessageKind, Navigation, Outgoing, Press, ReadModel,
    RemoveOutcome, RequestKind, SettingsDraft, TickRef, UpdateStart, WindowRequest, pin_request,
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
        "Start bar needs a whole number of 1 or more."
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
    assert!(line(&session).starts_with("Start bar needs a whole number"));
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

// ======================================================================================
// U5: windows, rows, the gate and the one latch
// ======================================================================================

const FIVE: [u64; 5] = [2, 3, 4, 5, 6];

/// Drives a session as the page does: what the gate hands to the worker is held,
/// and the test delivers each answer when it chooses (a call that cannot be
/// interrupted, its result arriving late).
struct Page {
    session: GridSession,
    held: Vec<Outgoing>,
}

impl Page {
    fn new() -> Self {
        Self {
            session: GridSession::new(),
            held: Vec::new(),
        }
    }

    /// An Update grid with the defaults but `bars` bars, answered and applied.
    fn with_grid(bars: &str) -> Self {
        let mut page = Self::new();
        let draft = typed(|draft| draft.bars_to_show = bars.to_owned());
        assert_eq!(
            page.session.begin_update(&draft),
            UpdateStart::Started { number: 1 }
        );
        let sent = page.pump();
        assert_eq!(sent.len(), 1, "the first window goes out");
        assert_eq!(page.answer(sent[0].id), Applied::GridUpdated);
        page.session.take_events();
        page
    }

    /// Takes what the gate hands to the worker (at most one request).
    fn pump(&mut self) -> Vec<Outgoing> {
        let mut sent = Vec::new();
        while let Some(outgoing) = self.session.next_outgoing() {
            self.held.push(outgoing.clone());
            sent.push(outgoing);
        }
        sent
    }

    fn text_of(&self, id: u64) -> String {
        self.held
            .iter()
            .find(|outgoing| outgoing.id == id)
            .unwrap_or_else(|| panic!("request {id} is not in the worker"))
            .text
            .clone()
    }

    /// The real engine's answer to a held request.
    fn real_answer(&self, id: u64) -> BridgeAnswer {
        BridgeAnswer::Document(timetravel_bridge::handle_request(&self.text_of(id)))
    }

    /// Delivers an answer: received, then applied when it is live.
    fn deliver(
        &mut self,
        id: u64,
        answer: BridgeAnswer,
    ) -> (timetravel_viewer_core::Received, Option<Applied>) {
        let received = self.session.receive(id, answer);
        let applied = (received.disposition == Disposition::Live).then(|| self.session.apply(id));
        self.held.retain(|outgoing| outgoing.id != id);
        (received, applied)
    }

    /// Delivers the real engine's answer to a live request and applies it.
    fn answer(&mut self, id: u64) -> Applied {
        let answer = self.real_answer(id);
        self.deliver(id, answer).1.expect("a live answer")
    }

    /// Delivers an engine error as the answer.
    fn fail(&mut self, id: u64) -> Applied {
        self.deliver(id, BridgeAnswer::Document(common::error_document()))
            .1
            .expect("a live answer")
    }

    /// The view shows whole bars `first` to `first + count - 1` (start bar 1).
    fn show_bars(&mut self, first: u64, count: u64) {
        let view = self.session.viewport_mut().expect("a view");
        view.set_view(
            frames(i128::from(first - 1) * 96_000),
            frames(i128::from(count) * 96_000),
        );
        self.session.view_changed();
    }

    /// The tick of a row at an exact frame, selected (pinned).
    fn select(&mut self, division: u64, frame: i128) -> TickRef {
        let found = self
            .session
            .tiles()
            .visible_ticks(division, &frames(frame), &frames(frame + 1))
            .first()
            .map(|tick| tick.key().clone())
            .unwrap_or_else(|| panic!("no tick at {frame} on 1/{division}"));
        let tick = TickRef {
            coordinate: found,
            division: u32::try_from(division).expect("small"),
        };
        self.session.set_pin(Some(tick.clone()));
        self.session.view_changed();
        tick
    }

    fn state(&self, tick: &TickRef, division: u64) -> MembershipState {
        ReadModel::membership_state(&self.session, &tick.coordinate, division)
    }

    fn lines(&self) -> Vec<String> {
        self.session.messages().iter().map(Message::line).collect()
    }

    fn last(&self) -> String {
        self.lines().last().cloned().unwrap_or_default()
    }

    fn count_lines_containing(&self, needle: &str) -> usize {
        self.lines()
            .iter()
            .filter(|line| line.contains(needle))
            .count()
    }
}

fn window_of(page: &Page, id: u64) -> WindowRequest {
    // The request text names startBar, barCount and divisions: rebuild the key.
    let request = decode_request(page.text_of(id).as_bytes()).expect("a request");
    window(
        request.start_bar.to_u64().expect("a bar"),
        request.bar_count.to_u64().expect("a count"),
        &request
            .divisions
            .iter()
            .map(|value| value.to_u64().expect("a division"))
            .collect::<Vec<_>>(),
    )
}

#[test]
fn u5_update_numbers_the_press_queues_the_first_window_and_applies_the_answer() {
    let mut page = Page::new();
    assert_eq!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Started { number: 1 }
    );
    assert!(page.session.update_pending());
    let sent = page.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0].id, sent[0].kind), (1, RequestKind::Update));
    assert_eq!(
        decode_request(sent[0].text.as_bytes()).expect("decodes"),
        window(1, 2, &FIVE).to_grid_request(&Setup::standard().applied()),
        "W1: bars 1 to 2 with all five rows"
    );
    assert_eq!(page.last(), "Updating grid.");
    assert_eq!(page.answer(1), Applied::GridUpdated);
    assert_eq!(page.session.epoch(), 1);
    assert_eq!(
        page.session.take_events(),
        [Event::SettingsApplied { changed: true }]
    );
    assert_eq!(page.last(), "Grid updated.");
    assert_eq!(page.session.tiles().len(), 1);
    assert!(page.session.viewport().is_some(), "the view is Fit range");
    assert!(!page.session.update_pending());
    assert!(!page.session.is_previous());
}

#[test]
fn u5_scenario_9_only_the_latest_update_may_change_the_result_even_if_the_older_answer_is_an_error()
{
    let mut page = Page::new();
    let bad = typed(|draft| draft.tempo = "abc".to_owned());
    assert_eq!(
        page.session.begin_update(&bad),
        UpdateStart::Started { number: 1 }
    );
    let first = page.pump();
    assert_eq!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Started { number: 2 }
    );
    assert!(
        page.pump().is_empty(),
        "the worker is busy: the second waits"
    );
    // The first, slower answer arrives: an error, discarded whatever its content.
    let answer = page.real_answer(first[0].id);
    let (received, applied) = page.deliver(first[0].id, answer);
    assert_eq!(received.disposition, Disposition::Discarded);
    assert_eq!(applied, None);
    assert!(
        page.session.update_pending(),
        "the newer update is still pending"
    );
    assert!(page.session.tiles().is_empty());
    assert_eq!(page.count_lines_containing("invalid-field"), 0);
    assert_eq!(page.last(), "Updating grid.");
    // The newer one goes out, and only it changes the result and the status.
    let second = page.pump();
    assert_eq!(second.len(), 1);
    assert_eq!(page.answer(second[0].id), Applied::GridUpdated);
    assert_eq!(page.last(), "Grid updated.");
    assert_eq!(page.count_lines_containing("invalid-field"), 0);
}

#[test]
fn u5_three_presses_while_the_worker_is_busy_leave_no_update_pending_once_the_last_is_applied() {
    // A replaced waiting Update is dropped without ever being sent (FD U2, PD2):
    // its number must stop counting as pending.
    let mut page = Page::new();
    page.session.begin_update(&SettingsDraft::default());
    let first = page.pump();
    assert_eq!(first.len(), 1);
    assert_eq!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Started { number: 2 }
    );
    assert_eq!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Started { number: 3 }
    );
    assert!(page.pump().is_empty(), "the worker is busy");
    let answer = page.real_answer(first[0].id);
    let (received, _) = page.deliver(first[0].id, answer);
    assert_eq!(received.disposition, Disposition::Discarded);
    assert!(page.session.update_pending(), "the third is still to come");
    let third = page.pump();
    assert_eq!(third.len(), 1, "only the newest was ever sent");
    assert_eq!(page.answer(third[0].id), Applied::GridUpdated);
    assert!(
        !page.session.update_pending(),
        "no replaced Update may keep the session pending"
    );
    assert!(matches!(
        page.session.remove_row(3),
        RemoveOutcome::Removed { .. }
    ));
    assert_ne!(page.session.add_row("7"), AddOutcome::Wait);
}

#[test]
fn u5_a_latch_that_arrives_while_an_update_waits_leaves_no_update_pending() {
    let mut page = Page::new();
    page.session.begin_update(&SettingsDraft::default());
    let first = page.pump();
    assert_eq!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Started { number: 2 }
    );
    let (received, _) = page.deliver(first[0].id, BridgeAnswer::Trapped("boom".to_owned()));
    assert!(received.console_detail.is_some());
    assert!(page.session.is_latched());
    assert_eq!(page.session.gate().waiting(), None);
    assert!(
        !page.session.update_pending(),
        "the cleared waiting Update is not pending"
    );
    assert_ne!(
        page.session.add_row("41"),
        AddOutcome::Wait,
        "W5c: Add that needs no fetch still works on a latched bridge"
    );
}

#[test]
fn u5_the_selection_verdict_uses_every_tile_that_holds_the_position() {
    // Tile 1 (rows 1/2 to 1/6) lists the half-beat position for 2, 4 and 6; the
    // row fetch of 1/8 is a second tile that lists it for 8. Reading the first
    // tile alone would call 1/8 "checked, does not reach" and clear the selection.
    let mut page = Page::with_grid("2");
    assert_eq!(page.session.add_row("8"), AddOutcome::Added { fetch: true });
    let fetch = page.pump();
    assert_eq!(fetch.len(), 1);
    assert_eq!(fetch[0].kind, RequestKind::Row);
    page.answer(fetch[0].id);
    assert_eq!(page.session.rows(), [2, 3, 4, 5, 6, 8]);
    let viewport = page.session.viewport().expect("a view").clone();
    let key = page
        .session
        .tiles()
        .visible_ticks(2, &frames(12_000), &frames(12_001))
        .first()
        .map(|tick| tick.key().clone())
        .expect("the 1/2 tick at frame 12,000");
    // U6: the click selects the tick; each removal is an event it decides on.
    let mut navigation = Navigation::default();
    navigation.click_hit(
        &Hit::Tick {
            division: 2,
            tick: TickRef {
                coordinate: key,
                division: 2,
            },
        },
        &page.session,
        &viewport,
    );
    assert!(
        navigation.selection().is_some(),
        "the click selected the tick"
    );
    for _ in 0..5 {
        let first = page.session.rows()[0];
        assert!(matches!(
            page.session.remove_row(first),
            RemoveOutcome::Removed { .. }
        ));
        let change = navigation.on_event(
            &Event::RowsRemoved {
                division: first,
                remaining: page.session.rows(),
            },
            &page.session,
            &viewport,
        );
        assert!(
            !change.cleared,
            "1/8 reaches frame 12,000 in its own tile: the selection stays"
        );
    }
    assert_eq!(page.session.rows(), [8]);
    assert_eq!(
        navigation.evidence(&page.session),
        Some(Evidence::Reaches),
        "the engine's list for 1/8 says it reaches the position"
    );
    assert!(navigation.selection().is_some());
}

#[test]
fn u5_an_invalid_field_sends_nothing_and_leaves_the_grid_the_label_and_the_tiles_alone() {
    let mut page = Page::with_grid("2");
    let bad = typed(|draft| draft.bars_to_show = "0".to_owned());
    assert_eq!(page.session.begin_update(&bad), UpdateStart::Invalid);
    assert!(page.pump().is_empty(), "S4: nothing is sent");
    assert_eq!(page.session.epoch(), 1);
    assert!(!page.session.is_previous(), "no label for a field problem");
    assert_eq!(page.session.tiles().len(), 1);
    assert!(!page.session.update_pending());
    assert_eq!(
        page.last(),
        "Bars to show needs a whole number of 1 or more."
    );
    // With no grid yet: the timeline stays empty with no label.
    let mut fresh = Page::new();
    assert_eq!(fresh.session.begin_update(&bad), UpdateStart::Invalid);
    assert!(fresh.session.tiles().is_empty() && !fresh.session.is_previous());
    assert_eq!(fresh.session.epoch(), 0);
}

#[test]
fn u5_a_failed_update_keeps_the_grid_as_a_previous_result_and_shows_the_engines_words() {
    let mut page = Page::with_grid("2");
    let bad = typed(|draft| draft.tempo = "abc".to_owned());
    page.session.begin_update(&bad);
    let sent = page.pump();
    assert_eq!(
        page.last(),
        "Updating grid. The previous result stays shown."
    );
    // The engine's real answer for tempo "abc" (an invalid-field error), not the
    // malformed-request document that `fail` delivers: the test expects the
    // engine's own words with the code second.
    assert_eq!(page.answer(sent[0].id), Applied::UpdateFailed);
    assert!(page.session.is_previous(), "U4, T10");
    assert_eq!(page.session.epoch(), 1);
    assert_eq!(page.session.tiles().len(), 1, "the displayed grid stays");
    assert_eq!(
        page.count_lines_containing("(invalid-field)"),
        1,
        "the engine's words, code second"
    );
    // A first failure with no grid: no label, "Grid not computed".
    let mut fresh = Page::new();
    fresh.session.begin_update(&bad);
    let sent = fresh.pump();
    assert_eq!(fresh.fail(sent[0].id), Applied::UpdateFailed);
    assert!(!fresh.session.is_previous());
    assert!(fresh.lines().contains(&"Grid not computed".to_owned()));
}

#[test]
fn u5_a_later_successful_update_replaces_the_tiles_raises_the_epoch_and_clears_the_label() {
    let mut page = Page::with_grid("2");
    let bad = typed(|draft| draft.tempo = "abc".to_owned());
    page.session.begin_update(&bad);
    let sent = page.pump();
    page.fail(sent[0].id);
    assert!(page.session.is_previous());
    page.session
        .begin_update(&typed(|draft| draft.bars_to_show = "3".to_owned()));
    let sent = page.pump();
    assert_eq!(page.answer(sent[0].id), Applied::GridUpdated);
    assert_eq!(page.session.epoch(), 2);
    assert!(!page.session.is_previous());
    assert_eq!(page.session.tiles().len(), 1, "replaced, not added");
    assert_eq!(
        page.session.take_events(),
        [Event::SettingsApplied { changed: true }]
    );
}

#[test]
fn u5_an_update_supersedes_a_live_row_fetch_and_cancels_the_tentative_row() {
    // U2b.
    let mut page = Page::with_grid("2");
    assert_eq!(
        page.session.add_row("7"),
        AddOutcome::Added { fetch: true },
        "1/7 is eligible and in no tile"
    );
    let row_fetch = page.pump();
    assert_eq!(row_fetch[0].kind, RequestKind::Row);
    assert_eq!(page.session.row_list().tentative(), Some(7));
    page.session.begin_update(&SettingsDraft::default());
    assert!(
        page.session
            .gate()
            .in_worker()
            .is_some_and(|worker| worker.superseded),
        "the row fetch in the worker is superseded"
    );
    assert_eq!(page.session.row_list().tentative(), None);
    assert_eq!(page.session.row_list().committed(), FIVE);
    assert_eq!(page.session.rowset(), 2, "the Add and its rollback");
    assert!(
        page.lines()
            .contains(&"Row change cancelled by Update grid.".to_owned())
    );
    // Its answer arrives late and is discarded.
    let answer = page.real_answer(row_fetch[0].id);
    let (received, applied) = page.deliver(row_fetch[0].id, answer);
    assert_eq!(
        (received.disposition, applied),
        (Disposition::Discarded, None)
    );
    // The update goes out with the committed rows.
    let update = page.pump();
    assert_eq!(update[0].kind, RequestKind::Update);
    assert_eq!(window_of(&page, update[0].id), window(1, 2, &FIVE));
}

#[test]
fn u5_scenario_6_add_refusals_show_the_alert_and_change_nothing() {
    let mut page = Page::with_grid("2");
    for text in ["0", "-1", "1.5", "x", "1000001"] {
        assert!(
            matches!(page.session.add_row(text), AddOutcome::Refused(_)),
            "{text:?}"
        );
    }
    assert_eq!(
        page.session.add_row("6"),
        AddOutcome::Refused(timetravel_viewer_core::AddRefusal::Duplicate(6))
    );
    assert_eq!(page.last(), "Row 1/6 beat is already shown.");
    assert_eq!(
        page.session.messages().last().map(Message::kind),
        Some(MessageKind::Refusal)
    );
    assert_eq!(page.session.row_list().committed(), FIVE);
    assert_eq!(page.session.rowset(), 0);
    assert!(page.pump().is_empty());
}

#[test]
fn u5_before_the_first_grid_add_and_remove_only_change_the_list_for_the_next_update() {
    let mut page = Page::new();
    assert_eq!(
        page.session.add_row("7"),
        AddOutcome::Added { fetch: false }
    );
    assert_eq!(
        page.session.remove_row(3),
        RemoveOutcome::Removed {
            remaining: vec![2, 4, 5, 6, 7]
        }
    );
    assert!(page.pump().is_empty(), "no engine request");
    page.session.begin_update(&SettingsDraft::default());
    let sent = page.pump();
    assert_eq!(window_of(&page, sent[0].id), window(1, 2, &[2, 4, 5, 6, 7]));
}

#[test]
fn u5_scenario_27_add_and_remove_wait_while_an_update_or_a_row_fetch_is_pending() {
    // An update pending (no grid yet).
    let mut page = Page::new();
    page.session.begin_update(&SettingsDraft::default());
    assert_eq!(page.session.add_row("7"), AddOutcome::Wait);
    assert_eq!(page.session.remove_row(3), RemoveOutcome::Wait);
    assert_eq!(page.last(), "Please wait. The grid is still updating.");
    assert_eq!(page.session.row_list().committed(), FIVE);
    assert_eq!(
        page.session.rowset(),
        0,
        "nothing changed and nothing was queued"
    );
    // A tentative row (its row fetch in flight).
    let mut page = Page::with_grid("2");
    assert_eq!(page.session.add_row("7"), AddOutcome::Added { fetch: true });
    assert_eq!(page.session.add_row("8"), AddOutcome::Wait);
    assert_eq!(page.session.remove_row(3), RemoveOutcome::Wait);
    assert_eq!(page.last(), "Please wait. The grid is still updating.");
    assert_eq!(page.session.row_list().tentative(), Some(7));
}

/// The 1,000-bar grid with the view on bars 500 and 501 and its window fetch
/// (442 to 560) live in the worker: scenarios 26a, 26b, 16 and 17.
fn window_fetch_live() -> (Page, Outgoing) {
    let mut page = Page::with_grid("1000");
    page.show_bars(500, 2);
    let sent = page.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].kind, RequestKind::Window);
    assert_eq!(window_of(&page, sent[0].id), window(442, 119, &FIVE));
    assert!(
        page.lines()
            .contains(&"Loading ticks for bars 442 to 560 ...".to_owned()),
        "M4: the status while a window loads"
    );
    (page, sent[0].clone())
}

#[test]
fn u5_scenario_26a_an_add_that_needs_a_fetch_supersedes_the_live_window_and_takes_the_next_slot() {
    let (mut page, live) = window_fetch_live();
    assert_eq!(page.session.add_row("7"), AddOutcome::Added { fetch: true });
    assert_eq!(page.session.rowset(), 1);
    assert!(
        page.session
            .gate()
            .in_worker()
            .is_some_and(|worker| worker.superseded)
    );
    assert_eq!(page.last(), "Updating rows. The previous rows stay shown.");
    assert!(
        page.session
            .take_events()
            .contains(&Event::RowsAdded { division: 7 })
    );
    // The running call cannot be interrupted: it finishes and is discarded.
    assert!(page.pump().is_empty(), "the worker is still busy");
    let answer = page.real_answer(live.id);
    let (received, applied) = page.deliver(live.id, answer);
    assert_eq!(
        (received.disposition, applied),
        (Disposition::Discarded, None)
    );
    assert_eq!(
        page.session.tiles().len(),
        1,
        "the discarded result changes no tile"
    );
    // The row fetch goes out as soon as the call returned.
    let row = page.pump();
    assert_eq!(row.len(), 1);
    assert_eq!(row[0].kind, RequestKind::Row);
    assert_eq!(
        window_of(&page, row[0].id),
        window(457, 89, &[2, 3, 4, 5, 6, 7]),
        "500 - floor((89 - 2) / 2), 89 = floor(10,000 / 112)"
    );
    // While it is in flight Add and Remove wait.
    assert_eq!(page.session.add_row("8"), AddOutcome::Wait);
    assert_eq!(page.session.remove_row(3), RemoveOutcome::Wait);
    assert_eq!(page.answer(row[0].id), Applied::RowCommitted);
    assert_eq!(page.session.row_list().committed(), [2, 3, 4, 5, 6, 7]);
    assert_eq!(page.session.row_list().tentative(), None);
    assert!(page.pump().is_empty(), "the planner finds everything held");
}

#[test]
fn u5_scenario_26a_a_failed_row_fetch_drops_the_row_and_shows_the_failure_in_three_lines() {
    let (mut page, live) = window_fetch_live();
    page.session.add_row("7");
    let answer = page.real_answer(live.id);
    page.deliver(live.id, answer);
    let row = page.pump();
    let before = page.session.rowset();
    assert_eq!(page.fail(row[0].id), Applied::RowDropped);
    assert_eq!(page.session.row_list().committed(), FIVE);
    assert_eq!(page.session.row_list().tentative(), None);
    assert_eq!(
        page.session.rowset(),
        before + 1,
        "the rollback raises it again"
    );
    assert_eq!(
        page.count_lines_containing("Row change failed. The previous rows are still shown."),
        1
    );
    assert_eq!(page.count_lines_containing("Problem: "), 1);
    assert_eq!(page.count_lines_containing("Code: "), 1);
}

#[test]
fn u5_scenario_26b_a_remove_is_committed_at_once_and_supersedes_the_live_window() {
    let (mut page, live) = window_fetch_live();
    assert_eq!(
        page.session.remove_row(3),
        RemoveOutcome::Removed {
            remaining: vec![2, 4, 5, 6]
        }
    );
    assert_eq!(page.session.rowset(), 1);
    assert_eq!(page.last(), "Row 1/3 beat removed.");
    assert!(page.session.take_events().contains(&Event::RowsRemoved {
        division: 3,
        remaining: vec![2, 4, 5, 6]
    }));
    assert!(
        page.session
            .gate()
            .in_worker()
            .is_some_and(|worker| worker.superseded)
    );
    let answer = page.real_answer(live.id);
    let (received, _) = page.deliver(live.id, answer);
    assert_eq!(received.disposition, Disposition::Discarded);
    assert_eq!(page.session.tiles().len(), 1);
    // The planner reruns for the new row set.
    let next = page.pump();
    assert_eq!(next.len(), 1);
    assert_eq!(
        window_of(&page, next[0].id),
        window(432, 138, &[2, 4, 5, 6]),
        "138 = floor(10,000 / 72); 500 - floor((138 - 2) / 2)"
    );
}

#[test]
fn u5_scenario_26b_a_dense_row_is_committed_at_once_and_supersedes_the_live_window() {
    let (mut page, live) = window_fetch_live();
    // 1/40 steps 600 frames: 3.75 px, dense at this zoom.
    assert_eq!(
        page.session.add_row("40"),
        AddOutcome::Added { fetch: false }
    );
    assert_eq!(page.session.row_list().committed(), [2, 3, 4, 5, 6, 40]);
    assert_eq!(page.session.rowset(), 1);
    assert!(
        page.session
            .gate()
            .in_worker()
            .is_some_and(|worker| worker.superseded)
    );
    let answer = page.real_answer(live.id);
    assert_eq!(
        page.deliver(live.id, answer).0.disposition,
        Disposition::Discarded
    );
}

#[test]
fn u5_scenario_16_a_pan_is_applied_at_once_the_late_answer_is_kept_and_one_more_request_goes_for_the_latest_view()
 {
    let (mut page, live) = window_fetch_live();
    // The view moves twice while the engine call runs: coalesced into one wait.
    page.show_bars(700, 2);
    page.show_bars(900, 2);
    assert!(page.pump().is_empty(), "the worker is busy");
    assert_eq!(
        page.session.gate().waiting_kind(),
        Some(RequestKind::Window),
        "one waiting request, for the latest view"
    );
    let answer = page.real_answer(live.id);
    assert_eq!(page.deliver(live.id, answer).1, Some(Applied::TileStored));
    assert_eq!(
        page.session.tiles().len(),
        2,
        "kept although the view moved on"
    );
    let next = page.pump();
    assert_eq!(next.len(), 1);
    assert_eq!(
        window_of(&page, next[0].id),
        window(842, 119, &FIVE),
        "bars 900 and 901 only"
    );
}

#[test]
fn u5_r2_the_updating_rows_line_ends_when_the_row_is_committed() {
    let mut page = Page::with_grid("2");
    assert_eq!(page.session.add_row("7"), AddOutcome::Added { fetch: true });
    assert_eq!(
        page.session.line().map(Message::line).as_deref(),
        Some("Updating rows. The previous rows stay shown.")
    );
    let sent = page.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(page.answer(sent[0].id), Applied::RowCommitted);
    assert!(
        page.session.line().is_none(),
        "the status no longer says the rows are updating"
    );
}

#[test]
fn u5_m4_the_loading_line_ends_when_its_window_arrives_and_a_newer_line_stays() {
    let (mut page, live) = window_fetch_live();
    assert_eq!(
        page.session.line().map(Message::line).as_deref(),
        Some("Loading ticks for bars 442 to 560 ...")
    );
    assert_eq!(page.answer(live.id), Applied::TileStored);
    assert!(
        page.session.line().is_none(),
        "the status area is emptied once the window it named is held"
    );
    assert!(
        page.session
            .messages()
            .last()
            .is_some_and(Message::is_clearing),
        "the one list says so, with no text to announce"
    );
    // A window that arrives after a newer one began loading leaves the newer line.
    let (mut page, live) = window_fetch_live();
    page.show_bars(900, 2);
    let answer = page.real_answer(live.id);
    page.deliver(live.id, answer);
    let next = page.pump();
    assert_eq!(next.len(), 1);
    assert_eq!(
        page.session.line().map(Message::line).as_deref(),
        Some("Loading ticks for bars 842 to 960 ..."),
        "the newer window's line shows while it loads"
    );
}

#[test]
fn u5_scenarios_17_and_29_a_failed_window_is_shown_once_is_not_retried_and_its_bars_say_so() {
    let (mut page, live) = window_fetch_live();
    assert_eq!(page.fail(live.id), Applied::FetchFailed);
    assert!(page.session.memory().is_failed(&window(442, 119, &FIVE)));
    assert_eq!(
        page.count_lines_containing("Ticks could not be loaded. The ticks already shown stay."),
        1
    );
    assert_eq!(page.count_lines_containing("Problem: "), 1);
    assert_eq!(page.count_lines_containing("Code: "), 1);
    assert_eq!(
        page.session.tiles().len(),
        1,
        "the tiles already shown stay"
    );
    // The bars it would have covered show load failed.
    let plan = page.session.plan();
    let row = plan.row(2).expect("row 1/2");
    assert_eq!(row.segments.len(), 1);
    assert_eq!(
        row.segments[0].state,
        timetravel_viewer_core::RowState::LoadFailed
    );
    // Several pointer moves that leave the wanted request unchanged send nothing.
    for nudge in 1..=5_i128 {
        let view = page.session.viewport_mut().expect("a view");
        view.set_view(frames(499 * 96_000 + nudge), frames(192_000 - 2 * nudge));
        page.session.view_changed();
        assert!(page.pump().is_empty(), "nudge {nudge}");
    }
    // A different window is sent normally.
    page.show_bars(700, 2);
    let next = page.pump();
    assert_eq!(window_of(&page, next[0].id), window(642, 119, &FIVE));
    assert_eq!(
        page.count_lines_containing("Ticks could not be loaded. The ticks already shown stay."),
        1,
        "still once"
    );
}

#[test]
fn u5_a_trap_in_a_superseded_call_still_latches_and_clears_the_waiting_slot() {
    // W5c, PD3, SC9: the latch is a fact about the bridge, not about the request.
    let (mut page, live) = window_fetch_live();
    assert_eq!(
        page.session.add_row("40"),
        AddOutcome::Added { fetch: false }
    );
    page.show_bars(600, 2);
    assert_eq!(
        page.session.gate().waiting_kind(),
        Some(RequestKind::Window)
    );
    let rowset = page.session.rowset();
    let (received, applied) = page.deliver(live.id, BridgeAnswer::Trapped("boom".to_owned()));
    assert_eq!(
        (received.disposition, applied),
        (Disposition::Discarded, None)
    );
    assert!(
        received
            .console_detail
            .is_some_and(|detail| detail.contains("boom")),
        "one console line for the latch"
    );
    assert!(page.session.is_latched());
    assert!(
        page.pump().is_empty(),
        "the waiting request is cleared and never sent"
    );
    assert_eq!(page.session.gate().waiting(), None);
    // Latched wording, shown for a later Update; nothing is sent.
    assert_eq!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Latched
    );
    assert_eq!(
        page.last(),
        "The engine failed. Reload the page to try again. (internal-failure)"
    );
    // An Add that needs a fetch is refused at once and creates no tentative row.
    assert_eq!(page.session.add_row("7"), AddOutcome::Latched);
    assert_eq!(page.session.row_list().tentative(), None);
    assert_eq!(page.session.rowset(), rowset);
    // Add and Remove that need no fetch still work.
    assert_eq!(
        page.session.add_row("41"),
        AddOutcome::Added { fetch: false }
    );
    assert!(matches!(
        page.session.remove_row(2),
        RemoveOutcome::Removed { .. }
    ));
}

#[test]
fn u5_a_trap_or_a_failed_start_in_a_live_update_latches_with_the_matching_words() {
    for (answer, wording) in [
        (
            BridgeAnswer::Trapped("unreachable executed".to_owned()),
            "The engine failed. Reload the page to try again. (internal-failure)",
        ),
        (
            BridgeAnswer::StartFailed("no such module".to_owned()),
            "The engine could not start in the browser. Reload the page to try again. (internal-failure)",
        ),
    ] {
        let mut page = Page::new();
        page.session.begin_update(&SettingsDraft::default());
        let sent = page.pump();
        let (received, _) = page.deliver(sent[0].id, answer);
        assert!(received.console_detail.is_some());
        assert!(page.session.is_latched());
        assert_eq!(page.last(), wording);
        assert_eq!(
            page.session.begin_update(&SettingsDraft::default()),
            UpdateStart::Latched
        );
        assert!(page.pump().is_empty());
    }
}

#[test]
fn u5_the_handling_set_stops_a_duplicate_request_and_the_checks_run_again_at_apply_time() {
    // Received, not yet applied: the same window is not asked for again.
    let (mut page, live) = window_fetch_live();
    let answer = page.real_answer(live.id);
    let received = page.session.receive(live.id, answer);
    assert_eq!(received.disposition, Disposition::Live);
    assert!(page.session.memory().is_handling(&window(442, 119, &FIVE)));
    page.session.view_changed();
    assert!(page.pump().is_empty(), "held-pending: no duplicate request");
    assert_eq!(page.session.apply(live.id), Applied::TileStored);
    assert!(!page.session.memory().is_handling(&window(442, 119, &FIVE)));
    assert_eq!(page.session.tiles().len(), 2);
}

#[test]
fn u5_a_result_that_became_stale_between_receipt_and_apply_is_discarded_at_apply_time() {
    // A row change in the gap (W6).
    let (mut page, live) = window_fetch_live();
    let answer = page.real_answer(live.id);
    assert_eq!(
        page.session.receive(live.id, answer).disposition,
        Disposition::Live
    );
    page.session.remove_row(3);
    assert_eq!(page.session.apply(live.id), Applied::Discarded);
    assert_eq!(page.session.tiles().len(), 1);
    assert!(!page.session.memory().is_handling(&window(442, 119, &FIVE)));
    // An Update in the gap.
    let (mut page, live) = window_fetch_live();
    let answer = page.real_answer(live.id);
    page.session.receive(live.id, answer);
    page.session.begin_update(&SettingsDraft::default());
    assert_eq!(page.session.apply(live.id), Applied::Discarded);
    assert_eq!(page.session.tiles().len(), 1);
}

#[test]
fn u5_too_large_fails_one_update_without_latching_and_keeps_the_previous_grid() {
    let mut page = Page::with_grid("2");
    page.session
        .begin_update(&typed(|draft| draft.tempo = "121".to_owned()));
    let sent = page.pump();
    let (received, applied) =
        page.deliver(sent[0].id, BridgeAnswer::TooLarge("8388609".to_owned()));
    assert_eq!(received.disposition, Disposition::Live);
    assert_eq!(received.console_detail, None, "not a bridge failure");
    assert_eq!(applied, Some(Applied::UpdateFailed));
    assert!(!page.session.is_latched());
    assert!(page.session.is_previous());
    assert_eq!(page.session.tiles().len(), 1);
    assert_eq!(
        page.last(),
        "The engine failed. Try again. (internal-failure)"
    );
    // The bridge is usable.
    assert_eq!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Started { number: 3 }
    );
}

#[test]
fn u5_too_large_fails_one_window_without_latching_and_the_key_is_not_retried() {
    let (mut page, live) = window_fetch_live();
    let (received, applied) = page.deliver(live.id, BridgeAnswer::TooLarge("8388609".to_owned()));
    assert_eq!(
        (received.disposition, applied),
        (Disposition::Live, Some(Applied::FetchFailed))
    );
    assert!(!page.session.is_latched());
    assert!(page.session.memory().is_failed(&window(442, 119, &FIVE)));
    assert_eq!(
        page.count_lines_containing("Ticks could not be loaded. The ticks already shown stay."),
        1
    );
    page.session.view_changed();
    assert!(page.pump().is_empty(), "not retried");
    assert!(matches!(
        page.session.begin_update(&SettingsDraft::default()),
        UpdateStart::Started { .. }
    ));
}

// ---- membership: scenarios 8 to 8e and 12 -------------------------------------------

#[test]
fn u5_scenario_8_the_pinned_tile_gives_the_memberships_and_a_removal_keeps_those_that_remain() {
    let mut page = Page::with_grid("2");
    let tick = page.select(2, 12_000);
    let sent = page.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(window_of(&page, sent[0].id), pin_request(4, 1, &FIVE));
    assert_eq!(page.answer(sent[0].id), Applied::TileStored);
    assert!(page.session.tiles().pinned().is_some());
    assert!(
        page.session
            .take_events()
            .contains(&Event::MembershipChanged { rowset: 0 })
    );
    use MembershipState::{DoesNotReach, Reaches, Unverified};
    let states: Vec<_> = FIVE.iter().map(|&d| page.state(&tick, d)).collect();
    assert_eq!(
        states,
        [Reaches, DoesNotReach, Reaches, DoesNotReach, Reaches]
    );
    // Remove 1/4: U5 reports it with the remaining rows; 2 and 6 still reach.
    assert_eq!(
        page.session.remove_row(4),
        RemoveOutcome::Removed {
            remaining: vec![2, 3, 5, 6]
        }
    );
    assert!(page.session.take_events().contains(&Event::RowsRemoved {
        division: 4,
        remaining: vec![2, 3, 5, 6]
    }));
    assert_eq!(
        page.state(&tick, 4),
        Unverified,
        "a removed row's status is dropped"
    );
    assert!(page.session.members().any_reaches(&[2, 3, 5, 6]));
    assert!(
        page.pump().is_empty(),
        "the pinned tile holds every remaining row"
    );
    // Remove 2 and 6 too: every remaining row does not reach, so U6 clears it.
    page.session.remove_row(2);
    page.session.remove_row(6);
    assert!(!page.session.members().any_reaches(&[3, 5]));
    assert!(page.session.members().unverified_rows(&[3, 5]).is_empty());
}

#[test]
fn u5_scenario_8c_a_row_too_big_for_any_query_is_unverified_for_good() {
    let mut page = Page::new();
    assert_eq!(
        page.session.add_row("24000"),
        AddOutcome::Added { fetch: false }
    );
    page.session.begin_update(&SettingsDraft::default());
    let sent = page.pump();
    assert_eq!(
        window_of(&page, sent[0].id),
        window(1, 2, &FIVE),
        "24,000 is left out"
    );
    page.answer(sent[0].id);
    let tick = page.select(2, 12_000);
    let pin = page.pump();
    page.answer(pin[0].id);
    for division in [2, 4, 6] {
        page.session.remove_row(division);
    }
    assert!(
        page.pump().is_empty(),
        "no query: 4 + 4 x 24,000 is over the budget"
    );
    assert_eq!(page.state(&tick, 24_000), MembershipState::Unverified);
    assert!(!page.session.members().any_reaches(&[3, 5, 24_000]));
    assert_eq!(
        page.session.members().unverified_rows(&[3, 5, 24_000]),
        [24_000]
    );
}

/// Rows 2 to 6 and 2,496 (alone 9,988, with 1/3 and 1/5 over the budget): the
/// tick at frame 12,000 is selected and its pinned tile loaded; then 1/2, 1/4
/// and 1/6, which reach it, are removed. Only the 2,496 row can decide.
fn selection_decided_by_one_row() -> (Page, TickRef) {
    let mut page = Page::new();
    assert_eq!(
        page.session.add_row("2496"),
        AddOutcome::Added { fetch: false }
    );
    page.session.begin_update(&SettingsDraft::default());
    let sent = page.pump();
    page.answer(sent[0].id);
    let tick = page.select(2, 12_000);
    let pin = page.pump();
    assert_eq!(window_of(&page, pin[0].id), window(1, 1, &FIVE));
    page.answer(pin[0].id);
    for division in [2, 4, 6] {
        page.session.remove_row(division);
    }
    page.session.take_events();
    (page, tick)
}

#[test]
fn u5_scenario_8b_a_row_that_fits_alone_gets_a_one_row_membership_query() {
    let (mut page, tick) = selection_decided_by_one_row();
    let query = page.pump();
    assert_eq!(query.len(), 1);
    assert_eq!(query[0].kind, RequestKind::Member);
    assert_eq!(window_of(&page, query[0].id), window(1, 1, &[2_496]));
    assert_eq!(
        page.state(&tick, 2_496),
        MembershipState::Unverified,
        "before the answer"
    );
    assert!(!page.session.members().any_reaches(&[3, 5, 2_496]));
    // The answer lists frame 12,000 for it (12,000 / 24,000 x 2,496 = 1,248).
    assert_eq!(page.answer(query[0].id), Applied::MemberResolved);
    assert_eq!(page.state(&tick, 2_496), MembershipState::Reaches);
    assert!(page.session.members().any_reaches(&[3, 5, 2_496]));
    let rowset = page.session.rowset();
    assert!(
        page.session
            .take_events()
            .contains(&Event::MembershipChanged { rowset })
    );
    assert!(page.pump().is_empty());
}

#[test]
fn u5_scenario_8d_a_failed_query_leaves_the_row_unverified_shows_the_failure_once_and_is_not_resent()
 {
    let (mut page, tick) = selection_decided_by_one_row();
    let query = page.pump();
    assert_eq!(page.fail(query[0].id), Applied::MemberFailed);
    assert_eq!(page.state(&tick, 2_496), MembershipState::Unverified);
    assert!(page.session.memory().is_failed(&window(1, 1, &[2_496])));
    assert_eq!(page.count_lines_containing("Problem: "), 1);
    assert_eq!(page.count_lines_containing("Code: "), 1);
    page.session.view_changed();
    assert!(
        page.pump().is_empty(),
        "the same query is not sent again (W5b)"
    );
    assert_eq!(
        page.session.members().unverified_rows(&[3, 5, 2_496]),
        [2_496]
    );
    assert!(!page.session.is_latched());
}

#[test]
fn u5_scenario_8e_a_row_change_supersedes_a_running_query_and_its_answer_is_discarded() {
    let (mut page, tick) = selection_decided_by_one_row();
    let query = page.pump();
    let before = page.session.rowset();
    // A Remove does not wait for a membership query; it supersedes it.
    assert_eq!(
        page.session.remove_row(3),
        RemoveOutcome::Removed {
            remaining: vec![5, 2_496]
        }
    );
    assert_eq!(page.session.rowset(), before + 1);
    assert!(
        page.session
            .gate()
            .in_worker()
            .is_some_and(|worker| worker.superseded)
    );
    page.session.take_events();
    // The old query answers "reaches": discarded, it neither confirms nor clears.
    let answer = page.real_answer(query[0].id);
    let (received, applied) = page.deliver(query[0].id, answer);
    assert_eq!(
        (received.disposition, applied),
        (Disposition::Discarded, None)
    );
    assert_eq!(page.state(&tick, 2_496), MembershipState::Unverified);
    assert!(
        !page
            .session
            .take_events()
            .iter()
            .any(|event| matches!(event, Event::MembershipChanged { .. })),
        "U6 hears nothing from a discarded answer"
    );
    // Statuses held for rows still in the list stay valid; the removed row's is gone.
    assert_eq!(page.state(&tick, 5), MembershipState::DoesNotReach);
    assert_eq!(page.state(&tick, 3), MembershipState::Unverified);
    // The query is sent again under the new row set and then resolves.
    let again = page.pump();
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].kind, RequestKind::Member);
    assert_eq!(page.answer(again[0].id), Applied::MemberResolved);
    assert_eq!(page.state(&tick, 2_496), MembershipState::Reaches);
    let rowset = page.session.rowset();
    assert!(
        page.session
            .take_events()
            .contains(&Event::MembershipChanged { rowset })
    );
}

#[test]
fn u5_scenarios_12_and_21_evicting_the_tile_that_held_the_selected_tick_changes_nothing_for_u6() {
    // 1,000 bars, five rows: every window is 119 bars (about 10,000 positions).
    let mut page = Page::with_grid("1000");
    page.show_bars(500, 2);
    let sent = page.pump();
    page.answer(sent[0].id);
    assert!(
        page.session
            .tiles()
            .keys()
            .contains(&window(442, 119, &FIVE))
    );
    // Select a tick in bar 500 (1/2 row, frame 499 x 96,000 + 12,000).
    let tick = page.select(2, 499 * 96_000 + 12_000);
    let pin = page.pump();
    assert_eq!(window_of(&page, pin[0].id), pin_request(4, 500, &FIVE));
    page.answer(pin[0].id);
    page.session.take_events();
    let messages_before = page.session.messages().len();
    // Eight more windows: the ninth and tenth tiles evict the first two, the
    // second of which is the one that held bar 500.
    for first in [600, 700, 800, 900, 200, 300, 400, 125] {
        page.show_bars(first, 2);
        let sent = page.pump();
        assert_eq!(sent.len(), 1, "bars {first}");
        assert_eq!(page.answer(sent[0].id), Applied::TileStored, "bars {first}");
    }
    assert_eq!(page.session.tiles().len(), 8);
    assert!(
        !page
            .session
            .tiles()
            .keys()
            .contains(&window(442, 119, &FIVE)),
        "evicted"
    );
    assert_eq!(
        page.session.tiles().pinned().map(|tile| tile.key().clone()),
        Some(window(500, 1, &FIVE)),
        "the pinned tile stays"
    );
    assert!(
        page.session.take_events().is_empty(),
        "no event for a tile load or an eviction"
    );
    assert_eq!(
        page.state(&tick, 2),
        MembershipState::Reaches,
        "the selection's evidence is kept"
    );
    let new_lines: Vec<_> = page.lines().split_off(messages_before);
    assert!(
        !new_lines
            .iter()
            .any(|line| line.contains("too much is open")),
        "the status says nothing about an eviction: {new_lines:?}"
    );
}

// ======================================================================================
// Bolt 6: the two read-only accessors the navigation and the measurement build read
// (PD "How the injection reaches the lifecycle"; scenarios 14, 52). Written before the
// behaviour: against the stubs these fail.
// ======================================================================================

#[test]
fn u6_a_plain_window_request_is_the_only_one_that_is_plain() {
    // The planner's window is plain; the pinned selection tile's fetch is also of
    // kind Window and is not; neither is an Update, a row fetch or a membership
    // query.
    let (mut page, live) = window_fetch_live();
    assert_eq!(live.kind, RequestKind::Window);
    assert!(live.is_plain_window(), "the planner's window fetch");
    page.answer(live.id);

    let mut pinned = Page::with_grid("2");
    pinned.select(2, 12_000);
    let pin = pinned.pump();
    assert_eq!(pin[0].kind, RequestKind::Window);
    assert!(
        !pin[0].is_plain_window(),
        "the pin fetch is a Window kind but not plain"
    );

    let mut update = Page::new();
    update.session.begin_update(&SettingsDraft::default());
    let sent = update.pump();
    assert_eq!(sent[0].kind, RequestKind::Update);
    assert!(!sent[0].is_plain_window());

    let mut row = Page::with_grid("2");
    assert_eq!(row.session.add_row("8"), AddOutcome::Added { fetch: true });
    let fetch = row.pump();
    assert_eq!(fetch[0].kind, RequestKind::Row);
    assert!(!fetch[0].is_plain_window());

    let (mut member, _) = selection_decided_by_one_row();
    let query = member.pump();
    assert_eq!(query[0].kind, RequestKind::Member);
    assert!(!query[0].is_plain_window());
}

#[test]
fn u6_the_ids_received_and_not_yet_applied_are_readable_between_receipt_and_apply() {
    let (mut page, live) = window_fetch_live();
    assert!(
        page.session.received_unapplied().is_empty(),
        "in the worker, not received"
    );
    let answer = page.real_answer(live.id);
    let received = page.session.receive(live.id, answer);
    assert_eq!(received.disposition, Disposition::Live);
    assert_eq!(page.session.received_unapplied(), [live.id]);
    // Parsing is a separate task: the answer is still held, so still listed.
    assert!(page.session.parse(live.id));
    assert_eq!(page.session.received_unapplied(), [live.id]);
    assert_eq!(page.session.apply(live.id), Applied::TileStored);
    assert!(page.session.received_unapplied().is_empty(), "applied");
}

#[test]
fn u6_a_superseded_answer_is_never_listed_as_received() {
    let (mut page, live) = window_fetch_live();
    page.session.begin_update(&SettingsDraft::default());
    let answer = page.real_answer(live.id);
    let received = page.session.receive(live.id, answer);
    assert_eq!(received.disposition, Disposition::Discarded);
    assert!(page.session.received_unapplied().is_empty());
}
