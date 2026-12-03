//! Shared helpers for the recorded-mode tests of the core (Bolt 8, U7): a rig in
//! recorded mode that delivers `RecordedAnswer`s the way the page's
//! `call_recorded` will, with the real engine's answer standing in for a stored
//! fixture (a fixture holds exactly the engine's answer, FS L3).
#![allow(dead_code)]

use timetravel_viewer_core::{
    AddOutcome, Applied, BridgeAnswer, Disposition, Message, Received, RecordedAnswer, RequestKind,
    SettingsDraft, UpdateStart, ViewerState,
};

use crate::common::rig::{FIVE, Rig};
use crate::common::{error_document, window};

/// Where the walkthrough's fixtures are named in the tests.
pub const FIRST: &str = "range-1000-first-window";
pub const AROUND_500: &str = "range-1000-around-bar-500";
pub const PIN_BAR_1: &str = "pin-bar-1-divisions-2-6";

/// Views (the first of two bars) far from the first window and from bars 500
/// and 501, each of which asks for a window of its own, so that eight of them
/// after the first window and the window around bar 500 evict both.
pub const FAR_BARS: [u64; 8] = [190, 320, 400, 640, 760, 880, 990, 260];

// The recorded wording of FS X1 to X4 and M5, character by character as the
// spec gives it (X5: a test compares each; the code may not reword them).
pub const UPDATE_MISS: &str = "No recorded response matches these settings. Recorded mode is still on; nothing was computed live. Choose settings that match a recording, or ask a developer.";
pub const UPDATE_MISS_ANNOUNCED: &str = "No recorded response matches these settings.";
pub const WINDOW_MISS_442_560: &str = "No recorded response covers bars 442 to 560. The ticks already shown stay. Recorded mode is still on; nothing was computed live.";
pub const WINDOW_LOAD_FAILED: &str = "No recorded response for these bars.";
pub const ROW_MISS: &str = "No recorded response covers this row change. The previous rows are still shown. Recorded mode is still on; nothing was computed live.";
pub const CHECK_MISS: &str =
    "No recorded response covers this check. Recorded mode is still on; nothing was computed live.";

/// A fixture's answer: the engine's own answer to the held request, with the
/// fixture's name beside it.
pub fn hit(rig: &Rig, id: u64, name: &str) -> RecordedAnswer {
    RecordedAnswer {
        answer: rig.real_answer(id),
        source: Some(name.to_owned()),
    }
}

/// No fixture matches the held request: the answer carries its exact text.
pub fn miss(rig: &Rig, id: u64) -> RecordedAnswer {
    RecordedAnswer {
        answer: BridgeAnswer::NoRecording(rig.text_of(id)),
        source: None,
    }
}

/// A fixture that holds an error outcome (no committed fixture does; a set built
/// in the test does, FS L3): the engine's own error document, with a name.
pub fn error_hit(name: &str) -> RecordedAnswer {
    RecordedAnswer {
        answer: BridgeAnswer::Document(error_document()),
        source: Some(name.to_owned()),
    }
}

/// Delivers a recorded answer: received, then applied when it is live.
pub fn deliver(rig: &mut Rig, id: u64, answer: RecordedAnswer) -> (Received, Option<Applied>) {
    let received = rig.session.receive_recorded(id, answer);
    let applied = (received.disposition == Disposition::Live).then(|| rig.session.apply(id));
    rig.held.retain(|outgoing| outgoing.id != id);
    (received, applied)
}

/// A hit on the held request, applied: panics unless the answer was live.
pub fn answer_hit(rig: &mut Rig, id: u64, name: &str) -> Applied {
    let answer = hit(rig, id, name);
    deliver(rig, id, answer).1.expect("a live answer")
}

/// A miss on the held request, applied: panics unless the answer was live.
pub fn answer_miss(rig: &mut Rig, id: u64) -> Applied {
    let answer = miss(rig, id);
    deliver(rig, id, answer).1.expect("a live answer")
}

/// A session in recorded mode with no grid.
pub fn recorded_rig() -> Rig {
    let mut rig = Rig::new();
    rig.session.set_recorded(true);
    rig
}

