//! Seeded properties of contract 0.7 (tempo and meter maps, `changes`) over RANDOM maps, checked on the library
//! through the decoded entry with quantities the engine and the checks share nothing with: the inverse of
//! `resolve` and `locate` across joins, the round trip of `offset` (`+n` then `-n`) in every unit, the exact
//! inverse of `phase` and `unphase`, the agreement of `count` with `window`, the agreement of `window` with a
//! brute-force filter of the grid over the same range (the floor rule of the contract, on the exact time),
//! adjacent windows that tile across joins for both assignment rules, and a no-op map that gives the same
//! timing members as no `changes` for every one of the 200 recorded generated 0.6 requests rewritten to 0.7.
//!
//! A map is a random segment 1 (the top-level definition) and one to six changes at random bars. Definitions
//! mix decimal and ratio tempos, every counted note (dotted or not), meters from 1/1 to 32/32 with random
//! beat groupings, and four sample rates. The generator is SplitMix64 with a fixed seed, so every run sees the
//! same requests.
//!
//! The no-op comparison drops exactly the three documented metadata families (proposal 3.8) from both parsed
//! answers and requires everything else to be equal: `unavailableSpans`; the coincidence class and period
//! members (`periodFrames`, `periodSeconds`, `periodSpans`, `periodBars`, `periodWholeNotes`); and
//! `cycleFrames`, `loopCycles` and `loopFrames`.

use std::fs;
use std::path::Path;

use timetravel_contract::{Answer, ContractError, Position, encode_answer_outcome};
use timetravel_engine::api::answer_any_encoded;

const SEED: u64 = 0x0007_2026_1209_0010;
const CASES: usize = 400;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `low..=high`.
    fn between(&mut self, low: i64, high: i64) -> i64 {
        let span = u64::try_from(high - low + 1).expect("a range");
        low + i64::try_from(self.next() % span).expect("a small value")
    }

    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(bound).expect("a bound")).expect("an index")
    }

    fn pick<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }

    fn chance(&mut self, one_in: u64) -> bool {
        self.next().is_multiple_of(one_in)
    }
}

// ---- a random map -------------------------------------------------------------------------------

const NOTES: [&str; 6] = [
    "whole",
    "half",
    "quarter",
    "eighth",
    "sixteenth",
    "thirty-second",
];
const DENOMINATORS: [u32; 6] = [1, 2, 4, 8, 16, 32];
const RATES: [u32; 4] = [8_000, 44_100, 48_000, 96_000];
const RATIO_TEMPOS: [&str; 5] = ["400/3", "241/2", "1000/7", "800/6", "97/4"];
const DIVISION_POOL: [u64; 8] = [2, 3, 4, 5, 6, 7, 8, 12];

#[derive(Clone)]
struct Def {
    tempo: String,
    note: &'static str,
    dotted: bool,
    denominator: u32,
    grouping: Vec<u32>,
}

impl Def {
    fn numerator(&self) -> u32 {
        self.grouping.iter().sum()
    }

    /// The members `tempo`, `meter` and `beatGrouping`, in the order of the contract.
    fn json(&self) -> String {
        let dotted = if self.dotted { r#","dotted":true"# } else { "" };
        let grouping: Vec<String> = self.grouping.iter().map(ToString::to_string).collect();
        format!(
            r#""tempo":{{"value":"{}","note":"{}"{dotted}}},"meter":{{"numerator":{},"denominator":{}}},"beatGrouping":[{}]"#,
            self.tempo,
            self.note,
            self.numerator(),
            self.denominator,
            grouping.join(",")
        )
    }
}

fn random_def(rng: &mut Rng) -> Def {
    let tempo = match rng.below(4) {
        0 => rng.between(20, 300).to_string(),
        1 => format!("{}.5", rng.between(20, 300)),
        2 => format!("{}.25", rng.between(20, 300)),
        _ => rng.pick(&RATIO_TEMPOS).to_owned(),
    };
    let numerator = rng.between(1, 32);
    let mut grouping = Vec::new();
    let mut left = numerator;
    while left > 0 {
        let part = rng.between(1, left.min(7));
        grouping.push(u32::try_from(part).expect("a small group"));
        left -= part;
    }
    Def {
        tempo,
        note: rng.pick(&NOTES),
        dotted: rng.chance(3),
        denominator: rng.pick(&DENOMINATORS),
        grouping,
    }
}

struct Spec {
    rate: u32,
    first: Def,
    changes: Vec<(i64, Def)>,
}

impl Spec {
    fn random(rng: &mut Rng) -> Self {
        let rate = rng.pick(&RATES);
        let first = random_def(rng);
        let mut bar = 1;
        let changes = (0..rng.between(1, 6))
            .map(|_| {
                bar += rng.between(1, 4);
                (bar, random_def(rng))
            })
            .collect();
        Self {
            rate,
            first,
            changes,
        }
    }

