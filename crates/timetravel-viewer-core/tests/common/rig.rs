//! A session driver for the read-model tests of Bolt 6: it drives a
//! `GridSession` as the page does, holding every request the gate hands to the
//! worker until the test delivers its answer (a call that cannot be
//! interrupted, its result arriving late). The engine is the real one through
//! the bridge's text entry; a failure is the engine's own error document.
#![allow(dead_code)]

use timetravel_contract::decode_request;
use timetravel_viewer_core::{
    AddOutcome, Applied, BridgeAnswer, Disposition, GridSession, Message, Outgoing, Received,
    SettingsDraft, TickRef, UpdateStart, WindowRequest,
};

use super::{error_document, frames, window};

/// The five default rows.
pub const FIVE: [u64; 5] = [2, 3, 4, 5, 6];

/// A session and the requests held in the worker.
pub struct Rig {
    pub session: GridSession,
    pub held: Vec<Outgoing>,
}

impl Rig {
    /// A session with no grid.
    pub fn new() -> Self {
        Self {
            session: GridSession::new(),
            held: Vec::new(),
        }
    }

    /// An Update grid with the defaults but `bars` bars, answered and applied;
    /// the events of the update are drained.
    pub fn with_grid(bars: &str) -> Self {
        let mut rig = Self::new();
        let mut draft = SettingsDraft::default();
        draft.bars_to_show = bars.to_owned();
        assert_eq!(
            rig.session.begin_update(&draft),
            UpdateStart::Started { number: 1 }
        );
        let sent = rig.pump();
        assert_eq!(sent.len(), 1, "the first window goes out");
        assert_eq!(rig.answer(sent[0].id), Applied::GridUpdated);
        rig.session.take_events();
        rig
    }

    /// Takes what the gate hands to the worker (at most one request).
    pub fn pump(&mut self) -> Vec<Outgoing> {
        let mut sent = Vec::new();
        while let Some(outgoing) = self.session.next_outgoing() {
            self.held.push(outgoing.clone());
            sent.push(outgoing);
        }
        sent
    }

    /// The text of a request held in the worker.
    pub fn text_of(&self, id: u64) -> String {
        self.held
            .iter()
            .find(|outgoing| outgoing.id == id)
            .unwrap_or_else(|| panic!("request {id} is not in the worker"))
            .text
            .clone()
    }