/// Recorded mode with the default settings but `bars` bars, answered by a hit on
/// `name` and applied; the events are drained.
pub fn recorded_grid(bars: &str, name: &str) -> Rig {
    let mut rig = recorded_rig();
    let mut draft = SettingsDraft::default();
    draft.bars_to_show = bars.to_owned();
    assert_eq!(
        rig.session.begin_update(&draft),
        UpdateStart::Started { number: 1 }
    );
    let sent = rig.pump();
    assert_eq!(sent.len(), 1, "the first window goes out");
    assert_eq!(answer_hit(&mut rig, sent[0].id, name), Applied::GridUpdated);
    rig.session.take_events();
    rig
}

/// The settings of the default grid with another number of bars.
pub fn draft_with_bars(bars: &str) -> SettingsDraft {
    let mut draft = SettingsDraft::default();
    draft.bars_to_show = bars.to_owned();
    draft
}

/// The recorded 1,000-bar grid with the view on bars 500 and 501 and its window
/// request (bars 442 to 560) in the worker: the rig and the request's id.
pub fn window_fetch_live() -> (Rig, u64) {
    let mut rig = recorded_grid("1000", FIRST);
    rig.show_bars(500, 2);
    let sent = rig.pump();
    assert_eq!(sent.len(), 1);
    assert_eq!(rig.window_of(sent[0].id), window(442, 119, &FIVE));
    let id = sent[0].id;
    (rig, id)
}

/// Rows 2 to 6 and 2,496 with the tick at frame 12,000 selected and its pinned
/// tile **held** (a recorded hit), so that the query for the 2,496 row is asked
/// (scenario 10b): the rig and the query's id, the query in the worker.
pub fn membership_query_in_the_worker() -> (Rig, u64) {
    let mut rig = recorded_rig();
    assert_eq!(
        rig.session.add_row("2496"),
        AddOutcome::Added { fetch: false }
    );
    rig.session.begin_update(&SettingsDraft::default());
    let sent = rig.pump();
    assert_eq!(
        answer_hit(&mut rig, sent[0].id, "two-bar-divisions-2-6"),
        Applied::GridUpdated
    );
    rig.select(2, 12_000);
    let pin = rig.pump();
    assert_eq!(rig.window_of(pin[0].id), window(1, 1, &FIVE));
    assert_eq!(
        answer_hit(&mut rig, pin[0].id, PIN_BAR_1),
        Applied::TileStored
    );
    let query = rig.pump();
    assert_eq!(
        query.len(),
        1,
        "the pinned tile is held, so the query is asked"
    );
    assert_eq!(query[0].kind, RequestKind::Member);
    let id = query[0].id;
    (rig, id)
}

/// The lines the one message list gained since it had `before` entries.
pub fn lines_since(rig: &Rig, before: usize) -> Vec<String> {
    rig.session
        .messages()
        .iter()
        .skip(before)
        .map(Message::line)
        .collect()
}

/// The alert lines the one message list gained since it had `before` entries.
pub fn alerts_since(rig: &Rig, before: usize) -> Vec<String> {
    rig.session
        .messages()
        .iter()
        .skip(before)
        .filter(|message| message.is_alert())
        .map(Message::line)
        .collect()
}

/// How many entries the one message list holds now.
pub fn mark(rig: &Rig) -> usize {
    rig.session.messages().len()
}

/// Whether any line of the list says the engine failed or a live failure
/// happened: a miss never does (FS X, "no engine-failure marks").
pub fn has_engine_failure_wording(rig: &Rig) -> bool {
    rig.lines().iter().any(|line| {
        line.contains("The engine failed")
            || line.contains("Problem:")
            || line.contains("Code:")
            || line.contains("Ticks could not be loaded")
            || line.contains("Row change failed")
    })
}

// ---- the whole viewer, for the selection and inspector tests -----------------

/// Delivers a recorded answer to the whole viewer: received, then parsed and
/// applied when it is live.
pub fn viewer_deliver(viewer: &mut ViewerState, id: u64, answer: RecordedAnswer) -> Received {
    let received = viewer.answer_received_recorded(id, answer);
    if received.disposition == Disposition::Live {
        viewer.answer_parsed(id);
        viewer.answer_applied(id);
    }
    received
}

/// The engine's own answer to a request text, with a fixture's name.
pub fn engine_hit(request_text: &str, name: &str) -> RecordedAnswer {
    RecordedAnswer {
        answer: BridgeAnswer::Document(timetravel_bridge::handle_request(request_text)),
        source: Some(name.to_owned()),
    }
}

/// A miss for a request text.
pub fn text_miss(request_text: &str) -> RecordedAnswer {
    RecordedAnswer {
        answer: BridgeAnswer::NoRecording(request_text.to_owned()),
        source: None,
    }
}
