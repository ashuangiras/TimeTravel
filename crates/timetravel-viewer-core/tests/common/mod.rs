//! Shared helpers for the viewer-core tests: real results from the fixtures,
//! never hand-written shapes, so a change to the contract breaks the tests.
#![allow(dead_code)]

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{GridRequest, GridResult, Outcome, decode_outcome, decode_request};
use timetravel_viewer_core::{
    DisplayedGrid, MembershipState, Neighbour, Plan, PlanInput, PositionKey, Ratio, ReadModel,
    RequestMemory, RowPlan, StopSearch, Tick, Tile, TileStore, UnavailableGroup, UnavailableSpan,
    UncheckedReason, Viewport, WindowRequest, plan,
};

pub mod rig;
pub mod stub_model;

/// A whole number of frames as an exact value.
pub fn frames(count: i128) -> Ratio {
    Ratio::from_int(count)
}

/// An exact fraction of frames.
pub fn frac(numerator: i128, denominator: i128) -> Ratio {
    Ratio::new(numerator, denominator).expect("a fraction")
}

/// Whether two pixels agree to within a tenth of a pixel (the scenario figures).
pub fn near(left: f64, right: f64) -> bool {
    (left - right).abs() < 0.1
}

/// Whether two pixels agree exactly enough for exact-fraction maths.
pub fn exact(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

/// A window request.
pub fn window(first_bar: u64, bar_count: u64, divisions: &[u64]) -> WindowRequest {
    WindowRequest {
        first_bar,
        bar_count,
        divisions: divisions.to_vec(),
    }
}

/// A timeline's tempo, meter, grouping and sample rate: what an Update grid
/// applies. Every window of the scenarios is asked of the real engine through
/// the bridge's text entry.
#[derive(Debug, Clone)]
pub struct Setup {
    pub tempo: &'static str,
    pub meter: (u64, u64),
    pub grouping: Vec<u64>,
    pub rate: u64,
    /// The exact length of one bar in frames at these settings.
    pub bar: i128,
}

impl Setup {
    /// 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48,000 Hz: a bar is 96,000
    /// frames and a beat 24,000.
    pub fn standard() -> Self {
        Self {
            tempo: "120",
            meter: (4, 4),
            grouping: vec![1, 1, 1, 1],
            rate: 48_000,
            bar: 96_000,
        }
    }

    /// 120 quarter-note BPM, 7/8 grouped 2+2+3, 1,500 Hz (scenario 28): group
    /// spans of 750, 750 and 1,125 frames, a bar of 2,625 frames.
    pub fn seven_eight() -> Self {
        Self {
            tempo: "120",
            meter: (7, 8),
            grouping: vec![2, 2, 3],
            rate: 1_500,
            bar: 2_625,
        }
    }

    /// The number of beat groups in a bar (`g`).
    pub fn groups(&self) -> u64 {
        self.grouping.len() as u64
    }

    /// The contract request text for a window.
    pub fn text(&self, window: &WindowRequest) -> String {
        let join = |values: &[u64]| {
            values
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            "{{\"version\":\"0.1\",\"tempo\":{{\"value\":\"{}\",\"note\":\"quarter\"}},\"meter\":{{\"numerator\":{},\"denominator\":{}}},\"beatGrouping\":[{}],\"sampleRate\":{},\"startBar\":{},\"barCount\":{},\"divisions\":[{}]}}",
            self.tempo,
            self.meter.0,
            self.meter.1,
            join(&self.grouping),
            self.rate,
            window.first_bar,
            window.bar_count,
            join(&window.divisions),
        )
    }

    /// The settings as the request an Update grid applies (the contract request
    /// of a one-bar window with no rows).
    pub fn applied(&self) -> GridRequest {
        decode_request(self.text(&window(1, 1, &[])).as_bytes()).expect("a valid request")
    }

    /// The engine's own answer text for a window.
    pub fn answer_text(&self, window: &WindowRequest) -> String {
        timetravel_bridge::handle_request(&self.text(window))
    }

    /// The engine's own result for a window.
    pub fn result(&self, window: &WindowRequest) -> GridResult {
        match decode_outcome(&self.answer_text(window)).expect("an outcome") {
            Outcome::GridResult(result) => result,
            Outcome::Error(error) => panic!("the engine refused {window:?}: {error:?}"),
        }
    }

    /// The tile of the engine's answer for a window.
    pub fn tile(&self, window: &WindowRequest) -> Tile {
        Tile::new(window.clone(), self.result(window)).expect("a readable result")
    }

    /// A store holding the tiles of these windows, none of them in view.
    pub fn store(&self, windows: &[WindowRequest]) -> TileStore {
        let mut store = TileStore::new();
        for window in windows {
            store.insert(self.tile(window), (u64::MAX, u64::MAX));
        }
        store
    }
}

/// An engine error document (a request the engine refuses), for the answers of
/// a failing fetch.
pub fn error_document() -> String {
    timetravel_bridge::handle_request("not a request")
}

/// Everything the planner reads, built from a scenario's numbers: the applied
/// settings, the range, the rows, the tiles and the view (track 1,200 px unless
/// stated). Bar numbers and frames follow the scenarios: the range starts at
/// frame `(S - 1) x L`.
pub struct World {
    pub setup: Setup,
    pub start_bar: u64,
    pub bar_count: u64,
    pub rows: Vec<u64>,
    pub tentative: Option<u64>,
    pub tiles: TileStore,
    pub memory: RequestMemory,
    pub view: Viewport,
    pub pin: Option<u64>,
}

impl World {
    pub fn new(setup: Setup, start_bar: u64, bar_count: u64, rows: &[u64]) -> Self {
        let view = Self::fit_view(&setup, start_bar, bar_count, 1_200);
        Self {
            setup,
            start_bar,
            bar_count,
            rows: rows.to_vec(),
            tentative: None,
            tiles: TileStore::new(),
            memory: RequestMemory::new(),
            view,
            pin: None,
        }
    }

    fn fit_view(setup: &Setup, start_bar: u64, bar_count: u64, track: u32) -> Viewport {
        Viewport::for_range(
            frames(i128::from(start_bar - 1) * setup.bar),
            frames(i128::from(bar_count) * setup.bar),
            track,
        )
    }

    /// The same world with another track width, shown whole.
    pub fn with_track(mut self, track: u32) -> Self {
        self.view = Self::fit_view(&self.setup, self.start_bar, self.bar_count, track);
        self
    }

    /// Adds the engine's answer for a window to the store (not in view).
    pub fn load(&mut self, window: WindowRequest) {
        let tile = self.setup.tile(&window);
        self.tiles.insert(tile, (u64::MAX, u64::MAX));
    }

    /// The exact start of the range in frames.
    pub fn range_start(&self) -> i128 {
        i128::from(self.start_bar - 1) * self.setup.bar
    }

    /// Shows an exact span: `offset` frames from the range start, `span` frames
    /// wide.
    pub fn show(&mut self, offset: Ratio, span: Ratio) {
        let origin = frames(self.range_start())
            .checked_add(&offset)
            .expect("an origin");
        self.view.set_view(origin, span);
    }

    /// Shows whole bars `first` to `first + count - 1`.
    pub fn show_bars(&mut self, first: u64, count: u64) {
        let offset = i128::from(first - self.start_bar) * self.setup.bar;
        self.show(frames(offset), frames(i128::from(count) * self.setup.bar));
    }

    /// The planner's plan for the world as it is.
    pub fn plan(&self) -> Plan {
        plan(&PlanInput {
            groups: self.setup.groups(),
            start_bar: self.start_bar,
            bar_count: self.bar_count,
            rows: &self.rows,
            tentative: self.tentative,
            view: &self.view,
            tiles: &self.tiles,
            pin: self.pin,
            memory: &self.memory,
        })
    }
}

/// The request and result of a grid fixture under `fixtures/grid/`, and the
/// request text as the fixture stores it.
pub fn load(name: &str) -> (GridRequest, GridResult, String) {
    let path = format!(
        "{}/../../fixtures/grid/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("a fixture file");
    let fixture = parse_grid_fixture(&text).expect("a grid fixture");
    let request = decode_request(fixture.request.as_bytes()).expect("the fixture request decodes");
    let Outcome::GridResult(result) = fixture.expected else {
        panic!("{name} expects a result");
    };
    (request, result, fixture.request)
}

/// The two-bar viewer grid (divisions 2 to 6) as a displayed grid.
pub fn two_bar_grid() -> DisplayedGrid {
    let (request, result, _) = load("two-bar-divisions-2-6");
    DisplayedGrid::new(result, request).expect("a readable result")
}

/// The one-bar grid (divisions 5 and 6) as a displayed grid.
pub fn one_bar_grid() -> DisplayedGrid {
    let (request, result, _) = load("one-bar-divisions-5-6");
    DisplayedGrid::new(result, request).expect("a readable result")
}

// ---- tile loaders: the read model U6's navigation reads (FD "Read model") ----------

/// The loaded tiles and the rows shown, as the read model over them. The same
/// questions the session answers, over tiles a test loaded itself.
pub struct TileModel {
    pub rows: Vec<u64>,
    pub tiles: TileStore,
}

impl ReadModel for TileModel {
    fn rows(&self) -> Vec<u64> {
        self.rows.clone()
    }

    fn loaded(&self, division: u64, bar: u64) -> bool {
        self.tiles.holds(bar, division)
    }

    fn visible_ticks(&self, division: u64, view: &Viewport) -> Vec<&Tick> {
        let far = view
            .origin()
            .checked_add(view.visible_span())
            .expect("an exact far edge");
        self.tiles.visible_ticks(division, view.origin(), &far)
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

    fn tick_source(&self, _key: &PositionKey) -> Option<String> {
        None
    }

    fn membership(&self, position: &PositionKey) -> Vec<u64> {
        self.tiles
            .find(position)
            .map(|tick| tick.divisions().to_vec())
            .unwrap_or_default()
    }

    fn membership_state(&self, _position: &PositionKey, _division: u64) -> MembershipState {
        MembershipState::Unverified
    }

    fn row_state(&self, _division: u64) -> Option<RowPlan> {
        None
    }

    fn spans(&self, division: u64) -> Vec<UnavailableGroup> {
        self.tiles.unavailable_groups(division)
    }

    fn range(&self) -> Option<(Ratio, Ratio)> {
        None
    }

    fn frames_per_bar(&self) -> Option<Ratio> {
        self.tiles.bar_length()
    }

    fn stop_after(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_> {
        self.tiles
            .stop_after(division, time, inclusive, self.range_bars())
    }

    fn stop_before(&self, division: u64, time: &Ratio, inclusive: bool) -> StopSearch<'_> {
        self.tiles
            .stop_before(division, time, inclusive, self.range_bars())
    }

    fn spans_between(&self, division: u64, from: &Ratio, to: &Ratio) -> Vec<UnavailableSpan> {
        self.tiles.unavailable_spans(division, from, to)
    }

    fn status_text(&self, _division: u64, _bar: Option<u64>) -> Option<String> {
        None
    }

    fn unchecked_reason(&self, _position: &PositionKey, _division: u64) -> UncheckedReason {
        UncheckedReason::NotYetChecked
    }

    fn rowset(&self) -> u64 {
        0
    }

    fn failure_serial(&self) -> u64 {
        0
    }

    fn failure_covering(&self, _division: u64, _bar: u64) -> Option<u64> {
        None
    }

    fn load_outstanding(&self, _division: u64, _bar: u64) -> bool {
        false
    }
}

impl TileModel {
    /// The first and last bar the loaded tiles cover: the whole range in the
    /// U1-style tests, which load it all at once.
    pub fn range_bars(&self) -> (u64, u64) {
        let keys = self.tiles.keys();
        let first = keys.iter().map(|key| key.first_bar).min().unwrap_or(1);
        let last = keys.iter().map(WindowRequest::last_bar).max().unwrap_or(1);
        (first, last)
    }
}

/// A model over one tile read from a result (the committed fixtures, or one a
/// test changed), showing the rows given.
pub fn model_from_result(result: GridResult, window: WindowRequest, rows: &[u64]) -> TileModel {
    let mut tiles = TileStore::new();
    tiles.insert(
        Tile::new(window, result).expect("a readable result"),
        (u64::MAX, u64::MAX),
    );
    TileModel {
        rows: rows.to_vec(),
        tiles,
    }
}

/// The two-bar fixture (divisions 2 to 6) loaded as one tile and shown whole on
/// a 1,200 px track.
pub fn two_bar_model() -> (TileModel, Viewport) {
    let (_, result, _) = load("two-bar-divisions-2-6");
    let model = model_from_result(result, window(1, 2, &[2, 3, 4, 5, 6]), &[2, 3, 4, 5, 6]);
    let view = Viewport::for_range(frames(0), frames(192_000), 1_200);
    (model, view)
}