    /// The window a held request asks for.
    pub fn window_of(&self, id: u64) -> WindowRequest {
        let request = decode_request(self.text_of(id).as_bytes()).expect("a request");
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

    /// The real engine's answer to a held request.
    pub fn real_answer(&self, id: u64) -> BridgeAnswer {
        BridgeAnswer::Document(timetravel_bridge::handle_request(&self.text_of(id)))
    }

    /// The worker answered: receipt only (the answer is held until applied).
    pub fn receive(&mut self, id: u64, answer: BridgeAnswer) -> Received {
        self.session.receive(id, answer)
    }

    /// Applies a received live answer.
    pub fn apply(&mut self, id: u64) -> Applied {
        let applied = self.session.apply(id);
        self.held.retain(|outgoing| outgoing.id != id);
        applied
    }

    /// Delivers an answer: received, then applied when it is live.
    pub fn deliver(&mut self, id: u64, answer: BridgeAnswer) -> (Received, Option<Applied>) {
        let received = self.session.receive(id, answer);
        let applied = (received.disposition == Disposition::Live).then(|| self.session.apply(id));
        self.held.retain(|outgoing| outgoing.id != id);
        (received, applied)
    }

    /// Delivers the real engine's answer to a live request and applies it.
    pub fn answer(&mut self, id: u64) -> Applied {
        let answer = self.real_answer(id);
        self.deliver(id, answer).1.expect("a live answer")
    }

    /// Delivers an engine error as the answer.
    pub fn fail(&mut self, id: u64) -> Applied {
        self.deliver(id, BridgeAnswer::Document(error_document()))
            .1
            .expect("a live answer")
    }

    /// Changes the view to whole bars `first` to `first + count - 1` (start bar
    /// 1, 96,000 frames a bar) **without** running the planner: the page's
    /// reveal changes the view and the planner looks at the next frame.
    pub fn set_bars_without_planner(&mut self, first: u64, count: u64) {
        let view = self.session.viewport_mut().expect("a view");
        view.set_view(
            frames(i128::from(first - 1) * 96_000),
            frames(i128::from(count) * 96_000),
        );
    }

    /// The view shows whole bars `first` to `first + count - 1`, and the
    /// planner runs.
    pub fn show_bars(&mut self, first: u64, count: u64) {
        self.set_bars_without_planner(first, count);
        self.session.view_changed();
    }

    /// The tick of a row at an exact frame, selected (pinned).
    pub fn select(&mut self, division: u64, frame: i128) -> TickRef {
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

    /// Every message line, oldest first.
    pub fn lines(&self) -> Vec<String> {
        self.session.messages().iter().map(Message::line).collect()
    }

    /// How many message lines contain a text.
    pub fn count_lines_containing(&self, needle: &str) -> usize {
        self.lines()
            .iter()
            .filter(|line| line.contains(needle))
            .count()
    }

    /// The 1,000-bar grid with the view on bars 500 and 501 and its window fetch
    /// (bars 442 to 560) live in the worker.
    pub fn window_fetch_live() -> (Self, Outgoing) {
        let mut rig = Self::with_grid("1000");
        rig.show_bars(500, 2);
        let sent = rig.pump();
        assert_eq!(sent.len(), 1);
        assert_eq!(rig.window_of(sent[0].id), window(442, 119, &FIVE));
        (rig, sent[0].clone())
    }

    /// Rows 2 to 6 and 2,496 (alone 9,988, with 1/3 and 1/5 over the budget): the
    /// tick at frame 12,000 is selected and its pinned tile loaded; then 1/2,
    /// 1/4 and 1/6, which reach it, are removed. Only the 2,496 row can decide
    /// (U5 scenarios 8b, 8d, 8e).
    pub fn decided_by_one_row() -> (Self, TickRef) {
        let mut rig = Self::new();
        assert_eq!(
            rig.session.add_row("2496"),
            AddOutcome::Added { fetch: false }
        );
        rig.session.begin_update(&SettingsDraft::default());
        let sent = rig.pump();
        rig.answer(sent[0].id);
        let tick = rig.select(2, 12_000);
        let pin = rig.pump();
        assert_eq!(rig.window_of(pin[0].id), window(1, 1, &FIVE));
        rig.answer(pin[0].id);
        for division in [2, 4, 6] {
            rig.session.remove_row(division);
        }
        rig.session.take_events();
        (rig, tick)
    }

    /// Rows 2 to 6 and 24,000 (too big on its own: no query can ever be asked),
    /// the tick at 12,000 selected and its pinned tile loaded, then 1/2, 1/4 and
    /// 1/6 removed (U5 scenario 8c).
    pub fn too_big_row() -> (Self, TickRef) {
        let mut rig = Self::new();
        assert_eq!(
            rig.session.add_row("24000"),
            AddOutcome::Added { fetch: false }
        );
        rig.session.begin_update(&SettingsDraft::default());
        let sent = rig.pump();
        assert_eq!(rig.window_of(sent[0].id), window(1, 2, &FIVE));
        rig.answer(sent[0].id);
        let tick = rig.select(2, 12_000);
        let pin = rig.pump();
        rig.answer(pin[0].id);
        for division in [2, 4, 6] {
            rig.session.remove_row(division);
        }
        assert!(rig.pump().is_empty(), "no query for the 24,000 row");
        rig.session.take_events();
        (rig, tick)
    }

    /// 7/8 grouped 2+2+3 at 1,500 Hz, one bar, rows 2 to 6 and a 1,000 row
    /// that is loaded: the view was set to `[0, 225)`, where the 1/1000 row is
    /// eligible (scenario 28, 36). Its unavailable spans are group 1 (0 to 750)
    /// and group 2 (750 to 1,500).
    pub fn seven_eight_loaded() -> Self {
        let mut rig = Self::new();
        let mut draft = SettingsDraft::default();
        assert!(draft.set_meter("7/8") && draft.set_grouping("2+2+3"));
        draft.sample_rate = "1500".to_owned();
        draft.bars_to_show = "1".to_owned();
        assert!(matches!(
            rig.session.begin_update(&draft),
            UpdateStart::Started { .. }
        ));
        let sent = rig.pump();
        assert_eq!(rig.answer(sent[0].id), Applied::GridUpdated);
        rig.session.take_events();
        assert_eq!(
            rig.session.add_row("1000"),
            AddOutcome::Added { fetch: false },
            "1/1000 is dense at Fit, so it needs no fetch yet"
        );
        let view = rig.session.viewport_mut().expect("a view");
        view.set_view(frames(0), frames(225));
        rig.session.view_changed();
        let fetch = rig.pump();
        assert_eq!(fetch.len(), 1, "the zoom makes 1/1000 eligible and wanted");
        rig.answer(fetch[0].id);
        rig.session.take_events();
        rig
    }
}