    fn definition_of(&self, bar: i64) -> &Def {
        self.changes
            .iter()
            .rev()
            .find(|(at, _)| *at <= bar)
            .map_or(&self.first, |(_, def)| def)
    }

    fn spans_in_bar(&self, bar: i64) -> i64 {
        i64::try_from(self.definition_of(bar).grouping.len()).expect("a few spans")
    }

    fn last_join(&self) -> i64 {
        self.changes.last().expect("a change").0
    }

    fn changes_json(&self) -> String {
        let entries: Vec<String> = self
            .changes
            .iter()
            .map(|(bar, def)| format!(r#"{{"at":{{"bar":{bar}}},{}}}"#, def.json()))
            .collect();
        format!(r#""changes":[{}]"#, entries.join(","))
    }

    /// A request of `operation` over this map; `members` are the operation's own members.
    fn request(&self, operation: &str, members: &str) -> String {
        format!(
            r#"{{"version":"0.7","operation":"{operation}",{},"sampleRate":{},{},{members}}}"#,
            self.first.json(),
            self.rate,
            self.changes_json()
        )
    }

    fn run(&self, operation: &str, members: &str) -> Answer {
        let request = self.request(operation, members);
        match answer_any_encoded(request.as_bytes()) {
            Ok(answer) => answer,
            Err(error) => refused(&request, &error),
        }
    }

    /// A bar near a join (one before it, on it or one after it) or anywhere from before bar 1 to past the
    /// last join.
    fn some_bar(&self, rng: &mut Rng) -> i64 {
        if rng.chance(2) {
            let (join, _) = &self.changes[rng.below(self.changes.len())];
            join + rng.between(-1, 1)
        } else {
            rng.between(-4, self.last_join() + 3)
        }
    }

    fn some_coordinate(&self, rng: &mut Rng) -> Coordinate {
        let bar = self.some_bar(rng);
        let denominator = rng.between(1, 9);
        let numerator = rng.between(0, denominator - 1);
        let divisor = gcd(numerator, denominator);
        Coordinate {
            bar,
            span: rng.between(1, self.spans_in_bar(bar)),
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        }
    }
}

fn refused(request: &str, error: &ContractError) -> ! {
    panic!(
        "refused: {error:?}\nrequest: {}",
        request.chars().take(900).collect::<String>()
    )
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Coordinate {
    bar: i64,
    span: i64,
    numerator: i64,
    denominator: i64,
}

impl Coordinate {
    fn json(&self) -> String {
        format!(
            r#"{{"bar":{},"span":{},"fraction":{{"numerator":"{}","denominator":"{}"}}}}"#,
            self.bar, self.span, self.numerator, self.denominator
        )
    }

    fn of(position: &Position) -> Self {
        let coordinate = &position.coordinate;
        Self {
            bar: coordinate.bar,
            span: i64::try_from(coordinate.span).expect("a span"),
            numerator: coordinate.fraction.numerator.parse().expect("a numerator"),
            denominator: coordinate
                .fraction
                .denominator
                .parse()
                .expect("a denominator"),
        }
    }
}

fn time_json(position: &Position) -> String {
    format!(
        r#"{{"frame":"{}","remainder":{{"numerator":"{}","denominator":"{}"}}}}"#,
        position.time.frame, position.time.remainder.numerator, position.time.remainder.denominator
    )
}

fn divisions_json(rng: &mut Rng) -> String {
    let mut list: Vec<u64> = Vec::new();
    for _ in 0..rng.between(1, 3) {
        let division = rng.pick(&DIVISION_POOL);
        if !list.contains(&division) {
            list.push(division);
        }
    }
    let list: Vec<String> = list.iter().map(ToString::to_string).collect();
    format!("[{}]", list.join(","))
}

// ---- resolve and locate across joins ----------------------------------------------------------------

#[test]
fn property_locate_returns_the_coordinate_resolve_started_from_across_joins() {
    let mut rng = Rng(SEED);
    let mut near_join = 0;
    for case in 0..CASES {
        let spec = Spec::random(&mut rng);
        let coordinates: Vec<Coordinate> = (0..4).map(|_| spec.some_coordinate(&mut rng)).collect();
        near_join += coordinates
            .iter()
            .filter(|c| {
                spec.changes
                    .iter()
                    .any(|(join, _)| (c.bar - join).abs() <= 1)
            })
            .count();
        let points: Vec<String> = coordinates.iter().map(Coordinate::json).collect();
        let Answer::Resolve(resolved) =
            spec.run("resolve", &format!(r#""points":[{}]"#, points.join(",")))
        else {
            panic!("case {case}: a resolve answer");
        };
        let times: Vec<String> = resolved.points.iter().map(time_json).collect();
        let Answer::Locate(located) =
            spec.run("locate", &format!(r#""times":[{}]"#, times.join(",")))
        else {
            panic!("case {case}: a locate answer");
        };
        let back: Vec<Coordinate> = located
            .located
            .iter()
            .map(|entry| Coordinate::of(&entry.point))
            .collect();
        assert_eq!(back, coordinates, "case {case}");
    }
    println!(
        "locate after resolve: {CASES} random maps, {near_join} coordinates at or next to a join"
    );
    assert!(near_join > CASES);
}

// ---- offset: +n then -n -------------------------------------------------------------------------------

#[test]
fn property_offset_by_plus_n_then_minus_n_returns_the_start_in_every_unit() {
    let mut rng = Rng(SEED ^ 1);
    let units = ["bars", "spans", "whole-notes", "frames", "seconds"];
    let mut per_unit = [0_usize; 5];
    for case in 0..CASES {
        let spec = Spec::random(&mut rng);
        let start = spec.some_coordinate(&mut rng);
        let Answer::Resolve(resolved) =
            spec.run("resolve", &format!(r#""points":[{}]"#, start.json()))
        else {
            panic!("case {case}: a resolve answer");
        };
        let origin = &resolved.points[0];
        for (index, unit) in units.iter().enumerate() {
            let (magnitude, denominator) = match *unit {
                "frames" => (rng.between(1, 200_000), 1),
                "seconds" => (rng.between(1, 30), rng.between(1, 4)),
                _ => (rng.between(1, 12), rng.between(1, 5)),
            };
            let by = |sign: &str| {
                format!(
                    r#""by":{{"amount":{{"numerator":"{sign}{magnitude}","denominator":"{denominator}"}},"unit":"{unit}"}}"#
                )
            };
            let Answer::Offset(forward) = spec.run(
                "offset",
                &format!(r#""items":[{{"from":{},{}}}]"#, start.json(), by("")),
            ) else {
                panic!("case {case}: an offset answer");
            };
            let moved = Coordinate::of(&forward.points[0]);
            let Answer::Offset(backward) = spec.run(
                "offset",
                &format!(r#""items":[{{"from":{},{}}}]"#, moved.json(), by("-")),
            ) else {
                panic!("case {case}: an offset answer");
            };
            assert_eq!(
                Coordinate::of(&backward.points[0]),
                start,
                "case {case}: {unit} {magnitude}/{denominator}"
            );
            assert_eq!(
                backward.points[0].time, origin.time,
                "case {case}: {unit}: the exact time"
            );
            per_unit[index] += 1;
        }
    }
    println!("offset round trip: {CASES} random maps; cases per unit {per_unit:?}");
}

// ---- phase and unphase ------------------------------------------------------------------------------------

#[test]
fn property_unphase_is_the_exact_inverse_of_phase_in_every_cycle_unit() {
    let mut rng = Rng(SEED ^ 2);
    let units = ["bars", "whole-notes", "spans", "frames", "seconds"];
    for case in 0..CASES {
        let spec = Spec::random(&mut rng);
        let unit = units[case % units.len()];
        let (numerator, denominator) = match unit {
            "bars" => (rng.between(1, 7), rng.between(1, 4)),
            "whole-notes" => (rng.between(1, 4), rng.between(1, 8)),
            "spans" => (rng.between(1, 8), rng.between(1, 3)),
            "frames" => (rng.between(100, 50_000), rng.between(1, 3)),
            _ => (rng.between(1, 4), rng.between(1, 5)),
        };
        let cycle = format!(
            r#""cycleLength":{{"amount":{{"numerator":"{numerator}","denominator":"{denominator}"}},"unit":"{unit}"}}"#
        );
        let anchor = {
            let bar = rng.between(1, 4);
            let denominator = rng.between(1, 6);
            let fraction = rng.between(0, denominator - 1);
            let divisor = gcd(fraction, denominator);
            Coordinate {
                bar,
                span: rng.between(1, spec.spans_in_bar(bar)),
                numerator: fraction / divisor,
                denominator: denominator / divisor,
            }
        };
        let coordinates: Vec<Coordinate> = (0..4).map(|_| spec.some_coordinate(&mut rng)).collect();
        let points: Vec<String> = coordinates
            .iter()
            .map(|c| format!(r#"{{"coordinate":{}}}"#, c.json()))
            .collect();
        let anchor_member = format!(r#""anchor":{{"coordinate":{}}}"#, anchor.json());
        let Answer::Phase(phased) = spec.run(
            "phase",
            &format!(r#"{cycle},"points":[{}],{anchor_member}"#, points.join(",")),
        ) else {
            panic!("case {case}: a phase answer");
        };
        let items: Vec<String> = phased
            .points
            .iter()
            .map(|point| {
                format!(
                    r#"{{"cycle":"{}","phase":{{"numerator":"{}","denominator":"{}"}}}}"#,
                    point.cycle, point.phase.numerator, point.phase.denominator
                )
            })
            .collect();
        let Answer::Unphase(unphased) = spec.run(
            "unphase",
            &format!(r#"{cycle},{anchor_member},"items":[{}]"#, items.join(",")),
        ) else {
            panic!("case {case}: an unphase answer");
        };
        let back: Vec<Coordinate> = unphased.points.iter().map(Coordinate::of).collect();
        assert_eq!(
            back, coordinates,
            "case {case}: {unit} {numerator}/{denominator}"
        );
    }
    println!("phase then unphase: {CASES} random maps over five cycle units");
}

// ---- window, count and the grid -----------------------------------------------------------------------------

/// The grid of bars 1 to `last join + 3` with `divisions`, and the exact start frame of every bar.
struct Grid {
    positions: Vec<Position>,
    end: i128,
    /// The whole frame at or after the start of each join.
    join_frames: Vec<i128>,
}

fn grid_of(spec: &Spec, divisions: &str) -> Grid {
    let bars = spec.last_join() + 3;
    let Answer::Grid(grid) = spec.run(
        "grid",
        &format!(r#""startBar":1,"barCount":{bars},"divisions":{divisions}"#),
    ) else {
        panic!("a grid answer");
    };
    let join_frames = spec
        .changes
        .iter()
        .map(|(join, _)| {
            let bar = grid
                .bars
                .iter()
                .find(|bar| bar.bar == *join)
                .expect("the join bar is in the range");
            bar.start.frame.parse().expect("a frame")
        })
        .collect();
    Grid {
        positions: grid.positions,
        end: grid.range.end_frame_exclusive.parse().expect("a frame"),
        join_frames,
    }
}

/// Whether the tick at `time` (a frame and a remainder) is in `[first, end)` under the assignment rule:
/// `time` takes the floor frame, `nearest-frame` the nearest (an exact half goes to the later frame).
fn assigned_in(position: &Position, nearest: bool, first: i128, end: i128) -> bool {
    let frame: i128 = position.time.frame.parse().expect("a frame");
    let numerator: i128 = position
        .time
        .remainder
        .numerator
        .parse()
        .expect("a numerator");
    let denominator: i128 = position
        .time
        .remainder
        .denominator
        .parse()
        .expect("a denominator");
    let bin = if nearest && 2 * numerator >= denominator {
        frame + 1
    } else {
        frame
    };
    first <= bin && bin < end
}

fn window_members(window: (i128, i128), divisions: &str, nearest: bool) -> String {
    let assign = if nearest { "nearest-frame" } else { "time" };
    format!(
        r#""window":{{"firstFrame":"{}","endFrameExclusive":"{}"}},"divisions":{divisions},"assign":"{assign}""#,
        window.0, window.1
    )
}

fn window_positions(
    spec: &Spec,
    window: (i128, i128),
    divisions: &str,
    nearest: bool,
) -> Vec<Position> {
    match spec.run("window", &window_members(window, divisions, nearest)) {
        Answer::Window(result) => result.positions,
        _ => panic!("a window answer"),
    }
}

fn count_of(spec: &Spec, window: (i128, i128), divisions: &str, nearest: bool) -> usize {
    match spec.run("count", &window_members(window, divisions, nearest)) {
        Answer::Count(result) => result.count.parse().expect("a count"),
        _ => panic!("a count answer"),
    }
}

/// A frame in `[0, end]`, often at a join.
fn some_frame(rng: &mut Rng, grid: &Grid) -> i128 {
    if rng.chance(3) {
        let join = grid.join_frames[rng.below(grid.join_frames.len())];
        join + i128::from(rng.between(-1, 2))
    } else {
        i128::from(rng.between(0, i64::try_from(grid.end).expect("a frame")))
    }
}

fn ordered(rng: &mut Rng, grid: &Grid) -> (i128, i128) {
    let a = some_frame(rng, grid).clamp(0, grid.end);
    let b = some_frame(rng, grid).clamp(0, grid.end);
    (a.min(b), a.max(b))
}

#[test]
fn property_count_equals_the_number_of_ticks_window_lists_for_both_assignments() {
    let mut rng = Rng(SEED ^ 3);
    let mut listed = 0;
    for case in 0..CASES {
        let spec = Spec::random(&mut rng);
        let divisions = divisions_json(&mut rng);
        let grid = grid_of(&spec, &divisions);
        let window = ordered(&mut rng, &grid);
        for nearest in [false, true] {
            let positions = window_positions(&spec, window, &divisions, nearest);
            assert_eq!(
                count_of(&spec, window, &divisions, nearest),
                positions.len(),
                "case {case}: window {window:?}, nearest {nearest}"
            );
            listed += positions.len();
        }
    }
    println!("count against window: {CASES} random maps, {listed} listed ticks");
    assert!(listed > 0);
}

#[test]
fn property_window_membership_equals_a_brute_force_filter_of_the_grid() {
    let mut rng = Rng(SEED ^ 4);
    let mut kept = 0;
    for case in 0..CASES {
        let spec = Spec::random(&mut rng);
        let divisions = divisions_json(&mut rng);
        let grid = grid_of(&spec, &divisions);
        let window = ordered(&mut rng, &grid);
        for nearest in [false, true] {
            let expected: Vec<(&Position, bool)> = grid
                .positions
                .iter()
                .filter(|position| assigned_in(position, nearest, window.0, window.1))
                .map(|position| (position, nearest))
                .collect();
            let listed = window_positions(&spec, window, &divisions, nearest);
            assert_eq!(
                listed.len(),
                expected.len(),
                "case {case}: window {window:?}, nearest {nearest}"
            );
            for (position, (want, _)) in listed.iter().zip(&expected) {
                assert_eq!(position.coordinate, want.coordinate, "case {case}");
                assert_eq!(position.time, want.time, "case {case}");
                assert_eq!(position.divisions, want.divisions, "case {case}");
            }
            kept += listed.len();
        }
    }
    println!("window against the grid filter: {CASES} random maps, {kept} ticks kept");
    assert!(kept > 0);
}

#[test]
fn property_adjacent_windows_tile_across_joins_for_both_assignments() {
    let mut rng = Rng(SEED ^ 5);
    let mut at_a_join = 0;
    for case in 0..CASES {
        let spec = Spec::random(&mut rng);
        let divisions = divisions_json(&mut rng);
        let grid = grid_of(&spec, &divisions);
        let mut cuts = [
            some_frame(&mut rng, &grid).clamp(0, grid.end),
            some_frame(&mut rng, &grid).clamp(0, grid.end),
            some_frame(&mut rng, &grid).clamp(0, grid.end),
        ];
        cuts.sort_unstable();
        let [a, b, c] = cuts;
        if grid.join_frames.iter().any(|join| (join - b).abs() <= 1) {
            at_a_join += 1;
        }
        for nearest in [false, true] {
            let mut joined = window_positions(&spec, (a, b), &divisions, nearest);
            joined.extend(window_positions(&spec, (b, c), &divisions, nearest));
            assert_eq!(
                joined,
                window_positions(&spec, (a, c), &divisions, nearest),
                "case {case}: [{a}, {b}) and [{b}, {c}), nearest {nearest}"
            );
            assert_eq!(
                count_of(&spec, (a, b), &divisions, nearest)
                    + count_of(&spec, (b, c), &divisions, nearest),
                count_of(&spec, (a, c), &divisions, nearest),
                "case {case}: counts, nearest {nearest}"
            );
        }
    }
    println!("adjacent windows: {CASES} random maps, {at_a_join} with the shared bound at a join");
    assert!(at_a_join > 0);
}

// ---- a no-op map ----------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        self.skip();
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected {} at {}", byte as char, self.at))
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let byte = *self.bytes.get(self.at).ok_or("unterminated string")?;
            self.at += 1;
            match byte {
                b'"' => break,
                b'\\' => {
                    let escape = *self.bytes.get(self.at).ok_or("unterminated escape")?;
                    self.at += 1;
                    out.push(escape);
                }
                other => out.push(other),
            }
        }
        String::from_utf8(out).map_err(|error| error.to_string())
    }

    fn value(&mut self) -> Result<Json, String> {
        self.skip();
        match self.bytes.get(self.at).copied() {
            Some(b'{') => {
                self.at += 1;
                let mut members = Vec::new();
                self.skip();
                if self.bytes.get(self.at) == Some(&b'}') {
                    self.at += 1;
                    return Ok(Json::Object(members));
                }
                loop {
                    let key = self.string()?;
                    self.expect(b':')?;
                    members.push((key, self.value()?));
                    self.skip();
                    match self.bytes.get(self.at).copied() {
                        Some(b',') => self.at += 1,
                        Some(b'}') => {
                            self.at += 1;
                            return Ok(Json::Object(members));
                        }
                        _ => return Err(format!("bad object at {}", self.at)),
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                self.skip();
                if self.bytes.get(self.at) == Some(&b']') {
                    self.at += 1;
                    return Ok(Json::Array(items));
                }
                loop {
                    items.push(self.value()?);
                    self.skip();
                    match self.bytes.get(self.at).copied() {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Ok(Json::Array(items));
                        }
                        _ => return Err(format!("bad array at {}", self.at)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b't') if self.bytes[self.at..].starts_with(b"true") => {
                self.at += 4;
                Ok(Json::Bool(true))
            }
            Some(b'f') if self.bytes[self.at..].starts_with(b"false") => {
                self.at += 5;
                Ok(Json::Bool(false))
            }
            Some(b'n') if self.bytes[self.at..].starts_with(b"null") => {
                self.at += 4;
                Ok(Json::Null)
            }
            Some(byte) if byte == b'-' || byte.is_ascii_digit() => {
                let start = self.at;
                while matches!(
                    self.bytes.get(self.at),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.at += 1;
                }
                Ok(Json::Number(
                    String::from_utf8_lossy(&self.bytes[start..self.at]).into_owned(),
                ))
            }
            _ => Err(format!("unexpected input at {}", self.at)),
        }
    }
}

fn parse(text: &str) -> Json {
    Reader {
        bytes: text.as_bytes(),
        at: 0,
    }
    .value()
    .unwrap_or_else(|error| {
        panic!(
            "not JSON ({error}): {}",
            text.chars().take(300).collect::<String>()
        )
    })
}

/// The members a map is documented to change on its own (proposal 3.8), at any depth.
const METADATA: [&str; 9] = [
    "unavailableSpans",
    "periodFrames",
    "periodSeconds",
    "periodSpans",
    "periodBars",
    "periodWholeNotes",
    "cycleFrames",
    "loopCycles",
    "loopFrames",
];

fn without_metadata(json: Json, dropped: &mut usize) -> Json {
    match json {
        Json::Object(members) => Json::Object(
            members
                .into_iter()
                .filter_map(|(key, value)| {
                    if METADATA.contains(&key.as_str()) {
                        *dropped += 1;
                        None
                    } else {
                        Some((key, without_metadata(value, dropped)))
                    }
                })
                .collect(),
        ),
        Json::Array(items) => Json::Array(
            items
                .into_iter()
                .map(|item| without_metadata(item, dropped))
                .collect(),
        ),
        other => other,
    }
}

fn answer_text(request: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(request.as_bytes()))
}

/// The recorded 0.6 generated requests (the first 200 lines of the baseline's jsonl) rewritten to 0.7.
fn recorded_requests_at_0_7() -> Vec<String> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/compat/generated-0-6.jsonl");
    let text = fs::read_to_string(path).expect("the 0.6 baseline's requests");
    let lines: Vec<&str> = text.lines().take(200).collect();
    assert_eq!(lines.len(), 200);
    lines
        .into_iter()
        .map(|line| {
            assert_eq!(line.matches(r#""version":"0.6""#).count(), 1);
            assert!(!line.contains(r#""changes""#));
            line.replacen(r#""version":"0.6""#, r#""version":"0.7""#, 1)
        })
        .collect()
}

#[test]
fn property_a_no_op_map_gives_the_timing_of_no_changes_for_every_recorded_generated_request() {
    let mut equal_after_metadata = 0;
    let mut unit_mix = 0;
    let mut dropped_total = 0;
    let mut differing_text = 0;
    for (index, request) in recorded_requests_at_0_7().iter().enumerate() {
        let sample_rate = request
            .find(r#","sampleRate":"#)
            .expect("a sample rate member");
        let digits = request[sample_rate + r#","sampleRate":"#.len()..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        let after = sample_rate + r#","sampleRate":"#.len() + digits;
        // The top-level definition: from `"tempo":` up to `,"sampleRate":`.
        let tempo = request.find(r#""tempo":"#).expect("a tempo member");
        let definition = &request[tempo..sample_rate];
        let entry = |bar: u32| format!(r#"{{"at":{{"bar":{bar}}},{definition}}}"#);
        let noop = format!(
            r#"{}{}{}"#,
            &request[..after],
            format_args!(r#","changes":[{},{}]"#, entry(2), entry(5)),
            &request[after..]
        );
        let empty = format!(
            r#"{}{}{}"#,
            &request[..after],
            r#","changes":[]"#,
            &request[after..]
        );

        let plain = answer_text(request);
        assert_eq!(
            answer_text(&empty),
            plain,
            "request {}: an empty list is no list, byte for byte",
            index + 1
        );

        let with_map = answer_text(&noop);
        let (mut dropped_plain, mut dropped_map) = (0, 0);
        let plain_json = without_metadata(parse(&plain), &mut dropped_plain);
        if with_map.starts_with(r#"{"kind":"error""#) && !plain.starts_with(r#"{"kind":"error""#) {
            // The only refusal a no-op map adds: a coincidence request whose cycle lengths are not in one
            // class (proposal 3.6); the generator uses one unit for all lengths, so it is not expected.
            assert!(
                with_map.contains(r#""rule":"unit-mix""#),
                "request {}: {with_map}",
                index + 1
            );
            unit_mix += 1;
            continue;
        }
        let map_json = without_metadata(parse(&with_map), &mut dropped_map);
        assert_eq!(
            map_json,
            plain_json,
            "request {}: a no-op map changes more than the three metadata families\n{request}",
            index + 1
        );
        equal_after_metadata += 1;
        dropped_total += dropped_plain + dropped_map;
        differing_text += usize::from(with_map != plain);
    }
    println!(
        "no-op map against no changes: 200 recorded requests, {equal_after_metadata} equal after dropping the \
         metadata families ({differing_text} answers differ in text, only in the metadata; {dropped_total} metadata members \
         dropped), {unit_mix} refused as unit-mix"
    );
    assert_eq!(equal_after_metadata + unit_mix, 200);
    assert_eq!(
        unit_mix, 0,
        "every generated coincidence request is in one unit"
    );
}
