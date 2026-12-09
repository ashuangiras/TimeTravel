//! The independent reference model compared with the engine (NFR2.2 to NFR2.5).
//!
//! `model` computes a whole grid from plain values with `BigRational` and
//! shares no code with the engine's `src/`: it imports no arithmetic, range or
//! subdivision code, only the contract's wire types, which it reads requests
//! through and writes results as, so that a comparison is a plain equality.
//!
//! `cases` holds the worked examples of the Functional Design, the full NFR2
//! matrix and a seeded, reproducible set, and writes them as the shared data
//! `fixtures/matrix/` (requests only; expected outputs are not stored). The test
//! `matrix_files_match_the_generator` fails if a committed file differs from the
//! generator, and the matrix and the seeded set are compared with the model on
//! both engine paths (decoded text and typed request).
//!
//! The model lives in this one file as inline modules (not in a
//! `tests/reference/` folder): the file tool cannot create that folder. It is
//! still outside `src/`, so it is outside the engine's lint scope and coverage.
//!
//! To rewrite the shared data after changing the generator:
//! `cargo test -p timetravel-engine --test reference_model -- --ignored regenerate_matrix_files`

use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{ContractError, ErrorCode, GridResult, Outcome};
use timetravel_engine::api::{
    TypedGridRequest, TypedMeter, TypedTempo, answer_encoded, answer_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

use cases::{MATRIX_SAMPLE_RATES, SEED, SEEDED_COUNT};
use model::{RefRequest, Refusal, estimate, solve};

// ===========================================================================
// The reference model
// ===========================================================================

mod model {
    //! The whole grid, computed the slow and obvious way.
    //!
    //! Every number is a `BigRational`, so nothing here can overflow or round.
    //! Each step is the Functional Design (BR2 to BR4) as plain mathematics:
    //!
    //! * one denominator note is `u = 60 x sampleRate / (tempo x countedNote x
    //!   denominator)` frames, a beat span of `g` notes is `g x u` and a bar is
    //!   `numerator x u`;
    //! * a division `d` is available in a span when `d <= length`;
    //! * the positions of a span are **every** fraction `j/d` of every available
    //!   division, collected in a map (brute force, no merge), so a shared
    //!   position is one map entry holding several divisions;
    //! * the size guard is decided from a closed formula (the number of distinct
    //!   fractions whose denominator divides some available division is the sum
    //!   of Euler's phi over the union of their divisors) and the brute-force
    //!   expansion is checked against it.

    use std::collections::{BTreeMap, BTreeSet};

    use num_rational::BigRational;
    use timetravel_contract::{
        Bar, BeatSpan, BoundaryPoint, Fraction, FramePosition, GridRequest, GridResult,
        MusicalCoordinate, Position, Range, UnavailableSpan, WholeNumber,
    };

    /// The position limit of the contract.
    pub const POSITION_LIMIT: u64 = 200_000;

    /// A request as plain values, already known to be valid.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RefRequest {
        pub tempo_text: String,
        pub note: String,
        pub dotted: bool,
        pub numerator: u64,
        pub denominator: u64,
        pub grouping: Vec<u64>,
        pub sample_rate: u64,
        pub start_bar: u64,
        pub bar_count: u64,
        pub divisions: Vec<u64>,
        pub nearest: bool,
    }

    impl RefRequest {
        /// Reads the plain values out of a decoded wire request.
        pub fn from_wire(request: &GridRequest) -> Self {
            let whole = |number: &WholeNumber| {
                number
                    .to_u64()
                    .expect("a valid request holds small numbers")
            };
            Self {
                tempo_text: request.tempo.value.clone(),
                note: request.tempo.note.clone(),
                dotted: request.tempo.dotted,
                numerator: whole(&request.meter.numerator),
                denominator: whole(&request.meter.denominator),
                grouping: request.beat_grouping.iter().map(whole).collect(),
                sample_rate: whole(&request.sample_rate),
                start_bar: whole(&request.start_bar),
                bar_count: whole(&request.bar_count),
                divisions: request.divisions.iter().map(whole).collect(),
                nearest: request.frame_rounding.as_deref() == Some("nearest"),
            }
        }

        /// Reads a request from its JSON text with the shared decoder.
        pub fn from_json(text: &str) -> Self {
            let request = timetravel_contract::decode_request(text.as_bytes())
                .unwrap_or_else(|error| panic!("not a request: {error:?}: {text}"));
            Self::from_wire(&request)
        }
    }

    /// Why the model refuses a request that is otherwise valid.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Refusal {
        /// More than 200,000 distinct positions (the total saturates at `u64`).
        TooManyPositions { total: u64 },
    }

    // -- helpers ------------------------------------------------------------

    pub fn ratio(numerator: u64, denominator: u64) -> BigRational {
        BigRational::new(i128::from(numerator).into(), i128::from(denominator).into())
    }

    fn whole_text(value: &BigRational) -> String {
        assert!(value.is_integer(), "{value} is not a whole number");
        value.to_integer().to_string()
    }

    fn fraction(value: &BigRational) -> Fraction {
        Fraction {
            numerator: value.numer().to_string(),
            denominator: value.denom().to_string(),
        }
    }

    /// The nearest whole frame; an exact half goes to the later frame.
    fn nearest_text(value: &BigRational) -> String {
        whole_text(&(value + ratio(1, 2)).floor())
    }

    fn boundary(value: &BigRational, nearest: bool) -> BoundaryPoint {
        let floor = value.floor();
        BoundaryPoint {
            frame: whole_text(&floor),
            remainder: fraction(&(value - &floor)),
            nearest_frame: nearest.then(|| nearest_text(value)),
        }
    }

    // -- the timeline -------------------------------------------------------

    /// The exact tempo: the digits over ten to the number of decimal digits, or,
    /// for the contract 0.5 spelling `p/q`, the numerator over the denominator.
    fn tempo_value(text: &str) -> BigRational {
        if let Some((numerator, denominator)) = text.split_once('/') {
            let numerator: i128 = numerator.parse().expect("a numerator of at most 12 digits");
            let denominator: i128 = denominator
                .parse()
                .expect("a denominator of at most 7 digits");
            return BigRational::new(numerator.into(), denominator.into());
        }
        let (whole, decimals) = text.split_once('.').unwrap_or((text, ""));
        let digits: i128 = format!("{whole}{decimals}")
            .parse()
            .expect("tempo digits are at most twelve");
        let decimal_places = u32::try_from(decimals.len()).expect("a few digits");
        BigRational::new(digits.into(), 10_i128.pow(decimal_places).into())
    }

    fn counted_note_value(note: &str, dotted: bool) -> BigRational {
        let base = match note {
            "whole" => 1,
            "half" => 2,
            "quarter" => 4,
            "eighth" => 8,
            "sixteenth" => 16,
            "thirty-second" => 32,
            other => panic!("not a counted note: {other}"),
        };
        let value = ratio(1, base);
        if dotted { value * ratio(3, 2) } else { value }
    }

    pub struct Timeline {
        pub bar_length: BigRational,
        /// Length of each span, in frames.
        pub lengths: Vec<BigRational>,
        /// Start of each span within the bar.
        pub starts: Vec<BigRational>,
    }

    pub fn timeline(request: &RefRequest) -> Timeline {
        let tempo = tempo_value(&request.tempo_text);
        let counted = counted_note_value(&request.note, request.dotted);
        let frames_a_minute = ratio(60, 1) * ratio(request.sample_rate, 1);
        let unit = frames_a_minute / (tempo * counted * ratio(request.denominator, 1));
        let mut lengths = Vec::new();
        let mut starts = Vec::new();
        let mut running = ratio(0, 1);
        for &group in &request.grouping {
            let length = ratio(group, 1) * &unit;
            starts.push(running.clone());
            running += &length;
            lengths.push(length);
        }
        Timeline {
            bar_length: ratio(request.numerator, 1) * unit,
            lengths,
            starts,
        }
    }

    // -- counting (closed formula) and patterns (brute force) ----------------

    fn phi(mut n: u64) -> u64 {
        let mut result = n;
        let mut factor = 2;
        while factor * factor <= n {
            if n.is_multiple_of(factor) {
                while n.is_multiple_of(factor) {
                    n /= factor;
                }
                result -= result / factor;
            }
            factor += 1;
        }
        if n > 1 {
            result -= result / n;
        }
        result
    }

    fn divisors(n: u64) -> Vec<u64> {
        let mut found = Vec::new();
        let mut candidate = 1;
        while candidate * candidate <= n {
            if n.is_multiple_of(candidate) {
                found.push(candidate);
                found.push(n / candidate);
            }
            candidate += 1;
        }
        found
    }

    /// The number of distinct fractions `j/d` in `[0, 1)` over the divisions: a
    /// reduced fraction `p/q` is reached when `q` divides some division, and
    /// there are `phi(q)` reduced fractions with denominator `q`.
    pub fn distinct_fractions(available: &[u64]) -> u64 {
        let denominators: BTreeSet<u64> = available.iter().flat_map(|&d| divisors(d)).collect();
        denominators.into_iter().map(phi).sum()
    }

    fn distinct_sorted(divisions: &[u64]) -> Vec<u64> {
        divisions
            .iter()
            .copied()
            .collect::<BTreeSet<u64>>()
            .into_iter()
            .collect()
    }

    fn available_in(length: &BigRational, divisions: &[u64]) -> Vec<u64> {
        divisions
            .iter()
            .copied()
            .filter(|&d| ratio(d, 1) <= *length)
            .collect()
    }

    /// The number of distinct positions the request would produce.
    pub fn estimate(request: &RefRequest) -> u64 {
        let timeline = timeline(request);
        let divisions = distinct_sorted(&request.divisions);
        let per_bar: u64 = timeline
            .lengths
            .iter()
            .map(|length| distinct_fractions(&available_in(length, &divisions)))
            .fold(0_u64, u64::saturating_add);
        per_bar.saturating_mul(request.bar_count)
    }

    /// The number of unavailable-span entries the request would produce (a
    /// division that does not fit a span), without expanding any position.
    pub fn unavailable_count(request: &RefRequest) -> usize {
        let timeline = timeline(request);
        distinct_sorted(&request.divisions)
            .iter()
            .map(|&d| {
                timeline
                    .lengths
                    .iter()
                    .filter(|length| ratio(d, 1) > **length)
                    .count()
            })
            .sum()
    }

    /// One position of a span's pattern: its fraction, its offset from the start
    /// of the bar and the divisions that reach it.
    struct Entry {
        fraction: BigRational,
        offset: BigRational,
        divisions: Vec<u64>,
    }

    /// Every fraction of every available division, one map entry per exact value.
    fn pattern(start: &BigRational, length: &BigRational, available: &[u64]) -> Vec<Entry> {
        let mut map: BTreeMap<BigRational, Vec<u64>> = BTreeMap::new();
        for &division in available {
            for step in 0..division {
                map.entry(ratio(step, division)).or_default().push(division);
            }
        }
        assert_eq!(
            u64::try_from(map.len()).expect("fits"),
            distinct_fractions(available),
            "the brute-force pattern and the closed formula disagree for {available:?}"
        );
        map.into_iter()
            .map(|(fraction, divisions)| Entry {
                offset: start + &fraction * length,
                fraction,
                divisions,
            })
            .collect()
    }

    // -- the grid -----------------------------------------------------------

    fn position(
        request: &RefRequest,
        bar: u64,
        span: usize,
        bar_start: &BigRational,
        entry: &Entry,
    ) -> Position {
        let time = bar_start + &entry.offset;
        let floor = time.floor();
        let remainder = &time - &floor;
        let mut frames = vec![whole_text(&floor)];
        if remainder != ratio(0, 1) {
            frames.push(whole_text(&(&floor + ratio(1, 1))));
        }
        Position {
            coordinate: MusicalCoordinate {
                bar: i64::try_from(bar).expect("a bar"),
                span: u64::try_from(span + 1).expect("small"),
                fraction: fraction(&entry.fraction),
            },
            time: FramePosition {
                frame: whole_text(&floor),
                remainder: fraction(&remainder),
            },
            elapsed_seconds: fraction(&(&time / ratio(request.sample_rate, 1))),
            frames,
            nearest_frame: request.nearest.then(|| nearest_text(&time)),
            divisions: entry.divisions.clone(),
        }
    }

    fn ruler(request: &RefRequest, timeline: &Timeline) -> Vec<Bar> {
        let nearest = request.nearest;
        (request.start_bar..request.start_bar + request.bar_count)
            .map(|bar| {
                let bar_start = ratio(bar - 1, 1) * &timeline.bar_length;
                let beat_spans = timeline
                    .starts
                    .iter()
                    .zip(&timeline.lengths)
                    .enumerate()
                    .map(|(index, (start, length))| {
                        let from = &bar_start + start;
                        BeatSpan {
                            span: u64::try_from(index + 1).expect("small"),
                            start: boundary(&from, nearest),
                            end: boundary(&(&from + length), nearest),
                        }
                    })
                    .collect();
                Bar {
                    bar: i64::try_from(bar).expect("a bar"),
                    start: boundary(&bar_start, nearest),
                    end: boundary(&(&bar_start + &timeline.bar_length), nearest),
                    beat_spans,
                }
            })
            .collect()
    }

    fn range(request: &RefRequest, timeline: &Timeline) -> Range {
        let start = ratio(request.start_bar - 1, 1) * &timeline.bar_length;
        let end = ratio(request.start_bar - 1 + request.bar_count, 1) * &timeline.bar_length;
        let first = start.ceil();
        let last = end.ceil();
        Range {
            start_bar: i64::try_from(request.start_bar).expect("a bar"),
            bar_count: request.bar_count,
            first_frame: whole_text(&first),
            end_frame_exclusive: whole_text(&last),
            frame_count: whole_text(&(&last - &first)),
        }
    }

    /// Computes the whole grid, or refuses it when it would exceed the position
    /// limit (decided from the closed formula before any position is built).
    pub fn solve(request: &RefRequest) -> Result<GridResult, Refusal> {
        let timeline = timeline(request);
        let divisions = distinct_sorted(&request.divisions);

        let total = estimate(request);
        if total > POSITION_LIMIT {
            return Err(Refusal::TooManyPositions { total });
        }

        let patterns: Vec<Vec<Entry>> = timeline
            .starts
            .iter()
            .zip(&timeline.lengths)
            .map(|(start, length)| pattern(start, length, &available_in(length, &divisions)))
            .collect();

        let mut positions = Vec::new();
        for bar in request.start_bar..request.start_bar + request.bar_count {
            let bar_start = ratio(bar - 1, 1) * &timeline.bar_length;
            for (span, entries) in patterns.iter().enumerate() {
                for entry in entries {
                    positions.push(position(request, bar, span, &bar_start, entry));
                }
            }
        }
        assert_eq!(
            u64::try_from(positions.len()).expect("fits"),
            total,
            "the expansion and the closed formula disagree"
        );

        // Unavailable spans: per division ascending, per span number ascending.
        let mut unavailable_spans = Vec::new();
        for &division in &divisions {
            for (index, length) in timeline.lengths.iter().enumerate() {
                if ratio(division, 1) > *length {
                    unavailable_spans.push(UnavailableSpan {
                        division,
                        span: u64::try_from(index + 1).expect("small"),
                        first_bar: None,
                        last_bar: None,
                        reason: "step-shorter-than-one-frame".to_owned(),
                        frames_per_step: fraction(&(length / ratio(division, 1))),
                    });
                }
            }
        }

        Ok(GridResult {
            version: "0.1".to_owned(),
            range: range(request, &timeline),
            bars: ruler(request, &timeline),
            positions,
            unavailable_spans,
        })
    }
}

// ===========================================================================
// The shared cases: worked examples, the NFR2 matrix and the seeded set
// ===========================================================================

mod cases {
    //! The cases, and the files they are written to (`fixtures/matrix/`).

    use super::model::{self, RefRequest};

    /// The seed of the seeded set ("GRIDMATR" in ASCII).
    pub const SEED: u64 = 0x4752_4944_4D41_5452;
    /// The number of requests in the seeded set.
    pub const SEEDED_COUNT: usize = 400;
    /// The sample rates of the NFR2 matrix.
    pub const MATRIX_SAMPLE_RATES: [u64; 5] = [44_100, 48_000, 88_200, 96_000, 192_000];
    /// The tempos of the NFR2 matrix (counted notes a minute), fractional ones
    /// included, up to the most digits a tempo may have after the point.
    pub const MATRIX_TEMPOS: [&str; 10] = [
        "20",
        "33.5",
        "60",
        "87.5",
        "120",
        "133.3",
        "174.25",
        "240",
        "400",
        "399.999999",
    ];
    const MATRIX_DIVISION_SETS: [&[u64]; 5] = [
        &[2, 3, 4, 5, 6, 7],
        &[1, 8, 9, 10, 12],
        &[5, 6, 7, 11],
        &[3, 16, 24, 32],
        &[2, 13, 17],
    ];

    /// The command that rewrites the shared data.
    pub const COMMAND: &str = "cargo test -p timetravel-engine --test reference_model -- --ignored regenerate_matrix_files";

    fn list(values: &[u64]) -> String {
        let parts: Vec<String> = values.iter().map(ToString::to_string).collect();
        format!("[{}]", parts.join(","))
    }

    impl RefRequest {
        /// The contract's request, compact, in the contract's field order; the
        /// dot only when set and the rounding only when requested.
        pub fn to_json(&self) -> String {
            let dotted = if self.dotted { ",\"dotted\":true" } else { "" };
            let rounding = if self.nearest {
                ",\"frameRounding\":\"nearest\""
            } else {
                ""
            };
            format!(
                "{{\"version\":\"0.1\",\"tempo\":{{\"value\":\"{}\",\"note\":\"{}\"{dotted}}},\"meter\":{{\"numerator\":{},\"denominator\":{}}},\"beatGrouping\":{},\"sampleRate\":{},\"startBar\":{},\"barCount\":{},\"divisions\":{}{rounding}}}",
                self.tempo_text,
                self.note,
                self.numerator,
                self.denominator,
                list(&self.grouping),
                self.sample_rate,
                self.start_bar,
                self.bar_count,
                list(&self.divisions),
            )
        }
    }

    /// 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz, bar 1 alone, no divisions.
    pub fn base() -> RefRequest {
        RefRequest {
            tempo_text: "120".to_owned(),
            note: "quarter".to_owned(),
            dotted: false,
            numerator: 4,
            denominator: 4,
            grouping: vec![1, 1, 1, 1],
            sample_rate: 48_000,
            start_bar: 1,
            bar_count: 1,
            divisions: Vec::new(),
            nearest: false,
        }
    }

    /// The worked examples of the Functional Design (S1 to S20) as requests.
    pub fn worked_examples() -> Vec<(&'static str, RefRequest)> {
        let at_128 = || RefRequest {
            tempo_text: "128".to_owned(),
            sample_rate: 44_100,
            divisions: vec![5, 7],
            nearest: true,
            ..base()
        };
        vec![
            (
                "viewer-two-bars-divisions-2-to-6",
                RefRequest {
                    bar_count: 2,
                    divisions: vec![2, 3, 4, 5, 6],
                    ..base()
                },
            ),
            (
                "one-bar-divisions-5-6-nearest",
                RefRequest {
                    divisions: vec![5, 6],
                    nearest: true,
                    ..base()
                },
            ),
            (
                "bars-5-to-8",
                RefRequest {
                    start_bar: 5,
                    bar_count: 4,
                    divisions: vec![2, 3],
                    ..base()
                },
            ),
            (
                "bar-5-alone",
                RefRequest {
                    start_bar: 5,
                    divisions: vec![2, 3],
                    ..base()
                },
            ),
            ("adjacent-128-bpm-bar-1", at_128()),
            (
                "adjacent-128-bpm-bar-2",
                RefRequest {
                    start_bar: 2,
                    ..at_128()
                },
            ),
            (
                "adjacent-128-bpm-bars-1-to-2",
                RefRequest {
                    bar_count: 2,
                    ..at_128()
                },
            ),
            (
                "one-seventh-of-a-beat-and-nearest",
                RefRequest {
                    divisions: vec![7],
                    nearest: true,
                    ..base()
                },
            ),
            (
                "shared-half-beat-divisions-2-4-6",
                RefRequest {
                    bar_count: 2,
                    divisions: vec![2, 4, 6],
                    ..base()
                },
            ),
            (
                "seven-eight-2-2-3-division-30000",
                RefRequest {
                    numerator: 7,
                    denominator: 8,
                    grouping: vec![2, 2, 3],
                    divisions: vec![3, 30_000],
                    ..base()
                },
            ),
            (
                "six-eight-3-3-dotted-quarter",
                RefRequest {
                    dotted: true,
                    numerator: 6,
                    denominator: 8,
                    grouping: vec![3, 3],
                    divisions: vec![2, 3, 4],
                    ..base()
                },
            ),
            (
                "step-of-exactly-one-frame",
                RefRequest {
                    numerator: 1,
                    denominator: 32,
                    grouping: vec![1],
                    divisions: vec![3_000, 3_001],
                    ..base()
                },
            ),
            (
                "fractional-span-length-edge",
                RefRequest {
                    tempo_text: "400".to_owned(),
                    sample_rate: 44_100,
                    numerator: 1,
                    denominator: 8,
                    grouping: vec![1],
                    divisions: vec![3_307, 3_308],
                    ..base()
                },
            ),
            (
                "fractional-tempo-133-3",
                RefRequest {
                    tempo_text: "133.3".to_owned(),
                    bar_count: 2,
                    divisions: vec![3, 5],
                    ..base()
                },
            ),
            (
                "one-over-one-meter",
                RefRequest {
                    numerator: 1,
                    denominator: 1,
                    grouping: vec![1],
                    divisions: vec![2, 3],
                    ..base()
                },
            ),
            (
                "thirty-two-over-thirty-two-all-ones",
                RefRequest {
                    tempo_text: "60".to_owned(),
                    note: "thirty-second".to_owned(),
                    numerator: 32,
                    denominator: 32,
                    grouping: vec![1; 32],
                    divisions: vec![2, 3],
                    nearest: true,
                    ..base()
                },
            ),
            (
                "dotted-whole-note-tempo",
                RefRequest {
                    tempo_text: "45".to_owned(),
                    note: "whole".to_owned(),
                    dotted: true,
                    numerator: 3,
                    denominator: 2,
                    grouping: vec![3],
                    bar_count: 3,
                    divisions: vec![4, 5],
                    ..base()
                },
            ),
            (
                "largest-range-no-divisions",
                RefRequest {
                    start_bar: 1_000_000,
                    bar_count: 10_000,
                    ..base()
                },
            ),
        ]
    }

    /// The full NFR2 matrix: five sample rates, ten tempos (20 to 400, fractional
    /// ones included), two places in the timeline (the origin and hundreds of
    /// bars in) and four meters (4/4, 3/4, 6/8 3+3 with a dotted-quarter tempo,
    /// 7/8 2+2+3). The division set rotates and every other case asks for
    /// `nearest`. 5 x 10 x 2 x 4 = 400 requests.
    pub fn matrix() -> Vec<RefRequest> {
        let meters: [(bool, u64, u64, &[u64]); 4] = [
            (false, 4, 4, &[1, 1, 1, 1]),
            (false, 3, 4, &[1, 1, 1]),
            (true, 6, 8, &[3, 3]),
            (false, 7, 8, &[2, 2, 3]),
        ];
        let places: [(u64, u64); 2] = [(1, 2), (341, 3)];
        let mut requests = Vec::new();
        for sample_rate in MATRIX_SAMPLE_RATES {
            for tempo in MATRIX_TEMPOS {
                for (start_bar, bar_count) in places {
                    for (dotted, numerator, denominator, grouping) in meters {
                        let index = requests.len();
                        requests.push(RefRequest {
                            tempo_text: tempo.to_owned(),
                            dotted,
                            numerator,
                            denominator,
                            grouping: grouping.to_vec(),
                            sample_rate,
                            start_bar,
                            bar_count,
                            divisions: MATRIX_DIVISION_SETS[index % MATRIX_DIVISION_SETS.len()]
                                .to_vec(),
                            nearest: index % 2 == 0,
                            ..base()
                        });
                    }
                }
            }
        }
        requests
    }

    // -- the seeded set -----------------------------------------------------

    /// SplitMix64: a tiny generator with a fixed output for a seed.
    pub struct Rng(u64);

    impl Rng {
        pub const fn new(seed: u64) -> Self {
            Self(seed)
        }

        pub fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        pub fn below(&mut self, bound: u64) -> u64 {
            self.next_u64() % bound
        }

        /// A value in `low..=high`.
        pub fn between(&mut self, low: u64, high: u64) -> u64 {
            low + self.below(high - low + 1)
        }

        fn pick<T: Copy>(&mut self, items: &[T]) -> T {
            let index = usize::try_from(self.below(items.len() as u64)).expect("small");
            items[index]
        }
    }

    /// `count` decimal digits whose last one is not zero, so the value has
    /// exactly that many decimal places and is never zero.
    fn decimal_digits(rng: &mut Rng, count: u64) -> String {
        let mut digits = String::new();
        for place in 1..=count {
            let digit = if place == count {
                rng.between(1, 9)
            } else {
                rng.below(10)
            };
            digits.push_str(&digit.to_string());
        }
        digits
    }

    fn tempo_text(rng: &mut Rng) -> String {
        match rng.below(6) {
            0 => rng.between(20, 400).to_string(),
            1 => {
                let whole = rng.between(1, 999);
                let places = rng.between(1, 3);
                format!("{whole}.{}", decimal_digits(rng, places))
            }
            2 => rng.between(1, 999_999).to_string(),
            3 => {
                let places = rng.between(1, 6);
                format!("0.{}", decimal_digits(rng, places))
            }
            4 => {
                let whole = rng.between(1, 999);
                let places = rng.below(7);
                let padded = format!("{whole:06}");
                if places == 0 {
                    padded
                } else {
                    format!("{padded}.{}", decimal_digits(rng, places))
                }
            }
            _ => {
                let whole = rng.between(1, 500);
                format!("{whole}.{}", decimal_digits(rng, 6))
            }
        }
    }

    fn composition(rng: &mut Rng, total: u64) -> Vec<u64> {
        let mut left = total;
        let mut parts = Vec::new();
        while left > 0 {
            let cap = if rng.below(3) == 0 { left } else { left.min(4) };
            let part = rng.between(1, cap);
            parts.push(part);
            left -= part;
        }
        parts
    }

    fn division_list(rng: &mut Rng) -> Vec<u64> {
        let length = match rng.below(10) {
            0 => 0,
            1..=6 => rng.between(1, 6),
            7 | 8 => rng.between(1, 10),
            _ => rng.between(11, 64),
        };
        (0..length)
            .map(|_| match rng.below(8) {
                0..=4 => rng.between(1, 24),
                5 => rng.between(1, 300),
                6 => rng.between(1, 5_000),
                _ => rng.between(1, 1_000_000),
            })
            .collect()
    }

    fn seeded_request(rng: &mut Rng) -> RefRequest {
        const NOTES: [&str; 6] = [
            "whole",
            "half",
            "quarter",
            "eighth",
            "sixteenth",
            "thirty-second",
        ];
        const RATES: [u64; 12] = [
            1, 2, 7, 8_000, 11_025, 22_050, 32_000, 44_100, 48_000, 96_000, 192_000, 1_000_000,
        ];
        let numerator = rng.between(1, 32);
        let sample_rate = match rng.below(3) {
            0 => rng.pick(&RATES),
            1 => rng.between(1, 200_000),
            _ => rng.between(1, 1_000_000),
        };
        let start_bar = match rng.below(10) {
            0..=3 => 1,
            4..=7 => rng.between(2, 40),
            8 => rng.between(41, 2_000),
            _ => rng.between(2_001, 1_000_000),
        };
        let bar_count = match rng.below(10) {
            0..=5 => rng.between(1, 3),
            6..=8 => rng.between(4, 8),
            _ => rng.between(9, 40),
        };
        let mut request = RefRequest {
            tempo_text: tempo_text(rng),
            note: rng.pick(&NOTES).to_owned(),
            dotted: rng.below(2) == 0,
            numerator,
            denominator: rng.pick(&[1, 2, 4, 8, 16, 32]),
            grouping: composition(rng, numerator),
            sample_rate,
            start_bar,
            bar_count,
            divisions: division_list(rng),
            nearest: rng.below(2) == 0,
        };
        // Keep the model's brute force quick: most requests stay under 3,000
        // positions and one in ten under 12,000. Drop the largest division until
        // they do (the model's own closed count decides).
        let budget = if rng.below(10) == 0 { 12_000 } else { 3_000 };
        while model::estimate(&request) > budget {
            let Some(&largest) = request.divisions.iter().max() else {
                break;
            };
            request.divisions.retain(|&d| d != largest);
        }
        request
    }

    /// The seeded set: `count` valid requests for `seed`, the same every time.
    pub fn seeded(seed: u64, count: usize) -> Vec<RefRequest> {
        let mut rng = Rng::new(seed);
        (0..count).map(|_| seeded_request(&mut rng)).collect()
    }

    /// Requests that are valid but too large: refused by the position guard
    /// before any position is built (`limit-exceeded`, `positions`).
    pub fn refused() -> Vec<RefRequest> {
        vec![
            // A beat of 48,000 frames at 96 kHz: division 30,000 over two bars of
            // four spans is 4 x 30,000 x 2 = 240,000 positions.
            RefRequest {
                sample_rate: 96_000,
                bar_count: 2,
                divisions: vec![30_000],
                ..base()
            },
            // The combined pair: 10,000 bars of 4/4 with division 6 is 240,000
            // (division 5 is exactly 200,000, accepted, and is tested by the
            // generator tests rather than expanded here).
            RefRequest {
                bar_count: 10_000,
                divisions: vec![6],
                ..base()
            },
            // The finest division of the contract over a long span: at one beat a
            // minute every span of 7/8 is millions of frames, so division
            // 1,000,000 is available in all three.
            RefRequest {
                tempo_text: "1".to_owned(),
                sample_rate: 192_000,
                numerator: 7,
                denominator: 8,
                grouping: vec![2, 2, 3],
                divisions: vec![1_000_000],
                ..base()
            },
        ]
    }

    // -- the files ----------------------------------------------------------

    /// One named group of requests in `requests.jsonl`.
    pub struct Section {
        pub name: &'static str,
        pub about: &'static str,
        pub expect: &'static str,
        pub requests: Vec<RefRequest>,
    }

    pub fn sections() -> Vec<Section> {
        vec![
            Section {
                name: "worked-examples",
                about: "the worked examples of the Functional Design: the viewer request, bars 5 to 8 and bar 5 alone, the 128 BPM adjacent-range example, one seventh of a beat, the 7/8 2+2+3 division 30,000 case, 6/8 3+3 with a dotted-quarter tempo, a step of exactly one frame, the meter limits, a fractional tempo and the largest range",
                expect: "grid-result",
                requests: cases_of(worked_examples()),
            },
            Section {
                name: "nfr2-matrix",
                about: "sample rates 44.1, 48, 88.2, 96 and 192 kHz x ten tempos from 20 to 400 BPM (fractional ones included) x the origin and hundreds of bars in x 4/4, 3/4, 6/8 3+3 dotted-quarter and 7/8 2+2+3; the division set rotates and every other request asks for nearest",
                expect: "grid-result",
                requests: matrix(),
            },
            Section {
                name: "seeded",
                about: "valid requests drawn at random from the seed: any tempo within the digit limits, any counted note with or without the dot, meters 1/1 to 32/32 with any grouping, any sample rate, start bars up to 1,000,000, up to 40 bars and up to 64 divisions with repeats",
                expect: "grid-result",
                requests: seeded(SEED, SEEDED_COUNT),
            },
            Section {
                name: "deliberately-refused",
                about: "valid requests whose result would exceed 200,000 positions",
                expect: "error:limit-exceeded limit=positions",
                requests: refused(),
            },
        ]
    }

    fn cases_of(named: Vec<(&'static str, RefRequest)>) -> Vec<RefRequest> {
        named.into_iter().map(|(_, request)| request).collect()
    }

    /// The text of `requests.jsonl`: one request per line.
    pub fn requests_jsonl() -> String {
        let mut text = String::new();
        for section in sections() {
            for request in &section.requests {
                text.push_str(&request.to_json());
                text.push('\n');
            }
        }
        text
    }

    /// The text of `manifest.json`.
    pub fn manifest_json() -> String {
        let requests = requests_jsonl();
        let sections = sections();
        let total: usize = sections.iter().map(|section| section.requests.len()).sum();
        let mut first_line = 1;
        let mut entries = Vec::new();
        for section in &sections {
            entries.push(format!(
                "    {{\"name\": \"{}\", \"firstLine\": {first_line}, \"lines\": {}, \"expect\": \"{}\", \"about\": \"{}\"}}",
                section.name,
                section.requests.len(),
                section.expect,
                section.about,
            ));
            first_line += section.requests.len();
        }
        format!(
            "{{\n  \"format\": \"timetravel-matrix/1\",\n  \"about\": \"Shared cases for the library, the command line tool and the browser bridge (NFR2.5). One contract request per line, compact JSON in the contract's field order. Expected outputs are not stored: run each line through the library, the CLI and the bridge and compare the three outputs byte for byte (the library is the comparison point). U2's own tests compare the library with an independent reference model.\",\n  \"requestsFile\": \"requests.jsonl\",\n  \"requestForm\": \"one contract request (version 0.1) per line\",\n  \"generator\": {{\"source\": \"crates/timetravel-engine/tests/reference_model.rs (module cases)\", \"rng\": \"splitmix64\", \"seed\": \"0x{SEED:016x}\", \"command\": \"{}\", \"check\": \"the test matrix_files_match_the_generator fails when a committed file differs from what the generator writes\"}},\n  \"totals\": {{\"requests\": {total}, \"requestsFileBytes\": {}, \"seededCount\": {SEEDED_COUNT}}},\n  \"sections\": [\n{}\n  ],\n  \"refused\": \"the lines of the section deliberately-refused are valid requests whose result would exceed 200,000 positions; every other line is answered with a grid result\"\n}}\n",
            COMMAND,
            requests.len(),
            entries.join(",\n"),
        )
    }

    /// Whether the model estimates this request under the position limit.
    pub fn within_limit(request: &RefRequest) -> bool {
        model::estimate(request) <= model::POSITION_LIMIT
    }
}

// ===========================================================================
// The recorded examples: the small grid fixtures U4 adds to fixtures/grid/
// ===========================================================================

mod recorded {
    //! The twelve small recorded examples of rule BR1.2 and how they are written
    //! (BR1.3): the `expected` result of each is computed by the independent
    //! model above, never by the engine under test.
    //!
    //! The four U1 examples are not in this list: they are frozen by digest and
    //! never rewritten. Divisions 24,000 and 24,001 are not recorded either: the
    //! eligible result is about 25 MB (BR3.4), so they are compared with the model
    //! at run time instead.

    use timetravel_contract::fixtures::parse_grid_fixture;
    use timetravel_contract::{
        Bar, BeatSpan, BoundaryPoint, Fraction, Outcome, Position, Range, UnavailableSpan,
    };

    use super::cases;
    use super::model::{RefRequest, solve};

    /// The command that writes the recorded files into `fixtures/grid/`.
    pub const COMMAND: &str = "cargo test -p timetravel-engine --test reference_model -- --ignored --exact regenerate_recorded_examples";

    /// The largest an added file may be, in bytes (BR1.2).
    pub const SIZE_LIMIT: usize = 60_000;

    /// One recorded example to write: its name (also its file name), what it
    /// shows, and the request.
    pub struct Example {
        pub name: &'static str,
        pub description: &'static str,
        pub request: RefRequest,
    }

    /// The same request without frame rounding.
    fn plain(request: RefRequest) -> RefRequest {
        RefRequest {
            nearest: false,
            ..request
        }
    }

    /// The twelve examples. Each request is the same-named worked example of the
    /// matrix where one exists, so the matrix and the records name the same
    /// requests; the 128 BPM pair is written with and without `nearest`.
    pub fn examples() -> Vec<Example> {
        let worked = super::example;
        vec![
            Example {
                name: "bars-5-to-8",
                description: "Bars 5 to 8 at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz with divisions 2 and 3. The range is frames 384,000 to 767,999: firstFrame 384,000 and endFrameExclusive 768,000.",
                request: worked("bars-5-to-8"),
            },
            Example {
                name: "bar-5-alone",
                description: "Bar 5 alone at 120 quarter-note BPM, 4/4 grouped 1+1+1+1 and 48 kHz with divisions 2 and 3: the same bar as inside bars 5 to 8, starting at frame 384,000.",
                request: worked("bar-5-alone"),
            },
            Example {
                name: "adjacent-128-bpm-bar-1",
                description: "Bar 1 at 128 quarter-note BPM, 4/4 and 44.1 kHz with divisions 5 and 7, without frame rounding. A bar is 82,687.5 frames, so the bar ends at frame 82,687 with remainder 1/2 and its range ends (exclusive) at frame 82,688, where bar 2 begins.",
                request: plain(worked("adjacent-128-bpm-bar-1")),
            },
            Example {
                name: "adjacent-128-bpm-bar-1-nearest",
                description: "The same request as adjacent-128-bpm-bar-1 with frameRounding nearest: the bar boundary at 82,687.5 frames has nearestFrame 82,688 (an exact half rounds up).",
                request: worked("adjacent-128-bpm-bar-1"),
            },
            Example {
                name: "adjacent-128-bpm-bar-2",
                description: "Bar 2 at 128 quarter-note BPM, 4/4 and 44.1 kHz with divisions 5 and 7, without frame rounding. Its range starts at frame 82,688, exactly where bar 1's range ends, and its first point is frame 82,687 with remainder 1/2 (the half frame).",
                request: plain(worked("adjacent-128-bpm-bar-2")),
            },
            Example {
                name: "adjacent-128-bpm-bar-2-nearest",
                description: "The same request as adjacent-128-bpm-bar-2 with frameRounding nearest: its first point has nearestFrame 82,688, the same frame as the end of bar 1, so the two bars meet with no gap and no overlap.",
                request: worked("adjacent-128-bpm-bar-2"),
            },
            Example {
                name: "one-seventh-of-a-beat-and-nearest",
                description: "One bar at 120 quarter-note BPM, 4/4 and 48 kHz with division 7 and frameRounding nearest. One seventh of a beat is 24,000/7 frames: frame 3,428 with remainder 4/7, and nearestFrame 3,429.",
                request: worked("one-seventh-of-a-beat-and-nearest"),
            },
            Example {
                name: "six-eight-3-3-dotted-quarter",
                description: "One bar of 6/8 grouped 3+3 at 120 dotted-quarter BPM and 48 kHz with divisions 2, 3 and 4: two beat spans of 24,000 frames each.",
                request: worked("six-eight-3-3-dotted-quarter"),
            },
            Example {
                name: "meter-3-4-divisions-2-3",
                description: "Two bars of 3/4 grouped 1+1+1 at 120 quarter-note BPM and 48 kHz with divisions 2 and 3: three beat spans of 24,000 frames in each bar.",
                request: RefRequest {
                    numerator: 3,
                    denominator: 4,
                    grouping: vec![1, 1, 1],
                    bar_count: 2,
                    divisions: vec![2, 3],
                    ..cases::base()
                },
            },
            Example {
                name: "meter-7-8-2-2-3-divisions-2-3",
                description: "One bar of 7/8 grouped 2+2+3 at 120 quarter-note BPM and 48 kHz with divisions 2 and 3: beat spans of 24,000, 24,000 and 36,000 frames.",
                request: RefRequest {
                    numerator: 7,
                    denominator: 8,
                    grouping: vec![2, 2, 3],
                    divisions: vec![2, 3],
                    ..cases::base()
                },
            },
            Example {
                name: "fractional-tempo-133-3",
                description: "Two bars at 133.3 quarter-note BPM, 4/4 and 48 kHz with divisions 3 and 5: a fractional tempo, so most frame positions carry an exact remainder.",
                request: worked("fractional-tempo-133-3"),
            },
            Example {
                name: "one-bar-no-divisions",
                description: "One bar at 120 quarter-note BPM, 4/4 and 48 kHz with an empty list of divisions: the ruler of bars and beat spans only.",
                request: cases::base(),
            },
        ]
    }

    // -- the writer (BR1.3) ---------------------------------------------------
    //
    // Written by hand, one small function per part of the contract's result, in
    // the contract's field order, so that the layout is fixed by this file and
    // nothing here asks the engine (or the contract's own writer) for a byte.
    // The layout is the one of the four U1 files: the four C4 properties on a
    // line each, the request compact, and the result with one bar, beat span,
    // position and unavailable span to a line.

    /// A JSON string literal. The names and descriptions are plain printable
    /// text, so only the quote and the backslash are escaped; anything else is a
    /// mistake in the example and stops the writer.
    pub fn json_string(text: &str) -> String {
        let mut written = String::with_capacity(text.len() + 2);
        written.push('"');
        for character in text.chars() {
            assert!(
                character == ' ' || character.is_ascii_graphic(),
                "not plain printable text: {text:?}"
            );
            if character == '"' || character == '\\' {
                written.push('\\');
            }
            written.push(character);
        }
        written.push('"');
        written
    }

    fn fraction(value: &Fraction) -> String {
        format!(
            "{{\"numerator\":\"{}\",\"denominator\":\"{}\"}}",
            value.numerator, value.denominator
        )
    }

    /// `,"nearestFrame":"..."` when the frame was asked for, else nothing.
    fn nearest(frame: Option<&String>) -> String {
        frame.map_or_else(String::new, |frame| {
            format!(",\"nearestFrame\":\"{frame}\"")
        })
    }

    fn boundary(point: &BoundaryPoint) -> String {
        format!(
            "{{\"frame\":\"{}\",\"remainder\":{}{}}}",
            point.frame,
            fraction(&point.remainder),
            nearest(point.nearest_frame.as_ref())
        )
    }

    fn range(range: &Range) -> String {
        format!(
            "{{\"startBar\":{},\"barCount\":{},\"firstFrame\":\"{}\",\"endFrameExclusive\":\"{}\",\"frameCount\":\"{}\"}}",
            range.start_bar,
            range.bar_count,
            range.first_frame,
            range.end_frame_exclusive,
            range.frame_count
        )
    }

    fn beat_span(span: &BeatSpan) -> String {
        format!(
            "{{\"span\":{},\"start\":{},\"end\":{}}}",
            span.span,
            boundary(&span.start),
            boundary(&span.end)
        )
    }

    /// One bar over several lines, as the U1 files lay it out.
    fn bar(bar: &Bar) -> String {
        let spans: Vec<String> = bar
            .beat_spans
            .iter()
            .map(|span| format!("         {}", beat_span(span)))
            .collect();
        format!(
            "      {{\"bar\":{},\n       \"start\":{},\n       \"end\":{},\n       \"beatSpans\":[\n{}\n       ]}}",
            bar.bar,
            boundary(&bar.start),
            boundary(&bar.end),
            spans.join(",\n")
        )
    }

    fn position(position: &Position) -> String {
        let coordinate = &position.coordinate;
        let frames: Vec<String> = position
            .frames
            .iter()
            .map(|frame| format!("\"{frame}\""))
            .collect();
        let divisions: Vec<String> = position.divisions.iter().map(u64::to_string).collect();
        format!(
            "      {{\"coordinate\":{{\"bar\":{},\"span\":{},\"fraction\":{}}},\"time\":{{\"frame\":\"{}\",\"remainder\":{}}},\"elapsedSeconds\":{},\"frames\":[{}]{},\"divisions\":[{}]}}",
            coordinate.bar,
            coordinate.span,
            fraction(&coordinate.fraction),
            position.time.frame,
            fraction(&position.time.remainder),
            fraction(&position.elapsed_seconds),
            frames.join(","),
            nearest(position.nearest_frame.as_ref()),
            divisions.join(",")
        )
    }

    fn unavailable(span: &UnavailableSpan) -> String {
        format!(
            "      {{\"division\":{},\"span\":{},\"reason\":{},\"framesPerStep\":{}}}",
            span.division,
            span.span,
            json_string(&span.reason),
            fraction(&span.frames_per_step)
        )
    }

    /// `"key": [` with the lines between, `]` closing; `[]` when there are none.
    fn list(key: &str, lines: &[String], last: bool) -> String {
        let comma = if last { "" } else { "," };
        if lines.is_empty() {
            return format!("    \"{key}\": []{comma}\n");
        }
        format!("    \"{key}\": [\n{}\n    ]{comma}\n", lines.join(",\n"))
    }

    /// The text of one recorded file: the contract's C4 shape, written the same
    /// way every time (a fixed layout, a trailing newline, no timestamp). The
    /// result is the independent model's answer to the example's request.
    pub fn render(example: &Example) -> String {
        render_as(example, "0.1", &example.request.to_json())
    }

    /// The same file for a request sent under another contract version: the
    /// request text is the one given and the result carries that version (a 0.2
    /// grid request is a 0.1 request with the new version string).
    pub fn render_as(example: &Example, version: &str, request_text: &str) -> String {
        let mut result = solve(&example.request).unwrap_or_else(|refusal| {
            panic!("{}: the model refused it: {refusal:?}", example.name)
        });
        result.version = version.to_owned();
        let bars: Vec<String> = result.bars.iter().map(bar).collect();
        let positions: Vec<String> = result.positions.iter().map(position).collect();
        let spans: Vec<String> = result.unavailable_spans.iter().map(unavailable).collect();
        let text = format!(
            "{{\n  \"name\": {},\n  \"description\": {},\n  \"request\": {},\n  \"expected\": {{\n    \"kind\": \"grid-result\",\n    \"version\": {},\n    \"range\": {},\n{}{}{}  }}\n}}\n",
            json_string(example.name),
            json_string(example.description),
            request_text,
            json_string(&result.version),
            range(&result.range),
            list("bars", &bars, false),
            list("positions", &positions, false),
            list("unavailableSpans", &spans, true),
        );
        // The hand-written layout must say exactly what the model computed, and
        // the file must be a fixture of the contract's C4 shape.
        let read = parse_grid_fixture(&text).unwrap_or_else(|error| {
            panic!(
                "{}: the writer's text is not a fixture: {error:?}",
                example.name
            )
        });
        assert_eq!(read.name, example.name);
        assert_eq!(read.request, request_text);
        assert!(
            read.expected == Outcome::GridResult(result),
            "{}: the writer's text does not hold the model's result",
            example.name
        );
        text
    }
}

// ===========================================================================
// Comparison helpers
// ===========================================================================

fn typed(request: &RefRequest) -> TypedGridRequest {
    let note = match request.note.as_str() {
        "whole" => CountedNote::Whole,
        "half" => CountedNote::Half,
        "quarter" => CountedNote::Quarter,
        "eighth" => CountedNote::Eighth,
        "sixteenth" => CountedNote::Sixteenth,
        "thirty-second" => CountedNote::ThirtySecond,
        other => panic!("not a counted note: {other}"),
    };
    TypedGridRequest {
        version: "0.1".to_owned(),
        changes: Vec::new(),
        tempo: TypedTempo {
            value: request.tempo_text.clone(),
            note,
            dotted: request.dotted,
        },
        meter: TypedMeter {
            numerator: request.numerator,
            denominator: request.denominator,
        },
        beat_grouping: request.grouping.clone(),
        sample_rate: request.sample_rate,
        start_bar: i64::try_from(request.start_bar).expect("a bar"),
        bar_count: request.bar_count,
        divisions: request.divisions.clone(),
        frame_rounding: if request.nearest {
            FrameRounding::Nearest
        } else {
            FrameRounding::Off
        },
    }
}

/// The first place two results differ, described briefly (a whole result can be
/// megabytes), or `None` when they are equal.
fn first_difference(engine: &GridResult, model: &GridResult) -> Option<String> {
    if engine.version != model.version {
        return Some(format!(
            "version: engine {} model {}",
            engine.version, model.version
        ));
    }
    if engine.range != model.range {
        return Some(format!(
            "range: engine {:?} model {:?}",
            engine.range, model.range
        ));
    }
    if engine.bars.len() != model.bars.len() {
        return Some(format!(
            "bar count: engine {} model {}",
            engine.bars.len(),
            model.bars.len()
        ));
    }
    for (index, (a, b)) in engine.bars.iter().zip(&model.bars).enumerate() {
        if a != b {
            return Some(format!("bars[{index}]: engine {a:?} model {b:?}"));
        }
    }
    if engine.positions.len() != model.positions.len() {
        return Some(format!(
            "position count: engine {} model {}",
            engine.positions.len(),
            model.positions.len()
        ));
    }
    for (index, (a, b)) in engine.positions.iter().zip(&model.positions).enumerate() {
        if a != b {
            return Some(format!("positions[{index}]: engine {a:?} model {b:?}"));
        }
    }
    if engine.unavailable_spans != model.unavailable_spans {
        return Some(format!(
            "unavailableSpans: engine {:?} model {:?}",
            engine.unavailable_spans, model.unavailable_spans
        ));
    }
    None
}

fn limit_name(error: &ContractError) -> Option<&str> {
    error.limit.as_ref().map(|limit| limit.name.as_str())
}

/// Runs one request through both engine paths and the model. `label` names the
/// case (with the seed for a seeded one) and is printed on a failure with the
/// request text.
fn compare(label: &str, request: &RefRequest) {
    let json = request.to_json();
    let from_text = answer_encoded(json.as_bytes());
    let from_typed = answer_typed(&typed(request));
    assert!(
        from_text == from_typed,
        "{label}: the decoded and the typed path differ\nrequest: {json}"
    );
    match solve(request) {
        Ok(expected) => {
            let actual = from_text
                .unwrap_or_else(|error| panic!("{label}: the engine refused {json}: {error:?}"));
            if let Some(difference) = first_difference(&actual, &expected) {
                panic!("{label}: the engine and the model differ at {difference}\nrequest: {json}");
            }
        }
        Err(Refusal::TooManyPositions { total }) => {
            let error = from_text.expect_err(&format!(
                "{label}: the model counts {total} positions but the engine answered {json}"
            ));
            assert_eq!(error.code, ErrorCode::LimitExceeded, "{label}: {json}");
            assert_eq!(limit_name(&error), Some("positions"), "{label}: {json}");
        }
    }
}

/// Both answers for one request, for the tests that also state hand-computed
/// facts.
fn both(request: &RefRequest) -> (GridResult, GridResult) {
    let json = request.to_json();
    let engine = answer_encoded(json.as_bytes()).expect("the engine answers");
    let model = solve(request).expect("the model answers");
    if let Some(difference) = first_difference(&engine, &model) {
        panic!("the engine and the model differ at {difference}\nrequest: {json}");
    }
    (engine, model)
}

fn example(name: &str) -> RefRequest {
    cases::worked_examples()
        .into_iter()
        .find(|(candidate, _)| *candidate == name)
        .unwrap_or_else(|| panic!("no worked example {name}"))
        .1
}

fn find_position<'a>(
    result: &'a GridResult,
    bar: i64,
    span: u64,
    fraction: (&str, &str),
) -> &'a timetravel_contract::Position {
    result
        .positions
        .iter()
        .find(|p| {
            p.coordinate.bar == bar
                && p.coordinate.span == span
                && p.coordinate.fraction.numerator == fraction.0
                && p.coordinate.fraction.denominator == fraction.1
        })
        .unwrap_or_else(|| panic!("no position {bar}:{span}:{}/{}", fraction.0, fraction.1))
}

fn matrix_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/matrix")
}

// ===========================================================================
// The model against hand-computed facts (the model must be right on its own)
// ===========================================================================

#[test]
fn model_the_viewer_request_has_the_acceptance_frames_4000_and_4800() {
    let (engine, model) = both(&RefRequest {
        divisions: vec![5, 6],
        ..example("viewer-two-bars-divisions-2-to-6")
    });
    for result in [&engine, &model] {
        let sixth = find_position(result, 1, 1, ("1", "6"));
        let fifth = find_position(result, 1, 1, ("1", "5"));
        assert_eq!(sixth.time.frame, "4000");
        assert_eq!(fifth.time.frame, "4800");
        assert_eq!(sixth.divisions, [6]);
        assert_eq!(sixth.frames, ["4000"]);
    }
}

#[test]
fn model_adjacent_ranges_meet_at_frame_82688_with_no_gap_or_overlap() {
    let first = both(&example("adjacent-128-bpm-bar-1")).1.range;
    let second = both(&example("adjacent-128-bpm-bar-2")).1.range;
    let together = both(&example("adjacent-128-bpm-bars-1-to-2")).1.range;
    assert_eq!(
        (
            first.first_frame.as_str(),
            first.end_frame_exclusive.as_str()
        ),
        ("0", "82688")
    );
    assert_eq!(
        (
            second.first_frame.as_str(),
            second.end_frame_exclusive.as_str()
        ),
        ("82688", "165375")
    );
    assert_eq!(
        (
            together.first_frame.as_str(),
            together.end_frame_exclusive.as_str()
        ),
        ("0", "165375")
    );
    assert_eq!(together.frame_count, "165375");
}

#[test]
fn model_nearest_frame_rounds_a_half_up_and_keeps_the_exact_time() {
    let result = both(&example("adjacent-128-bpm-bar-1")).1;
    // The bar is 82,687.5 frames: its end is exactly a half and goes up.
    assert_eq!(result.bars[0].end.frame, "82687");
    assert_eq!(result.bars[0].end.remainder.numerator, "1");
    assert_eq!(result.bars[0].end.remainder.denominator, "2");
    assert_eq!(result.bars[0].end.nearest_frame.as_deref(), Some("82688"));
    // One fifth of a beat is 20,671.875 / 5 = 4,134 and 3/8 frames: nearest 4,134.
    let fifth = find_position(&result, 1, 1, ("1", "5"));
    assert_eq!(fifth.time.frame, "4134");
    assert_eq!(fifth.time.remainder.numerator, "3");
    assert_eq!(fifth.time.remainder.denominator, "8");
    assert_eq!(fifth.nearest_frame.as_deref(), Some("4134"));
    assert_eq!(fifth.frames, ["4134", "4135"]);
}

#[test]
fn model_one_seventh_of_a_beat_is_between_frames_3428_and_3429() {
    let result = both(&example("one-seventh-of-a-beat-and-nearest")).1;
    let seventh = find_position(&result, 1, 1, ("1", "7"));
    assert_eq!(seventh.time.frame, "3428");
    assert_eq!(seventh.time.remainder.numerator, "4");
    assert_eq!(seventh.time.remainder.denominator, "7");
    assert_eq!(seventh.frames, ["3428", "3429"]);
    assert_eq!(seventh.nearest_frame.as_deref(), Some("3429"));
}

#[test]
fn model_seven_eight_2_2_3_has_spans_of_24000_24000_and_36000_frames() {
    let result = both(&example("seven-eight-2-2-3-division-30000")).1;
    let spans = &result.bars[0].beat_spans;
    let starts: Vec<&str> = spans.iter().map(|s| s.start.frame.as_str()).collect();
    assert_eq!(starts, ["0", "24000", "48000"]);
    assert_eq!(spans[2].end.frame, "84000");
    // Division 30,000 is too fine for the two 24,000-frame spans (0.8 frames a
    // step) and available in the 36,000-frame span (1.2 frames a step).
    let unavailable: Vec<(u64, u64, &str, &str)> = result
        .unavailable_spans
        .iter()
        .map(|u| {
            (
                u.division,
                u.span,
                u.frames_per_step.numerator.as_str(),
                u.frames_per_step.denominator.as_str(),
            )
        })
        .collect();
    assert_eq!(unavailable, [(30_000, 1, "4", "5"), (30_000, 2, "4", "5")]);
    let in_third = result
        .positions
        .iter()
        .filter(|p| p.coordinate.span == 3 && p.divisions.contains(&30_000))
        .count();
    assert_eq!(in_third, 30_000);
}

#[test]
fn model_six_eight_3_3_with_a_dotted_quarter_tempo_has_beats_of_24000_frames() {
    let result = both(&example("six-eight-3-3-dotted-quarter")).1;
    // u = 60 x 48000 / (120 x 3/8 x 8) = 8,000, so each span is 24,000.
    let spans = &result.bars[0].beat_spans;
    assert_eq!(spans[0].end.frame, "24000");
    assert_eq!(spans[1].end.frame, "48000");
    assert_eq!(result.range.end_frame_exclusive, "48000");
}

#[test]
fn model_a_step_of_exactly_one_frame_is_available_and_a_shorter_step_is_not() {
    let result = both(&example("step-of-exactly-one-frame")).1;
    // The span is 3,000 frames: division 3,000 is one frame a step, 3,001 less.
    assert_eq!(result.positions.len(), 3_000);
    assert!(result.positions.iter().all(|p| p.divisions == [3_000]));
    assert_eq!(result.unavailable_spans.len(), 1);
    assert_eq!(result.unavailable_spans[0].division, 3_001);
    assert_eq!(
        result.unavailable_spans[0].frames_per_step.numerator,
        "3000"
    );
    assert_eq!(
        result.unavailable_spans[0].frames_per_step.denominator,
        "3001"
    );
}

#[test]
fn model_a_span_of_a_fractional_length_decides_availability_exactly() {
    // 6,615 / 2 = 3,307.5 frames: 3,307 steps fit, 3,308 do not.
    let result = both(&example("fractional-span-length-edge")).1;
    assert_eq!(result.positions.len(), 3_307);
    assert_eq!(result.unavailable_spans.len(), 1);
    assert_eq!(result.unavailable_spans[0].division, 3_308);
}

#[test]
fn model_shared_positions_name_every_division_and_the_count_matches_the_formula() {
    let result = both(&example("shared-half-beat-divisions-2-4-6")).1;
    let half = find_position(&result, 1, 1, ("1", "2"));
    assert_eq!(half.divisions, [2, 4, 6]);
    assert_eq!(half.time.frame, "12000");
    // 0, 1/2, 1/4, 3/4, 1/6, 1/3, 2/3, 5/6: eight distinct fractions in a span.
    assert_eq!(model::distinct_fractions(&[2, 4, 6]), 8);
    assert_eq!(result.positions.len(), 8 * 4 * 2);
}

#[test]
fn model_the_size_guard_counts_distinct_positions_from_the_formula() {
    let at = |sample_rate: u64, bar_count: u64, division: u64| RefRequest {
        sample_rate,
        bar_count,
        divisions: vec![division],
        ..example("viewer-two-bars-divisions-2-to-6")
    };
    // 4 x 30,000 per bar at 96 kHz.
    assert_eq!(estimate(&at(96_000, 1, 30_000)), 120_000);
    assert_eq!(estimate(&at(96_000, 2, 30_000)), 240_000);
    assert_eq!(
        solve(&at(96_000, 2, 30_000)),
        Err(Refusal::TooManyPositions { total: 240_000 })
    );
    // The combined pair: 10,000 bars of 4/4 is exactly 200,000 with division 5
    // (accepted) and 240,000 with division 6 (refused).
    assert_eq!(estimate(&at(48_000, 10_000, 5)), 200_000);
    assert_eq!(estimate(&at(48_000, 10_000, 6)), 240_000);
    assert!(cases::within_limit(&at(48_000, 10_000, 5)));
    assert!(!cases::within_limit(&at(48_000, 10_000, 6)));
}

// ===========================================================================
// The engine against the model
// ===========================================================================

#[test]
fn reference_worked_examples_match_the_engine_on_both_paths() {
    for (name, request) in cases::worked_examples() {
        compare(&format!("worked example {name}"), &request);
    }
}

/// The request under contract 0.5: the 0.1 request text and the typed request
/// with the version changed, the tempo spelled as given.
fn at_0_5(request: &RefRequest, tempo_text: &str) -> (String, TypedGridRequest) {
    let mut spelled = request.clone();
    spelled.tempo_text = tempo_text.to_owned();
    let json = spelled
        .to_json()
        .replace(r#""version":"0.1""#, r#""version":"0.5""#);
    let mut typed_request = typed(&spelled);
    typed_request.version = "0.5".to_owned();
    (json, typed_request)
}

#[test]
fn reference_a_ratio_tempo_gives_the_grid_of_the_equal_decimal_tempo() {
    // The planned deterministic generated set, built at run time (no committed
    // bytes): the worked examples, the 400-request NFR2 matrix and the 400
    // seeded requests, every one meant to succeed, and the 3 requests meant to
    // be refused for size. Each success is answered under 0.5 with its tempo
    // spelled as the decimal, as the reduced ratio, as the digits over a power
    // of ten when that is a different text, and as the reduced ratio scaled
    // by a factor that still fits 12 and 7 written digits (unreduced). All
    // spellings give one grid on the decoded and the typed path, and it is the
    // model's. A model refusal of a success case fails the test and names it.
    let sections: Vec<(&str, Vec<RefRequest>)> = vec![
        (
            "worked example",
            cases::worked_examples()
                .into_iter()
                .map(|(_, request)| request)
                .collect(),
        ),
        ("matrix", cases::matrix()),
        ("seeded", cases::seeded(SEED, SEEDED_COUNT)),
    ];
    let mut compared = 0;
    let mut with_unreduced = 0;
    let mut with_raw = 0;
    for (section, requests) in sections {
        for (index, request) in requests.iter().enumerate() {
            let label = format!("{section} #{index} (tempo {})", request.tempo_text);
            let spellings = equivalent_spellings(&request.tempo_text);
            with_unreduced += usize::from(spellings.unreduced.is_some());
            with_raw += usize::from(spellings.raw.is_some());
            let mut texts = vec![request.tempo_text.clone(), spellings.reduced.clone()];
            texts.extend(spellings.raw);
            texts.extend(spellings.unreduced);

            let (decimal_json, _) = at_0_5(request, &texts[0]);
            let decimal = answer_encoded(decimal_json.as_bytes());
            let engine = decimal.as_ref().unwrap_or_else(|error| {
                panic!("{label}: the engine refused the decimal: {error:?}")
            });
            for text in &texts[1..] {
                let (json, typed_request) = at_0_5(request, text);
                let from_text = answer_encoded(json.as_bytes());
                assert!(
                    from_text == answer_typed(&typed_request),
                    "{label}: {text}: the decoded and the typed path differ"
                );
                assert!(
                    from_text == decimal,
                    "{label}: {text} differs from the decimal"
                );
            }
            let mut modelled = request.clone();
            modelled.tempo_text = spellings.reduced;
            match solve(&modelled) {
                Ok(mut expected) => {
                    expected.version = "0.5".to_owned();
                    if let Some(difference) = first_difference(engine, &expected) {
                        panic!("{label}: the engine and the model differ at {difference}");
                    }
                }
                Err(Refusal::TooManyPositions { total }) => panic!(
                    "{label}: the model refused a case meant to succeed ({total} positions) but the engine answered"
                ),
            }
            compared += 1;
        }
    }
    assert!(compared >= 800, "only {compared} cases compared");
    println!(
        "ratio equivalence: {compared} success cases ({with_raw} with a distinct raw spelling, {with_unreduced} with an unreduced spelling) and {} refused cases",
        cases::refused().len()
    );
    assert!(
        with_raw >= 100,
        "only {with_raw} cases have a distinct raw spelling"
    );
    assert!(
        with_unreduced >= 600,
        "only {with_unreduced} cases have an unreduced spelling"
    );

    // The refused set is refused the same way in every spelling.
    for (index, request) in cases::refused().iter().enumerate() {
        let label = format!("refused #{index} (tempo {})", request.tempo_text);
        let spellings = equivalent_spellings(&request.tempo_text);
        let mut texts = vec![request.tempo_text.clone(), spellings.reduced];
        texts.extend(spellings.unreduced);
        for text in texts {
            let (json, _) = at_0_5(request, &text);
            let error = answer_encoded(json.as_bytes())
                .expect_err(&format!("{label}: {text} was answered"));
            assert_eq!(error.code, ErrorCode::LimitExceeded, "{label}: {text}");
            assert_eq!(limit_name(&error), Some("positions"), "{label}: {text}");
        }
    }
}

/// The ratio spellings of a decimal tempo text that the written limits of 0.5
/// (12 digits before the slash, 7 after) allow.
struct Spellings {
    /// The ratio in lowest terms.
    reduced: String,
    /// The digits over ten to the number of decimal places, when that text is
    /// not the reduced one.
    raw: Option<String>,
    /// The reduced ratio with both terms multiplied by the largest of a few
    /// factors that still fit the limits, when one does.
    unreduced: Option<String>,
}

fn equivalent_spellings(decimal: &str) -> Spellings {
    fn gcd(a: u128, b: u128) -> u128 {
        if b == 0 { a } else { gcd(b, a % b) }
    }
    let (whole, places) = decimal.split_once('.').unwrap_or((decimal, ""));
    let digits: u128 = format!("{whole}{places}").parse().expect("tempo digits");
    let scale = 10_u128.pow(u32::try_from(places.len()).expect("a few places"));
    let divisor = gcd(digits, scale);
    let (numerator, denominator) = (digits / divisor, scale / divisor);
    let fits = |n: u128, d: u128| n.to_string().len() <= 12 && d.to_string().len() <= 7;
    assert!(
        fits(numerator, denominator),
        "{decimal}: the reduced ratio fits"
    );
    let reduced = format!("{numerator}/{denominator}");
    let raw = format!("{digits}/{scale}");
    Spellings {
        raw: (raw != reduced && fits(digits, scale)).then_some(raw),
        unreduced: [1000, 9, 7, 3, 2]
            .into_iter()
            .find(|k| fits(numerator * k, denominator * k))
            .map(|k| format!("{}/{}", numerator * k, denominator * k)),
        reduced,
    }
}

#[test]
fn reference_a_bar_alone_equals_the_same_bar_inside_a_longer_range() {
    let alone = both(&example("bar-5-alone")).1;
    let inside = both(&example("bars-5-to-8")).1;
    let of_bar_5: Vec<_> = inside
        .positions
        .iter()
        .filter(|p| p.coordinate.bar == 5)
        .cloned()
        .collect();
    assert_eq!(alone.positions, of_bar_5);
    assert_eq!(inside.range.first_frame, "384000");
    assert_eq!(inside.range.end_frame_exclusive, "768000");
}

/// The matrix of one sample rate (80 requests), against the model.
fn compare_matrix_rate(sample_rate: u64) {
    let requests: Vec<(usize, RefRequest)> = cases::matrix()
        .into_iter()
        .enumerate()
        .filter(|(_, request)| request.sample_rate == sample_rate)
        .collect();
    assert_eq!(requests.len(), 80, "10 tempos x 2 places x 4 meters");
    for (index, request) in &requests {
        compare(&format!("matrix case #{index}"), request);
    }
}

#[test]
fn reference_matrix_at_44100_hz() {
    compare_matrix_rate(MATRIX_SAMPLE_RATES[0]);
}

#[test]
fn reference_matrix_at_48000_hz() {
    compare_matrix_rate(MATRIX_SAMPLE_RATES[1]);
}

#[test]
fn reference_matrix_at_88200_hz() {
    compare_matrix_rate(MATRIX_SAMPLE_RATES[2]);
}

#[test]
fn reference_matrix_at_96000_hz() {
    compare_matrix_rate(MATRIX_SAMPLE_RATES[3]);
}

#[test]
fn reference_matrix_at_192000_hz() {
    compare_matrix_rate(MATRIX_SAMPLE_RATES[4]);
}

#[test]
fn reference_matrix_covers_what_the_nfr2_list_names() {
    let matrix = cases::matrix();
    assert_eq!(matrix.len(), 400);
    let has = |test: &dyn Fn(&RefRequest) -> bool| matrix.iter().any(test);
    // Both places in the timeline.
    assert!(has(&|r| r.start_bar == 1));
    assert!(has(&|r| r.start_bar >= 300));
    // Fractional tempos and both ends of the range.
    assert!(has(&|r| r.tempo_text == "20"));
    assert!(has(&|r| r.tempo_text == "400"));
    assert!(has(&|r| r.tempo_text.contains('.')));
    // The four meters, the dotted quarter in 6/8.
    assert!(has(&|r| r.numerator == 4 && r.denominator == 4));
    assert!(has(&|r| r.numerator == 3 && r.denominator == 4));
    assert!(has(&|r| r.numerator == 6
        && r.dotted
        && r.grouping == [3, 3]));
    assert!(has(&|r| r.numerator == 7 && r.grouping == [2, 2, 3]));
    // Both rounding choices.
    assert!(has(&|r| r.nearest));
    assert!(has(&|r| !r.nearest));
}

/// One quarter of the seeded set.
fn compare_seeded_quarter(quarter: usize) {
    let requests = cases::seeded(SEED, SEEDED_COUNT);
    assert_eq!(requests.len(), SEEDED_COUNT);
    let size = SEEDED_COUNT / 4;
    for (offset, request) in requests.iter().enumerate().skip(quarter * size).take(size) {
        compare(
            &format!("seeded case #{offset} (seed 0x{SEED:016x}; the set is cases::seeded)"),
            request,
        );
    }
}

#[test]
fn reference_seeded_set_first_quarter() {
    compare_seeded_quarter(0);
}

#[test]
fn reference_seeded_set_second_quarter() {
    compare_seeded_quarter(1);
}

#[test]
fn reference_seeded_set_third_quarter() {
    compare_seeded_quarter(2);
}

#[test]
fn reference_seeded_set_fourth_quarter() {
    compare_seeded_quarter(3);
}

#[test]
fn reference_seeded_set_is_reproducible_and_varied() {
    let first = cases::seeded(SEED, SEEDED_COUNT);
    assert_eq!(first, cases::seeded(SEED, SEEDED_COUNT));
    assert_ne!(first, cases::seeded(SEED ^ 1, SEEDED_COUNT));
    let has = |test: &dyn Fn(&RefRequest) -> bool| first.iter().any(test);
    // The set reaches the corners: unavailable spans, empty division lists,
    // repeats, far start bars, every counted note, dotted and plain, nearest or
    // not, and up to 64 divisions.
    assert!(has(&|r| r.divisions.is_empty()));
    assert!(has(&|r| r.divisions.len() > 8));
    assert!(has(&|r| r.start_bar > 100_000));
    assert!(has(&|r| r.dotted) && has(&|r| !r.dotted));
    assert!(has(&|r| r.nearest) && has(&|r| !r.nearest));
    for note in [
        "whole",
        "half",
        "quarter",
        "eighth",
        "sixteenth",
        "thirty-second",
    ] {
        assert!(has(&|r| r.note == note), "no seeded request counts {note}");
    }
    assert!(has(&|r| r.numerator == 32) || has(&|r| r.numerator > 24));
    assert!(has(&|r| r.tempo_text.starts_with("000")));
    // Some request has a division the span cannot hold (an unavailable span).
    let with_unavailable = first
        .iter()
        .filter(|r| model::unavailable_count(r) > 0)
        .count();
    assert!(with_unavailable > 10, "only {with_unavailable}");
}

#[test]
fn reference_refused_requests_are_refused_by_both_the_model_and_the_engine() {
    for (index, request) in cases::refused().iter().enumerate() {
        assert!(matches!(
            solve(request),
            Err(Refusal::TooManyPositions { .. })
        ));
        compare(&format!("refused case #{index}"), request);
    }
}

// ===========================================================================
// The shared data in fixtures/matrix/
// ===========================================================================

#[test]
fn matrix_files_match_the_generator() {
    let directory = matrix_directory();
    let requests = fs::read_to_string(directory.join("requests.jsonl"))
        .expect("fixtures/matrix/requests.jsonl exists (run the regenerate_matrix_files test)");
    let manifest = fs::read_to_string(directory.join("manifest.json"))
        .expect("fixtures/matrix/manifest.json exists (run the regenerate_matrix_files test)");
    let expected_requests = cases::requests_jsonl();
    if requests != expected_requests {
        let line = requests
            .lines()
            .zip(expected_requests.lines())
            .position(|(committed, generated)| committed != generated)
            .map_or(
                requests
                    .lines()
                    .count()
                    .min(expected_requests.lines().count()),
                |n| n,
            );
        panic!(
            "fixtures/matrix/requests.jsonl differs from the generator at line {} (command: {})",
            line + 1,
            cases::COMMAND
        );
    }
    assert_eq!(
        manifest,
        cases::manifest_json(),
        "fixtures/matrix/manifest.json differs from the generator (command: {})",
        cases::COMMAND
    );
}

#[test]
fn matrix_every_committed_line_is_a_valid_request_and_the_sections_add_up() {
    let text = fs::read_to_string(matrix_directory().join("requests.jsonl")).expect("the file");
    let sections = cases::sections();
    let total: usize = sections.iter().map(|section| section.requests.len()).sum();
    assert_eq!(text.lines().count(), total);
    assert!(text.ends_with('\n'));
    for (number, line) in text.lines().enumerate() {
        // The shared decoder accepts it, and the model's reading of the line
        // is the case that wrote it.
        let request = RefRequest::from_json(line);
        assert_eq!(request.to_json(), line, "line {}", number + 1);
    }
    let counts: Vec<(&str, usize)> = sections
        .iter()
        .map(|section| (section.name, section.requests.len()))
        .collect();
    assert_eq!(
        counts,
        [
            ("worked-examples", 18),
            ("nfr2-matrix", 400),
            ("seeded", SEEDED_COUNT),
            ("deliberately-refused", 3)
        ]
    );
}

#[test]
fn matrix_data_stays_small() {
    let bytes = fs::metadata(matrix_directory().join("requests.jsonl"))
        .expect("the file")
        .len();
    assert!(bytes < 1_000_000, "requests.jsonl is {bytes} bytes");
}

#[test]
fn matrix_the_marked_expectations_follow_the_position_limit() {
    // Every accepted section holds only requests the model counts within the
    // limit, and the refused section only requests it counts beyond it; the
    // comparison tests above are the strict check of each answer.
    for section in cases::sections() {
        let accepted = section.expect == "grid-result";
        for (index, request) in section.requests.iter().enumerate() {
            assert_eq!(
                cases::within_limit(request),
                accepted,
                "{} #{index}: {}",
                section.name,
                request.to_json()
            );
        }
    }
}

/// Rewrites `fixtures/matrix/` from the generator. Not part of the normal run.
#[test]
#[ignore = "writes fixtures/matrix/; run on purpose with --ignored regenerate_matrix_files"]
fn regenerate_matrix_files() {
    let directory = matrix_directory();
    fs::create_dir_all(&directory).expect("create fixtures/matrix");
    fs::write(directory.join("requests.jsonl"), cases::requests_jsonl()).expect("write requests");
    fs::write(directory.join("manifest.json"), cases::manifest_json()).expect("write manifest");
}

// ===========================================================================
// The recorded examples in fixtures/grid/ (rules BR1.1 to BR1.4)
// ===========================================================================

/// The four examples U1 recorded: frozen by digest (`compat.rs`), never
/// rewritten, and not in the list the model writes.
const U1_RECORDS: [&str; 4] = [
    "one-bar-divisions-5-6",
    "one-bar-divisions-5-6-nearest",
    "two-bar-divisions-2-6",
    "two-bar-divisions-2-6-nearest",
];

fn grid_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/grid")
}

/// The committed text of one recorded file.
fn read_record(name: &str) -> String {
    let path = grid_directory().join(format!("{name}.json"));
    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "{}: {error} (write the recorded files with: {})",
            path.display(),
            recorded::COMMAND
        )
    })
}

/// The grid fixture of one committed file.
fn fixture_of(name: &str) -> timetravel_contract::fixtures::GridFixture {
    parse_grid_fixture(&read_record(name)).unwrap_or_else(|error| panic!("{name}: {error:?}"))
}

/// The recorded result of one committed file, read by field and nothing else.
fn record(name: &str) -> GridResult {
    let Outcome::GridResult(result) = fixture_of(name).expected else {
        panic!("{name}: a recorded example expects a result");
    };
    result
}

fn added_names() -> Vec<&'static str> {
    recorded::examples()
        .iter()
        .map(|example| example.name)
        .collect()
}

/// Where two texts first differ, briefly (a recorded file is tens of kilobytes).
fn text_difference(committed: &str, written: &str) -> String {
    let offset = committed
        .bytes()
        .zip(written.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let window = |text: &str| {
        let from = offset.saturating_sub(16);
        text.get(from..text.len().min(from + 80))
            .unwrap_or("")
            .to_owned()
    };
    format!(
        "first difference at byte {offset} (committed {} bytes, written {} bytes): committed ...{:?} written ...{:?}",
        committed.len(),
        written.len(),
        window(committed),
        window(written),
    )
}

#[test]
fn recorded_the_set_is_twelve_distinct_small_requests_that_are_not_the_u1_ones() {
    let examples = recorded::examples();
    assert_eq!(examples.len(), 12);
    let mut names: Vec<&str> = examples.iter().map(|example| example.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 12, "names are unique");
    for example in &examples {
        assert!(!U1_RECORDS.contains(&example.name), "{}", example.name);
        assert!(!example.description.is_empty(), "{}", example.name);
        assert!(
            example
                .name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'),
            "{}: a file-safe name",
            example.name
        );
        // A valid request the model answers within the position limit, written the
        // way a surface receives it; and not the 24,000-division request (BR3.4).
        let json = example.request.to_json();
        assert_eq!(
            RefRequest::from_json(&json),
            example.request,
            "{}",
            example.name
        );
        assert!(cases::within_limit(&example.request), "{}", example.name);
        assert!(
            example.request.divisions.iter().all(|d| *d < 24_000),
            "{}: 24,000 and 24,001 are checked at run time, not recorded",
            example.name
        );
    }
    // No two examples are the same request for the lookup (divisions sorted and
    // deduplicated, rounding kept apart): the viewer's set must build.
    let keys: std::collections::BTreeSet<String> = examples
        .iter()
        .map(|example| {
            let mut divisions = example.request.divisions.clone();
            divisions.sort_unstable();
            divisions.dedup();
            format!(
                "{:?}",
                RefRequest {
                    divisions,
                    ..example.request.clone()
                }
            )
        })
        .collect();
    assert_eq!(keys.len(), examples.len(), "two examples share one request");
}

#[test]
fn recorded_the_folder_holds_the_four_u1_files_and_exactly_the_twelve_added_examples() {
    let mut on_disk: Vec<String> = fs::read_dir(grid_directory())
        .expect("the folder")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a name")
                .to_owned()
        })
        .collect();
    on_disk.sort();
    let mut expected: Vec<String> = U1_RECORDS
        .iter()
        .chain(&added_names())
        .map(|name| (*name).to_owned())
        .collect();
    expected.sort();
    assert_eq!(
        on_disk,
        expected,
        "fixtures/grid/ (write the recorded files with: {})",
        recorded::COMMAND
    );
}

#[test]
fn recorded_each_committed_file_equals_what_the_model_writes() {
    for example in recorded::examples() {
        let committed = read_record(example.name);
        let written = recorded::render(&example);
        assert!(
            committed == written,
            "{}: the committed file differs from what the model writes: {} (regenerate with: {})",
            example.name,
            text_difference(&committed, &written),
            recorded::COMMAND
        );
    }
}

#[test]
fn recorded_the_engine_answers_each_record_on_the_decoded_and_the_typed_path() {
    // The twelve added files must exist; the four U1 files are held to the same.
    let names: Vec<&str> = U1_RECORDS.iter().copied().chain(added_names()).collect();
    for name in names {
        let fixture = fixture_of(name);
        assert_eq!(fixture.name, name, "the file name is the example name");
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{name}: a recorded example expects a result");
        };
        let request = RefRequest::from_json(&fixture.request);
        for (path, answer) in [
            ("decoded", answer_encoded(fixture.request.as_bytes())),
            ("typed", answer_typed(&typed(&request))),
        ] {
            let engine = answer
                .unwrap_or_else(|error| panic!("{name}: the {path} path refused it: {error:?}"));
            if let Some(difference) = first_difference(&engine, expected) {
                panic!("{name}: the {path} path differs from the record at {difference}");
            }
        }
    }
}

#[test]
fn recorded_the_model_answer_for_each_u1_example_equals_what_u1_recorded() {
    for name in U1_RECORDS {
        let fixture = fixture_of(name);
        let Outcome::GridResult(recorded_by_u1) = &fixture.expected else {
            panic!("{name}: a recorded example expects a result");
        };
        let model = solve(&RefRequest::from_json(&fixture.request))
            .unwrap_or_else(|refusal| panic!("{name}: the model refused it: {refusal:?}"));
        if let Some(difference) = first_difference(recorded_by_u1, &model) {
            panic!("{name}: the model differs from the U1 record at {difference}");
        }
    }
}

#[test]
fn recorded_each_added_file_is_at_most_60000_bytes() {
    for name in added_names() {
        let size = read_record(name).len();
        assert!(size > 0, "{name} is empty");
        assert!(
            size <= recorded::SIZE_LIMIT,
            "{name} is {size} bytes, over the {} byte limit",
            recorded::SIZE_LIMIT
        );
    }
}

#[test]
fn recorded_hand_worked_numbers_of_the_u1_examples() {
    // Worked by hand and read from the committed records by field, independently
    // of the model and of the engine (BR1.4).
    // One bar at 120 BPM and 48 kHz: a beat is 24,000 frames, so 1/6 of a beat is
    // 4,000 frames and 1/5 of a beat is 4,800 frames.
    let one_bar = record("one-bar-divisions-5-6");
    assert_eq!(find_position(&one_bar, 1, 1, ("1", "6")).time.frame, "4000");
    assert_eq!(find_position(&one_bar, 1, 1, ("1", "5")).time.frame, "4800");

    // The half beat is 12,000 frames, and 1/2, 2/4 and 3/6 are one position
    // reached by divisions 2, 4 and 6; it appears once in the two bars.
    let two_bar = record("two-bar-divisions-2-6");
    let half = find_position(&two_bar, 1, 1, ("1", "2"));
    assert_eq!(half.time.frame, "12000");
    assert_eq!(half.divisions, [2, 4, 6]);
    let at_12000 = two_bar
        .positions
        .iter()
        .filter(|position| position.time.frame == "12000")
        .count();
    assert_eq!(at_12000, 1);
}

#[test]
fn recorded_hand_worked_numbers_of_the_added_examples() {
    // Bars 5 to 8 at 120 BPM, 4/4, 48 kHz: a bar is 96,000 frames, so bar 5
    // starts at 4 x 96,000 = 384,000 and bar 8 ends at 8 x 96,000 = 768,000: the
    // last whole frame is 767,999.
    let bars = record("bars-5-to-8");
    assert_eq!(bars.range.start_bar, 5);
    assert_eq!(bars.range.bar_count, 4);
    assert_eq!(bars.range.first_frame, "384000");
    assert_eq!(bars.range.end_frame_exclusive, "768000");
    assert_eq!(bars.range.frame_count, "384000");
    assert_eq!(bars.bars.first().map(|bar| bar.bar), Some(5));
    assert_eq!(bars.bars.last().map(|bar| bar.bar), Some(8));
    assert_eq!(bars.bars[3].end.frame, "768000");
    let end: u64 = bars.range.end_frame_exclusive.parse().expect("a number");
    assert_eq!(end - 1, 767_999);
    let alone = record("bar-5-alone");
    assert_eq!(alone.range.first_frame, "384000");
    assert_eq!(alone.range.end_frame_exclusive, "480000");

    // One seventh of a beat is 24,000 / 7 = 3,428 and 4/7 frames: nearest 3,429.
    let seventh = record("one-seventh-of-a-beat-and-nearest");
    let tick = find_position(&seventh, 1, 1, ("1", "7"));
    assert_eq!(tick.time.frame, "3428");
    assert_eq!(
        (
            tick.time.remainder.numerator.as_str(),
            tick.time.remainder.denominator.as_str()
        ),
        ("4", "7")
    );
    assert_eq!(tick.nearest_frame.as_deref(), Some("3429"));

    // 128 BPM at 44.1 kHz: a bar is 4 x 60/128 x 44,100 = 82,687.5 frames. Without
    // rounding the bars meet at frame 82,688 (bar 1 ends and bar 2 begins), and
    // the boundary itself is frame 82,687 with remainder 1/2.
    let first = record("adjacent-128-bpm-bar-1");
    let second = record("adjacent-128-bpm-bar-2");
    assert_eq!(first.range.end_frame_exclusive, "82688");
    assert_eq!(second.range.first_frame, "82688");
    assert_eq!(first.range.end_frame_exclusive, second.range.first_frame);
    assert_eq!(first.bars[0].end.frame, "82687");
    assert_eq!(first.bars[0].end.remainder.numerator, "1");
    assert_eq!(first.bars[0].end.remainder.denominator, "2");
    assert_eq!(first.bars[0].end.nearest_frame, None);
    let boundary = find_position(&second, 2, 1, ("0", "1"));
    assert_eq!(boundary.time.frame, "82687");
    assert_eq!(boundary.time.remainder.numerator, "1");
    assert_eq!(boundary.time.remainder.denominator, "2");
    assert_eq!(boundary.nearest_frame, None);

    // With nearest the half rounds up: both sides of the boundary say 82,688.
    let first = record("adjacent-128-bpm-bar-1-nearest");
    let second = record("adjacent-128-bpm-bar-2-nearest");
    assert_eq!(first.bars[0].end.nearest_frame.as_deref(), Some("82688"));
    assert_eq!(second.bars[0].start.nearest_frame.as_deref(), Some("82688"));
    let boundary = find_position(&second, 2, 1, ("0", "1"));
    assert_eq!(boundary.nearest_frame.as_deref(), Some("82688"));
    assert_eq!(first.range.end_frame_exclusive, second.range.first_frame);
}

// ===========================================================================
// Divisions 24,000 and 24,001: the model half of the split check (BR3.4)
// ===========================================================================

/// The committed request file, exactly. `crates/timetravel-cli/tests/matrix.rs`
/// asserts the same content for the program and the bridge, so one half cannot
/// drift to another request (NFR10.11).
const REQUEST_24000: &str = "{\"version\":\"0.1\",\"tempo\":{\"value\":\"120\",\"note\":\"quarter\"},\"meter\":{\"numerator\":4,\"denominator\":4},\"beatGrouping\":[1,1,1,1],\"sampleRate\":48000,\"startBar\":1,\"barCount\":1,\"divisions\":[24000,24001]}\n";

/// Divisions 24,000 (a step of exactly one frame, eligible) and 24,001 (a step
/// shorter than one frame, unavailable with `framesPerStep` 24000/24001) at 120
/// BPM, 4/4 and 48 kHz: the library's full typed result equals the independent
/// model's, computed here at run time. The result is about 25 MB, far too large
/// to record, so nothing of it is written anywhere. Run by step 4c with
/// `--ignored --exact`, never workspace-wide (that would also run the writers).
#[test]
#[ignore = "step 4c: run with `cargo test -p timetravel-engine --test reference_model --locked -- --ignored --exact model_agrees_on_divisions_24000_and_24001`"]
fn model_agrees_on_divisions_24000_and_24001() {
    let text = fs::read_to_string(matrix_directory().join("divisions-24000-24001.json"))
        .expect("fixtures/matrix/divisions-24000-24001.json");
    assert_eq!(text, REQUEST_24000, "the request file changed");
    let request = RefRequest::from_json(&text);
    assert_eq!(
        request,
        RefRequest {
            divisions: vec![24_000, 24_001],
            ..cases::base()
        }
    );

    let model = solve(&request).expect("96,000 positions are within the limit");
    let engine = answer_encoded(text.as_bytes()).expect("the engine answers");
    if let Some(difference) = first_difference(&engine, &model) {
        panic!("divisions 24,000 and 24,001: the engine and the model differ at {difference}");
    }
    let typed_answer = answer_typed(&typed(&request)).expect("the typed path answers");
    assert!(
        typed_answer == engine,
        "the typed path differs from the decoded path"
    );

    // What the model says, worked by hand: four spans of 24,000 frames, each with
    // 24,000 one-frame steps, and the finer division unavailable in every span.
    assert_eq!(model.positions.len(), 96_000);
    let unavailable: Vec<(u64, u64, &str, &str)> = model
        .unavailable_spans
        .iter()
        .map(|span| {
            (
                span.division,
                span.span,
                span.frames_per_step.numerator.as_str(),
                span.frames_per_step.denominator.as_str(),
            )
        })
        .collect();
    assert_eq!(
        unavailable,
        [
            (24_001, 1, "24000", "24001"),
            (24_001, 2, "24000", "24001"),
            (24_001, 3, "24000", "24001"),
            (24_001, 4, "24000", "24001"),
        ]
    );
}

/// Writes the twelve recorded files into `fixtures/grid/`, each the model's
/// answer to its request (BR1.3). The four U1 files are never written: the
/// command only checks that the model's answer for each equals what U1 recorded.
/// A file over the size limit is refused before anything is written.
#[test]
#[ignore = "writes fixtures/grid/; run on purpose with --ignored --exact regenerate_recorded_examples"]
fn regenerate_recorded_examples() {
    for name in U1_RECORDS {
        let fixture = fixture_of(name);
        let Outcome::GridResult(recorded_by_u1) = &fixture.expected else {
            panic!("{name}: a recorded example expects a result");
        };
        let model = solve(&RefRequest::from_json(&fixture.request))
            .unwrap_or_else(|refusal| panic!("{name}: the model refused it: {refusal:?}"));
        if let Some(difference) = first_difference(recorded_by_u1, &model) {
            panic!("{name}: the model differs from the U1 record at {difference}");
        }
    }

    let written: Vec<(&'static str, String)> = recorded::examples()
        .iter()
        .map(|example| (example.name, recorded::render(example)))
        .collect();
    for (name, text) in &written {
        assert!(
            text.len() <= recorded::SIZE_LIMIT,
            "{name} would be {} bytes, over the {} byte limit",
            text.len(),
            recorded::SIZE_LIMIT
        );
    }
    for (name, text) in written {
        assert!(!U1_RECORDS.contains(&name), "{name} is a frozen U1 file");
        let path = grid_directory().join(format!("{name}.json"));
        fs::write(&path, text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    }
}

// ===========================================================================
// The 0.2 operations: the model of `resolve` and `reexpress`, and the files
// it writes (contract 0.2, plan step 2)
// ===========================================================================

mod operations {
    //! `resolve`, `reexpress` and the shared inverse pairs, computed the slow
    //! and obvious way with `BigRational`, from the contract text alone. No
    //! engine code is called (none exists for these operations yet), and no
    //! result of the grid engine is read.
    //!
    //! * `resolve`: the time of (bar, span, fraction) in frames is
    //!   `(bar - 1) x barLength + spanStart + fraction x spanLength`; the
    //!   seconds are the time over the sample rate; a requested division `d`
    //!   is a member when `d` is available in the span (`d <= spanLength`) and
    //!   `fraction x d` is a whole number.
    //! * `reexpress`: the seconds are the time over the source rate, and the
    //!   time at another rate is the seconds times that rate.
    //! * the inverse (the coordinate of a time): `bar = floor(t / barLength) +
    //!   1`, the span is the one whose `[start, end)` holds the offset in the
    //!   bar (a boundary belongs to the later span), and the fraction is
    //!   `(offset - start) / spanLength`.
    //!
    //! The files are written by hand-made layout functions, in the contract's
    //! field order, as the grid files are; the 19 error documents of
    //! `fixtures/raw/` are written by hand and are not here.

    use std::collections::BTreeSet;

    use num_rational::BigRational;

    use super::cases;
    use super::model::{RefRequest, Timeline, ratio, timeline};
    use super::recorded::{self, json_string};

    /// The command that writes the operation files.
    pub const COMMAND: &str = "cargo test -p timetravel-engine --test reference_model -- --ignored --exact regenerate_operation_examples";

    /// The largest a stored file may be, in bytes.
    pub const SIZE_LIMIT: usize = 60_000;

    // -- values -----------------------------------------------------------------

    pub fn rat(numerator: i128, denominator: i128) -> BigRational {
        BigRational::new(numerator.into(), denominator.into())
    }

    /// A coordinate as it is written in a request: the fraction's text is kept
    /// as sent (it may not be in lowest terms).
    #[derive(Debug, Clone, Copy)]
    pub struct Coordinate {
        pub bar: u64,
        pub span: u64,
        pub numerator: i128,
        pub denominator: i128,
    }

    const fn at(bar: u64, span: u64, numerator: i128, denominator: i128) -> Coordinate {
        Coordinate {
            bar,
            span,
            numerator,
            denominator,
        }
    }

    /// A `reexpress` input: a coordinate or a frame position.
    #[derive(Debug, Clone, Copy)]
    pub enum Input {
        Coordinate(Coordinate),
        Frame {
            frame: i128,
            remainder: Option<(i128, i128)>,
        },
    }

    /// The coordinate of a time.
    pub struct Located {
        pub bar: u64,
        pub span: u64,
        pub fraction: BigRational,
    }

    // -- the mathematics ----------------------------------------------------------

    /// The time, in frames, of a bar, a span (from 1) and a fraction of it.
    pub fn time_at(
        timeline: &Timeline,
        bar: u64,
        span: u64,
        fraction: &BigRational,
    ) -> BigRational {
        let index = usize::try_from(span - 1).expect("a small span");
        ratio(bar - 1, 1) * &timeline.bar_length
            + &timeline.starts[index]
            + fraction * &timeline.lengths[index]
    }

    fn time_of(timeline: &Timeline, coordinate: &Coordinate) -> BigRational {
        time_at(
            timeline,
            coordinate.bar,
            coordinate.span,
            &rat(coordinate.numerator, coordinate.denominator),
        )
    }

    /// The coordinate of a time in frames.
    pub fn coordinate_of(timeline: &Timeline, time: &BigRational) -> Located {
        let bars = (time / &timeline.bar_length).floor();
        let offset = time - &bars * &timeline.bar_length;
        let bars_before: u64 = bars
            .to_integer()
            .to_string()
            .parse()
            .expect("a count of bars");
        let bar = bars_before + 1;
        // The last span that starts at or before the offset: a boundary belongs
        // to the later span.
        let (index, start) = timeline
            .starts
            .iter()
            .enumerate()
            .rfind(|(_, start)| **start <= offset)
            .expect("the first span starts at 0");
        Located {
            bar,
            span: u64::try_from(index + 1).expect("a small span"),
            fraction: (offset - start) / &timeline.lengths[index],
        }
    }

    /// The pair's two directions are exact inverses: the coordinate gives the
    /// time, the time gives the coordinate back, and that gives the time back.
    /// Returns the time.
    fn assert_inverse(label: &str, timeline: &Timeline, coordinate: &Coordinate) -> BigRational {
        let fraction = rat(coordinate.numerator, coordinate.denominator);
        assert!(
            fraction.numer().to_string() == coordinate.numerator.to_string()
                && fraction.denom().to_string() == coordinate.denominator.to_string(),
            "{label}: the pair's fraction is not in lowest terms"
        );
        assert!(
            fraction >= ratio(0, 1) && fraction < ratio(1, 1),
            "{label}: the fraction is not in [0, 1)"
        );
        let time = time_of(timeline, coordinate);
        let located = coordinate_of(timeline, &time);
        assert_eq!(
            (located.bar, located.span),
            (coordinate.bar, coordinate.span),
            "{label}: the time {time} does not locate to the coordinate's bar and span"
        );
        assert_eq!(
            located.fraction, fraction,
            "{label}: the time {time} does not locate to the coordinate's fraction"
        );
        assert_eq!(
            time_at(timeline, located.bar, located.span, &located.fraction),
            time,
            "{label}: the located coordinate does not give the time back"
        );
        time
    }

    // -- the texts of a request -------------------------------------------------------

    pub fn numbers(values: &[u64]) -> String {
        let texts: Vec<String> = values.iter().map(u64::to_string).collect();
        format!("[{}]", texts.join(","))
    }

    fn input_fraction(numerator: i128, denominator: i128) -> String {
        format!("{{\"numerator\":\"{numerator}\",\"denominator\":\"{denominator}\"}}")
    }

    fn coordinate_text(coordinate: &Coordinate) -> String {
        format!(
            "{{\"bar\":{},\"span\":{},\"fraction\":{}}}",
            coordinate.bar,
            coordinate.span,
            input_fraction(coordinate.numerator, coordinate.denominator)
        )
    }

    pub fn timeline_fields(request: &RefRequest) -> String {
        let dotted = if request.dotted {
            ",\"dotted\":true"
        } else {
            ""
        };
        format!(
            "\"tempo\":{{\"value\":\"{}\",\"note\":\"{}\"{dotted}}},\"meter\":{{\"numerator\":{},\"denominator\":{}}},\"beatGrouping\":{},\"sampleRate\":{}",
            request.tempo_text,
            request.note,
            request.numerator,
            request.denominator,
            numbers(&request.grouping),
            request.sample_rate
        )
    }

    pub fn rounding(request: &RefRequest) -> &'static str {
        if request.nearest {
            ",\"frameRounding\":\"nearest\""
        } else {
            ""
        }
    }

    /// The `resolve` request, compact, in the contract's field order.
    fn resolve_request(
        request: &RefRequest,
        points: &[Coordinate],
        divisions: Option<&[u64]>,
    ) -> String {
        let points: Vec<String> = points.iter().map(coordinate_text).collect();
        let divisions = divisions.map_or_else(String::new, |list| {
            format!(",\"divisions\":{}", numbers(list))
        });
        format!(
            "{{\"version\":\"0.2\",\"operation\":\"resolve\",{},\"points\":[{}]{divisions}{}}}",
            timeline_fields(request),
            points.join(","),
            rounding(request)
        )
    }

    fn input_text(input: &Input) -> String {
        match input {
            Input::Coordinate(coordinate) => {
                format!("{{\"coordinate\":{}}}", coordinate_text(coordinate))
            }
            Input::Frame {
                frame,
                remainder: None,
            } => format!("{{\"frame\":\"{frame}\"}}"),
            Input::Frame {
                frame,
                remainder: Some((numerator, denominator)),
            } => format!(
                "{{\"frame\":\"{frame}\",\"remainder\":{}}}",
                input_fraction(*numerator, *denominator)
            ),
        }
    }

    /// The `reexpress` request, compact, in the contract's field order.
    fn reexpress_request(request: &RefRequest, inputs: &[Input], rates: &[u64]) -> String {
        let inputs: Vec<String> = inputs.iter().map(input_text).collect();
        format!(
            "{{\"version\":\"0.2\",\"operation\":\"reexpress\",{},\"points\":[{}],\"sampleRates\":{}{}}}",
            timeline_fields(request),
            inputs.join(","),
            numbers(rates),
            rounding(request)
        )
    }

    // -- the texts of a result --------------------------------------------------------

    pub fn fraction_text(value: &BigRational) -> String {
        format!(
            "{{\"numerator\":\"{}\",\"denominator\":\"{}\"}}",
            value.numer(),
            value.denom()
        )
    }

    /// `{"frame":"...","remainder":{...}}` for a time in frames.
    pub fn position_text(time: &BigRational) -> String {
        let floor = time.floor();
        format!(
            "{{\"frame\":\"{}\",\"remainder\":{}}}",
            floor.to_integer(),
            fraction_text(&(time - &floor))
        )
    }

    /// The whole frames a time sits between: one when it is on a frame, else
    /// the frame before and the frame after.
    pub fn frames_text(time: &BigRational) -> String {
        let floor = time.floor();
        if *time == floor {
            return format!("[\"{}\"]", floor.to_integer());
        }
        format!(
            "[\"{}\",\"{}\"]",
            floor.to_integer(),
            (&floor + ratio(1, 1)).to_integer()
        )
    }

    /// `,"nearestFrame":"..."` when asked: an exact half goes to the later frame.
    pub fn nearest_text(request: &RefRequest, time: &BigRational) -> String {
        if request.nearest {
            format!(
                ",\"nearestFrame\":\"{}\"",
                (time + ratio(1, 2)).floor().to_integer()
            )
        } else {
            String::new()
        }
    }

    fn resolved_point(
        request: &RefRequest,
        timeline: &Timeline,
        coordinate: &Coordinate,
        divisions: &BTreeSet<u64>,
    ) -> String {
        let fraction = rat(coordinate.numerator, coordinate.denominator);
        let time = time_of(timeline, coordinate);
        let length = &timeline.lengths[usize::try_from(coordinate.span - 1).expect("small")];
        let members: Vec<u64> = divisions
            .iter()
            .copied()
            .filter(|&division| ratio(division, 1) <= *length)
            .filter(|&division| (&fraction * ratio(division, 1)).is_integer())
            .collect();
        format!(
            "{{\"coordinate\":{{\"bar\":{},\"span\":{},\"fraction\":{}}},\"time\":{},\"elapsedSeconds\":{},\"frames\":{}{},\"divisions\":{}}}",
            coordinate.bar,
            coordinate.span,
            fraction_text(&fraction),
            position_text(&time),
            fraction_text(&(&time / ratio(request.sample_rate, 1))),
            frames_text(&time),
            nearest_text(request, &time),
            numbers(&members)
        )
    }

    /// The grid's list for the same timeline and divisions: per division
    /// ascending, per span number ascending.
    pub fn unavailable_spans(timeline: &Timeline, divisions: &BTreeSet<u64>) -> Vec<String> {
        let mut spans = Vec::new();
        for &division in divisions {
            for (index, length) in timeline.lengths.iter().enumerate() {
                if ratio(division, 1) > *length {
                    spans.push(format!(
                        "{{\"division\":{division},\"span\":{},\"reason\":\"step-shorter-than-one-frame\",\"framesPerStep\":{}}}",
                        index + 1,
                        fraction_text(&(length / ratio(division, 1)))
                    ));
                }
            }
        }
        spans
    }

    fn reexpressed_point(
        request: &RefRequest,
        timeline: &Timeline,
        input: &Input,
        rates: &[u64],
    ) -> String {
        let time = match input {
            Input::Coordinate(coordinate) => time_of(timeline, coordinate),
            Input::Frame { frame, remainder } => {
                let remainder = remainder.map_or_else(|| ratio(0, 1), |(n, d)| rat(n, d));
                rat(*frame, 1) + remainder
            }
        };
        let seconds = &time / ratio(request.sample_rate, 1);
        let at_rates: Vec<String> = rates
            .iter()
            .map(|&rate| {
                let at_rate = &seconds * ratio(rate, 1);
                format!(
                    "{{\"sampleRate\":{rate},\"time\":{},\"frames\":{}{}}}",
                    position_text(&at_rate),
                    frames_text(&at_rate),
                    nearest_text(request, &at_rate)
                )
            })
            .collect();
        format!(
            "{{\"elapsedSeconds\":{},\"atRates\":[{}]}}",
            fraction_text(&seconds),
            at_rates.join(",")
        )
    }

    // -- the layout of a file -----------------------------------------------------------

    /// `    "key": [` with one entry to a line, `]` closing; `[]` when there are none.
    pub fn list(key: &str, lines: &[String], last: bool) -> String {
        let comma = if last { "" } else { "," };
        if lines.is_empty() {
            return format!("    \"{key}\": []{comma}\n");
        }
        let entries: Vec<String> = lines.iter().map(|line| format!("      {line}")).collect();
        format!("    \"{key}\": [\n{}\n    ]{comma}\n", entries.join(",\n"))
    }

    /// A recorded example: the C4 shape, with the request compact on one line.
    pub fn example_file(name: &str, description: &str, request: &str, expected: &str) -> String {
        format!(
            "{{\n  \"name\": {},\n  \"description\": {},\n  \"request\": {request},\n  \"expected\": {{\n{expected}  }}\n}}\n",
            json_string(name),
            json_string(description),
        )
    }

    // -- the files -----------------------------------------------------------------------

    /// One file the model writes: the folder under `fixtures/`, the name (also the
    /// file name) and the text.
    pub struct Document {
        pub folder: &'static str,
        pub name: &'static str,
        pub text: String,
    }

    pub fn timeline_a() -> RefRequest {
        cases::base()
    }

    pub fn timeline_b() -> RefRequest {
        RefRequest {
            tempo_text: "128".to_owned(),
            sample_rate: 44_100,
            ..cases::base()
        }
    }

    pub fn timeline_c() -> RefRequest {
        RefRequest {
            numerator: 7,
            denominator: 8,
            grouping: vec![2, 2, 3],
            ..cases::base()
        }
    }

    fn timeline_d() -> RefRequest {
        RefRequest {
            tempo_text: "133.3".to_owned(),
            ..cases::base()
        }
    }

    pub fn timeline_e() -> RefRequest {
        RefRequest {
            numerator: 7,
            denominator: 8,
            grouping: vec![2, 2, 3],
            ..timeline_b()
        }
    }

    pub fn timeline_x() -> RefRequest {
        RefRequest {
            tempo_text: "0.000001".to_owned(),
            sample_rate: 1_000_000,
            ..cases::base()
        }
    }

    pub fn nearest(request: RefRequest) -> RefRequest {
        RefRequest {
            nearest: true,
            ..request
        }
    }

    /// One `resolve` file.
    fn resolve_file(
        name: &'static str,
        description: &str,
        request: &RefRequest,
        points: &[Coordinate],
        divisions: Option<&[u64]>,
    ) -> Document {
        let timeline = timeline(request);
        let distinct: BTreeSet<u64> = divisions.unwrap_or_default().iter().copied().collect();
        let answered: Vec<String> = points
            .iter()
            .map(|point| resolved_point(request, &timeline, point, &distinct))
            .collect();
        let expected = format!(
            "    \"kind\": \"resolve-result\",\n    \"version\": \"0.2\",\n{}{}",
            list("points", &answered, false),
            list(
                "unavailableSpans",
                &unavailable_spans(&timeline, &distinct),
                true
            )
        );
        Document {
            folder: "resolve",
            name,
            text: example_file(
                name,
                description,
                &resolve_request(request, points, divisions),
                &expected,
            ),
        }
    }

    /// One `reexpress` file.
    fn reexpress_file(
        name: &'static str,
        description: &str,
        request: &RefRequest,
        inputs: &[Input],
        rates: &[u64],
    ) -> Document {
        let timeline = timeline(request);
        let answered: Vec<String> = inputs
            .iter()
            .map(|input| reexpressed_point(request, &timeline, input, rates))
            .collect();
        let expected = format!(
            "    \"kind\": \"reexpress-result\",\n    \"version\": \"0.2\",\n{}",
            list("points", &answered, true)
        );
        Document {
            folder: "reexpress",
            name,
            text: example_file(
                name,
                description,
                &reexpress_request(request, inputs, rates),
                &expected,
            ),
        }
    }

    /// One grid file under 0.2 (the envelope): the 0.1 result with version 0.2.
    fn envelope_file(name: &'static str, description: &'static str, named: bool) -> Document {
        let example = recorded::Example {
            name,
            description,
            request: RefRequest {
                divisions: vec![5, 6],
                ..cases::base()
            },
        };
        let version_one = example.request.to_json();
        let from = "{\"version\":\"0.1\",";
        assert!(version_one.starts_with(from));
        let to = if named {
            "{\"version\":\"0.2\",\"operation\":\"grid\","
        } else {
            "{\"version\":\"0.2\","
        };
        let request = version_one.replacen(from, to, 1);
        Document {
            folder: "envelope",
            name,
            text: recorded::render_as(&example, "0.2", &request),
        }
    }

    /// One inverse file: a timeline and coordinate, time and seconds triples. The
    /// writer asserts that each pair is its own inverse.
    fn inverse_file(
        name: &'static str,
        description: &str,
        request: &RefRequest,
        coordinates: &[Coordinate],
    ) -> Document {
        let timeline = timeline(request);
        let pairs: Vec<String> = coordinates
            .iter()
            .map(|coordinate| {
                let label = format!("{name}: {coordinate:?}");
                let time = assert_inverse(&label, &timeline, coordinate);
                format!(
                    "{{\"coordinate\":{},\"time\":{},\"elapsedSeconds\":{}}}",
                    coordinate_text(coordinate),
                    position_text(&time),
                    fraction_text(&(&time / ratio(request.sample_rate, 1)))
                )
            })
            .collect();
        let entries: Vec<String> = pairs.iter().map(|pair| format!("    {pair}")).collect();
        let text = format!(
            "{{\n  \"name\": {},\n  \"description\": {},\n  \"timeline\": {{{}}},\n  \"pairs\": [\n{}\n  ]\n}}\n",
            json_string(name),
            json_string(description),
            timeline_fields(request),
            entries.join(",\n")
        );
        Document {
            folder: "inverse",
            name,
            text,
        }
    }

    /// All 20 documents, in folder order: 2 envelope, 8 resolve, 4 reexpress and
    /// 3 inverse files (the 20 inverse pairs are IV1 to IV3 of the draft).
    #[allow(clippy::too_many_lines)]
    pub fn documents() -> Vec<Document> {
        let rates = [44_100, 48_000, 96_000];
        vec![
            envelope_file(
                "grid-0-2-default-operation",
                "The one-bar {5, 6} request at 0.2 with operation omitted; the 0.1 result with version 0.2.",
                false,
            ),
            envelope_file(
                "grid-0-2-explicit-operation",
                "The one-bar {5, 6} request at 0.2 naming the grid operation; the 0.1 result with version 0.2.",
                true,
            ),
            resolve_file(
                "resolve-one-seventh-matches-grid",
                "One seventh of a beat: the grid's own position (positions[1] of one-seventh-of-a-beat-and-nearest).",
                &nearest(timeline_a()),
                &[at(1, 1, 1, 7)],
                Some(&[7]),
            ),
            resolve_file(
                "resolve-128-bpm-between-frames",
                "128 BPM at 44.1 kHz: a tick between frames, the bar line on a half frame, and a point no division reaches.",
                &nearest(timeline_b()),
                &[at(1, 1, 1, 5), at(2, 1, 0, 1), at(1, 3, 2, 3)],
                Some(&[5]),
            ),
            resolve_file(
                "resolve-7-8-keeps-order-and-duplicates",
                "7/8 grouped 2+2+3: answers in request order, repeats kept.",
                &timeline_c(),
                &[at(1, 3, 1, 3), at(1, 1, 1, 2), at(1, 3, 1, 3)],
                Some(&[3]),
            ),
            resolve_file(
                "resolve-fractional-tempo-far-bar",
                "133.3 BPM: a point between frames and the first point of bar 1,010,000, the bar-number limit.",
                &nearest(timeline_d()),
                &[at(1, 2, 1, 2), at(1_010_000, 1, 0, 1)],
                None,
            ),
            resolve_file(
                "resolve-wide-intermediate-fits",
                "Bar 1,000,000 at 0.000001 BPM and 1 MHz, fraction 1/(10^19 + 51): the time as one fraction has a 40-digit numerator, beyond 2^127 - 1, but every reduced output fits, so the point is answered (D4).",
                &timeline_x(),
                &[at(1_000_000, 1, 1, 10_000_000_000_000_000_051)],
                None,
            ),
            resolve_file(
                "resolve-unreduced-input",
                "Fractions not in lowest terms are accepted and returned reduced (D10).",
                &timeline_a(),
                &[at(1, 1, 2, 14), at(1, 2, 0, 5)],
                None,
            ),
            resolve_file(
                "resolve-unavailable-division",
                "Division 24,001 is unavailable in every one-beat span: listed once per span, as for a grid request, and never a member.",
                &timeline_a(),
                &[at(1, 2, 0, 1), at(1, 1, 1, 6)],
                Some(&[6, 24_001]),
            ),
            resolve_file(
                "resolve-no-points",
                "An empty points list is valid.",
                &timeline_a(),
                &[],
                Some(&[]),
            ),
            reexpress_file(
                "reexpress-one-seventh-at-three-rates",
                "One seventh of a beat at 44.1, 48 and 96 kHz.",
                &timeline_a(),
                &[Input::Coordinate(at(1, 1, 1, 7))],
                &rates,
            ),
            reexpress_file(
                "reexpress-sixteenth-at-128-bpm",
                "A sixteenth at 128 BPM at three rates.",
                &timeline_b(),
                &[Input::Coordinate(at(1, 1, 1, 4))],
                &rates,
            ),
            reexpress_file(
                "reexpress-frame-input",
                "Frame 1 at 48 kHz, at 44.1 and 96 kHz.",
                &timeline_a(),
                &[Input::Frame {
                    frame: 1,
                    remainder: None,
                }],
                &[44_100, 96_000],
            ),
            reexpress_file(
                "reexpress-bar-line-at-its-own-rate",
                "The 128 BPM bar line, 82,687 + 1/2 frames at 44.1 kHz, given as a frame position: at its own rate it comes back unchanged; at 48 and 96 kHz it lands on whole frames.",
                &nearest(timeline_b()),
                &[Input::Frame {
                    frame: 82_687,
                    remainder: Some((1, 2)),
                }],
                &rates,
            ),
            inverse_file(
                "inverse-4-4-fractional-bar-boundary",
                "128 BPM 4/4 at 44.1 kHz: the bar line falls between frames.",
                &timeline_b(),
                &[
                    at(1, 1, 0, 1),
                    at(1, 1, 1, 5),
                    at(1, 2, 1, 15),
                    at(1, 4, 165_371, 165_375),
                    at(2, 1, 0, 1),
                    at(2, 1, 4, 165_375),
                ],
            ),
            inverse_file(
                "inverse-7-8-uneven-whole-frames",
                "120 BPM 7/8 grouped 2+2+3 at 48 kHz: every boundary on a whole frame.",
                &timeline_c(),
                &[
                    at(1, 2, 0, 1),
                    at(1, 2, 23_999, 24_000),
                    at(1, 3, 0, 1),
                    at(1, 3, 1, 7),
                    at(1, 3, 35_999, 36_000),
                    at(2, 1, 0, 1),
                ],
            ),
            inverse_file(
                "inverse-7-8-fractional-boundaries",
                "128 BPM 7/8 grouped 2+2+3 at 44.1 kHz: span boundaries and the bar line between frames, and the last bar a coordinate can name.",
                &timeline_e(),
                &[
                    at(1, 2, 0, 1),
                    at(1, 3, 0, 1),
                    at(1, 3, 1, 3),
                    at(1, 3, 55_124, 55_125),
                    at(2, 1, 0, 1),
                    at(2, 1, 1, 47_250),
                    at(2, 3, 2, 7),
                    at(1_010_000, 1, 0, 1),
                ],
            ),
        ]
    }
}

// ===========================================================================
// The 0.3 operations (locate, quantize, offset), computed the slow way
// ===========================================================================

mod timing {
    //! `locate`, quantization and `offset`, computed the slow and obvious way
    //! with `BigRational`, from the contract draft alone
    //! (`docs/proposals/contract-0.3.md`, sections 2.3 to 2.6 and 4). No engine
    //! code is called by the model: it shares nothing with `src/`.
    //!
    //! * `locate`: the coordinate of a time *t* is bar = floor(t / B) + 1, the
    //!   span whose half-open interval holds the offset, and the fraction of it
    //!   (`operations::coordinate_of`); a bar above 1,010,000 is refused.
    //! * quantization is done twice. The **neighbour search** follows the
    //!   draft's "search, as specified" paragraph (the greatest `floor(x d)/d`
    //!   below, the least `(floor(x d) + 1)/d` above, the next or previous span
    //!   that has an available division, compared by exact distance, the later
    //!   tick on a tie). The **brute force** lists every tick of the nearby bars
    //!   and takes the nearest, the later on a tie. The model asserts that the
    //!   two agree whenever it can afford the brute force.
    //! * `offset`: frames, seconds, whole notes and bars add `amount x length`
    //!   to the time of `from`; spans add `amount` to the span count and keep
    //!   the fraction.
    //! * a required reduced output beyond `2^127 - 1` is `TooWide`; nothing else
    //!   is bounded.
    //!
    //! `documents()` writes the 21 success documents of `fixtures/locate/` and
    //! `fixtures/offset/` in the repository layout.

    #![allow(dead_code)]

    use std::collections::BTreeSet;

    use num_rational::BigRational;

    use super::cases;
    use super::model::{RefRequest, Timeline, ratio, timeline};
    use super::operations::{
        self, Document, example_file, fraction_text, frames_text, list, nearest as with_nearest,
        nearest_text, numbers, position_text, rat, rounding, timeline_a, timeline_b, timeline_c,
        timeline_e, timeline_fields, timeline_x, unavailable_spans,
    };

    /// The command that writes the locate and offset files.
    pub const COMMAND: &str = "cargo test -p timetravel-engine --test reference_model -- --ignored --exact regenerate_timing_examples";

    /// The largest a stored file may be, in bytes.
    pub const SIZE_LIMIT: usize = 60_000;

    /// The last bar a coordinate can name.
    pub const BAR_LIMIT: u64 = 1_010_000;

    /// `2^127 - 1`.
    pub const BOUND: i128 = i128::MAX;

    /// Why the model refuses an item.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Fault {
        /// A located time is in a bar above the limit.
        LocatedBar,
        /// The nearest tick is in a bar above the limit.
        TickBar,
        /// An offset target is before the origin.
        BeforeOrigin,
        /// An offset target is in a bar above the limit.
        OffsetBar,
        /// A required reduced output is beyond `2^127 - 1`.
        TooWide,
    }

    /// Whether both parts of a reduced value are within the bound.
    pub fn fits(value: &BigRational) -> bool {
        let within = |text: String| {
            text.trim_start_matches('-')
                .parse::<u128>()
                .is_ok_and(|part| part < (1_u128 << 127))
        };
        within(value.numer().to_string()) && within(value.denom().to_string())
    }

    /// `floor(value)` as a `u64`, saturating (a value below 0 is 0).
    pub fn floor_u64(value: &BigRational) -> u64 {
        let floor = value.floor().to_integer().to_string();
        if floor.starts_with('-') {
            return 0;
        }
        floor.parse().unwrap_or(u64::MAX)
    }

    /// A timeline: the request's plain values, the model's spans and the length
    /// of a whole note.
    pub struct Tl {
        pub request: RefRequest,
        pub model: Timeline,
        pub whole_note: BigRational,
    }

    impl Tl {
        pub fn new(request: &RefRequest) -> Self {
            let model = timeline(request);
            let whole_note =
                &model.bar_length * ratio(request.denominator, 1) / ratio(request.numerator, 1);
            Self {
                request: request.clone(),
                model,
                whole_note,
            }
        }

        pub fn spans(&self) -> usize {
            self.model.lengths.len()
        }

        pub fn bar_length(&self) -> &BigRational {
            &self.model.bar_length
        }

        /// The time, in frames, of a bar, a span (from 0) and a fraction.
        pub fn time_at(&self, bar: u64, span: usize, fraction: &BigRational) -> BigRational {
            operations::time_at(
                &self.model,
                bar,
                u64::try_from(span + 1).expect("a small span"),
                fraction,
            )
        }

        /// The coordinate of a time: bar, span (from 0) and fraction.
        pub fn locate(&self, time: &BigRational) -> (u64, usize, BigRational) {
            let located = operations::coordinate_of(&self.model, time);
            (
                located.bar,
                usize::try_from(located.span - 1).expect("a small span"),
                located.fraction,
            )
        }

        /// The divisions of `divisions` available in a span (the step is one
        /// frame or more), ascending.
        pub fn available(&self, divisions: &BTreeSet<u64>, span: usize) -> Vec<u64> {
            divisions
                .iter()
                .copied()
                .filter(|division| ratio(*division, 1) <= self.model.lengths[span])
                .collect()
        }

        /// Whether any requested division is available in any span.
        pub fn any_available(&self, divisions: &BTreeSet<u64>) -> bool {
            (0..self.spans()).any(|span| !self.available(divisions, span).is_empty())
        }

        /// How many ticks one bar has, with repeats, to decide whether the
        /// brute force is affordable.
        fn ticks_per_bar(&self, divisions: &BTreeSet<u64>) -> u64 {
            (0..self.spans())
                .map(|span| self.available(divisions, span).iter().sum::<u64>())
                .sum()
        }
    }

    // -- inputs --------------------------------------------------------------------

    /// A `locate` time as written.
    #[derive(Debug, Clone, Copy)]
    pub enum TimeIn {
        Frame {
            frame: i128,
            remainder: Option<(i128, i128)>,
        },
        Seconds(i128, i128),
    }

    pub const fn frame(frame: i128) -> TimeIn {
        TimeIn::Frame {
            frame,
            remainder: None,
        }
    }

    pub fn time_value(tl: &Tl, time: &TimeIn) -> BigRational {
        match time {
            TimeIn::Frame { frame, remainder } => {
                rat(*frame, 1) + remainder.map_or_else(|| ratio(0, 1), |(n, d)| rat(n, d))
            }
            TimeIn::Seconds(n, d) => rat(*n, *d) * ratio(tl.request.sample_rate, 1),
        }
    }

    /// A time as the request writes it: the frame, and the remainder when it
    /// has one.
    pub fn time_text(time: &TimeIn) -> String {
        match time {
            TimeIn::Frame {
                frame,
                remainder: None,
            } => format!("{{\"frame\":\"{frame}\"}}"),
            TimeIn::Frame {
                frame,
                remainder: Some((n, d)),
            } => format!(
                "{{\"frame\":\"{frame}\",\"remainder\":{}}}",
                fraction_text(&rat(*n, *d))
            ),
            TimeIn::Seconds(n, d) => {
                format!("{{\"seconds\":{}}}", fraction_text(&rat(*n, *d)))
            }
        }
    }

    /// An exact time as a frame and a remainder, for a request.
    pub fn exact_time(time: &BigRational) -> TimeIn {
        let floor = time.floor();
        let whole: i128 = floor.to_integer().to_string().parse().expect("a frame");
        let rest = time - &floor;
        if rest == ratio(0, 1) {
            frame(whole)
        } else {
            TimeIn::Frame {
                frame: whole,
                remainder: Some((
                    rest.numer().to_string().parse().expect("n"),
                    rest.denom().to_string().parse().expect("d"),
                )),
            }
        }
    }

    pub fn locate_request(tl: &Tl, times: &[TimeIn], divisions: Option<&[u64]>) -> String {
        let times: Vec<String> = times.iter().map(time_text).collect();
        let divisions = divisions.map_or_else(String::new, |list| {
            format!(",\"divisions\":{}", numbers(list))
        });
        format!(
            "{{\"version\":\"0.3\",\"operation\":\"locate\",{},\"times\":[{}]{divisions}{}}}",
            timeline_fields(&tl.request),
            times.join(","),
            rounding(&tl.request)
        )
    }

    /// The unit of an `offset` duration.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Unit {
        Frames,
        Seconds,
        WholeNotes,
        Bars,
        Spans,
    }

    impl Unit {
        pub const ALL: [Self; 5] = [
            Self::Frames,
            Self::Seconds,
            Self::WholeNotes,
            Self::Bars,
            Self::Spans,
        ];

        pub const fn word(self) -> &'static str {
            match self {
                Self::Frames => "frames",
                Self::Seconds => "seconds",
                Self::WholeNotes => "whole-notes",
                Self::Bars => "bars",
                Self::Spans => "spans",
            }
        }
    }

    /// An `offset` item as written: from (bar, span, numerator, denominator) by
    /// amount (numerator, denominator) of a unit.
    #[derive(Debug, Clone, Copy)]
    pub struct ItemIn {
        pub from: (u64, u64, i128, i128),
        pub amount: (i128, i128),
        pub unit: Unit,
    }

    pub const fn by(from: (u64, u64, i128, i128), amount: (i128, i128), unit: Unit) -> ItemIn {
        ItemIn { from, amount, unit }
    }

    pub fn item_text(item: &ItemIn) -> String {
        format!(
            "{{\"from\":{{\"bar\":{},\"span\":{},\"fraction\":{}}},\"by\":{{\"amount\":{},\"unit\":\"{}\"}}}}",
            item.from.0,
            item.from.1,
            fraction_text(&rat(item.from.2, item.from.3)),
            fraction_text(&rat(item.amount.0, item.amount.1)),
            item.unit.word()
        )
    }

    pub fn offset_request(tl: &Tl, items: &[ItemIn], divisions: Option<&[u64]>) -> String {
        let items: Vec<String> = items.iter().map(item_text).collect();
        let divisions = divisions.map_or_else(String::new, |list| {
            format!(",\"divisions\":{}", numbers(list))
        });
        format!(
            "{{\"version\":\"0.3\",\"operation\":\"offset\",{},\"items\":[{}]{divisions}{}}}",
            timeline_fields(&tl.request),
            items.join(","),
            rounding(&tl.request)
        )
    }

    // -- a position ----------------------------------------------------------------

    /// A position as a result writes it, or `TooWide` when a required reduced
    /// output (the fraction, the time's frame and remainder, the elapsed
    /// seconds) is beyond the bound.
    pub fn point_text(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        bar: u64,
        span: usize,
        fraction: &BigRational,
        time: &BigRational,
    ) -> Result<String, Fault> {
        let floor = time.floor();
        let seconds = time / ratio(tl.request.sample_rate, 1);
        let outputs = [
            fraction.clone(),
            floor.clone(),
            time - &floor,
            seconds.clone(),
        ];
        if !outputs.iter().all(fits) {
            return Err(Fault::TooWide);
        }
        let length = &tl.model.lengths[span];
        let members: Vec<u64> = divisions
            .iter()
            .copied()
            .filter(|division| ratio(*division, 1) <= *length)
            .filter(|division| (fraction * ratio(*division, 1)).is_integer())
            .collect();
        Ok(format!(
            "{{\"coordinate\":{{\"bar\":{bar},\"span\":{},\"fraction\":{}}},\"time\":{},\"elapsedSeconds\":{},\"frames\":{}{},\"divisions\":{}}}",
            span + 1,
            fraction_text(fraction),
            position_text(time),
            fraction_text(&seconds),
            frames_text(time),
            nearest_text(&tl.request, time),
            numbers(&members)
        ))
    }

    // -- quantization --------------------------------------------------------------

    /// A tick: a bar, a span (from 0) and a fraction of the span.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Tick {
        pub bar: u64,
        pub span: usize,
        pub fraction: BigRational,
    }

    fn distance(a: &BigRational, b: &BigRational) -> BigRational {
        if a >= b { a - b } else { b - a }
    }

    /// The nearer of the candidates by exact distance, the later on a tie.
    fn nearest_of(tl: &Tl, time: &BigRational, candidates: Vec<Tick>) -> Option<Tick> {
        let mut best: Option<(BigRational, BigRational, Tick)> = None;
        for candidate in candidates {
            let tick_time = tl.time_at(candidate.bar, candidate.span, &candidate.fraction);
            let gap = distance(time, &tick_time);
            let better = best.as_ref().is_none_or(|(best_gap, best_time, _)| {
                gap < *best_gap || (gap == *best_gap && tick_time > *best_time)
            });
            if better {
                best = Some((gap, tick_time, candidate));
            }
        }
        best.map(|(_, _, tick)| tick)
    }

    /// The draft's neighbour search ("The search, as specified").
    pub fn quantize_search(tl: &Tl, divisions: &BTreeSet<u64>, time: &BigRational) -> Option<Tick> {
        let spans = tl.spans();
        let active: Vec<bool> = (0..spans)
            .map(|span| !tl.available(divisions, span).is_empty())
            .collect();
        if !active.iter().any(|flag| *flag) {
            return None;
        }
        let (bar, span, x) = tl.locate(time);
        // The start of the next span, in this bar or the next, that has an
        // available division.
        let first_after = |bar: u64, span: usize| -> Option<Tick> {
            (1..=spans).find_map(|step| {
                let index = (span + step) % spans;
                active[index].then(|| Tick {
                    bar: bar + u64::try_from((span + step) / spans).expect("small"),
                    span: index,
                    fraction: ratio(0, 1),
                })
            })
        };
        // The last tick of the nearest earlier span that has an available
        // division, if there is one in bar 1 or later.
        let last_before = |bar: u64, span: usize| -> Option<Tick> {
            for step in 1..=spans {
                let (index, tick_bar) = if step <= span {
                    (span - step, bar)
                } else {
                    (span + spans - step, bar - 1)
                };
                if tick_bar < 1 {
                    return None;
                }
                if active[index] {
                    let finest = *tl.available(divisions, index).last().expect("available");
                    return Some(Tick {
                        bar: tick_bar,
                        span: index,
                        fraction: ratio(finest - 1, finest),
                    });
                }
            }
            None
        };
        let here = tl.available(divisions, span);
        let (earlier, later) = if here.is_empty() {
            (last_before(bar, span), first_after(bar, span))
        } else {
            let floors: Vec<(u64, u64)> = here
                .iter()
                .map(|division| (floor_u64(&(&x * ratio(*division, 1))), *division))
                .collect();
            let lower = floors
                .iter()
                .map(|(floor, division)| ratio(*floor, *division))
                .max()
                .expect("a division");
            if lower == x {
                return Some(Tick {
                    bar,
                    span,
                    fraction: x,
                });
            }
            let upper = floors
                .iter()
                .map(|(floor, division)| ratio(floor + 1, *division))
                .min()
                .expect("a division");
            let later = if upper < ratio(1, 1) {
                Some(Tick {
                    bar,
                    span,
                    fraction: upper,
                })
            } else {
                first_after(bar, span)
            };
            (
                Some(Tick {
                    bar,
                    span,
                    fraction: lower,
                }),
                later,
            )
        };
        nearest_of(tl, time, earlier.into_iter().chain(later).collect())
    }

    /// Every tick of `divisions` in bars `from..=to`, once each, ascending by
    /// time.
    pub fn all_ticks(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        from: u64,
        to: u64,
    ) -> Vec<(BigRational, Tick)> {
        let mut found: Vec<(BigRational, Tick)> = Vec::new();
        for bar in from.max(1)..=to {
            for span in 0..tl.spans() {
                let fractions: BTreeSet<BigRational> = tl
                    .available(divisions, span)
                    .into_iter()
                    .flat_map(|division| (0..division).map(move |step| ratio(step, division)))
                    .collect();
                for fraction in fractions {
                    found.push((
                        tl.time_at(bar, span, &fraction),
                        Tick {
                            bar,
                            span,
                            fraction,
                        },
                    ));
                }
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    }

    /// The brute force: the nearest tick among every tick of the bars within
    /// `reach` of the time's bar, the later on a tie.
    pub fn quantize_scan(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        time: &BigRational,
        reach: u64,
    ) -> Option<Tick> {
        if !tl.any_available(divisions) {
            return None;
        }
        let bar = floor_u64(&(time / tl.bar_length())) + 1;
        let ticks = all_ticks(tl, divisions, bar.saturating_sub(reach), bar + reach);
        nearest_of(tl, time, ticks.into_iter().map(|(_, tick)| tick).collect())
    }

    /// The nearest tick by the search, checked against the scan when the scan is
    /// affordable. `TickBar` when it is in a bar above the limit.
    pub fn quantize(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        time: &BigRational,
        scan_reach: u64,
    ) -> Result<Option<Tick>, Fault> {
        let found = quantize_search(tl, divisions, time);
        if tl.ticks_per_bar(divisions) * (2 * scan_reach + 1) <= 1_500 {
            let scanned = quantize_scan(tl, divisions, time, scan_reach);
            assert_eq!(
                found, scanned,
                "the search and the scan disagree at {time} on {:?} with {divisions:?}",
                tl.request
            );
        }
        match found {
            Some(tick) if tick.bar > BAR_LIMIT => Err(Fault::TickBar),
            other => Ok(other),
        }
    }

    // -- locate --------------------------------------------------------------------

    /// One answered time of a `locate` result, as the contract writes it.
    pub fn locate_entry(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        time: &BigRational,
        scan_reach: u64,
    ) -> Result<String, Fault> {
        let (bar, span, fraction) = tl.locate(time);
        if bar > BAR_LIMIT {
            return Err(Fault::LocatedBar);
        }
        let tick = quantize(tl, divisions, time, scan_reach)?;
        let point = point_text(tl, divisions, bar, span, &fraction, time)?;
        let Some(tick) = tick else {
            return Ok(format!("{{\"point\":{point}}}"));
        };
        let tick_time = tl.time_at(tick.bar, tick.span, &tick.fraction);
        let tick_point = point_text(
            tl,
            divisions,
            tick.bar,
            tick.span,
            &tick.fraction,
            &tick_time,
        )?;
        let residual = time - &tick_time;
        if !fits(&residual) {
            return Err(Fault::TooWide);
        }
        Ok(format!(
            "{{\"point\":{point},\"nearestTick\":{tick_point},\"residual\":{}}}",
            fraction_text(&residual)
        ))
    }

    /// The whole `locate` result text, or the first fault with its item.
    pub fn locate_result(
        tl: &Tl,
        times: &[TimeIn],
        divisions: &BTreeSet<u64>,
        scan_reach: u64,
    ) -> Result<String, (usize, Fault)> {
        let mut entries = Vec::new();
        for (index, time) in times.iter().enumerate() {
            let value = time_value(tl, time);
            entries.push(
                locate_entry(tl, divisions, &value, scan_reach).map_err(|fault| (index, fault))?,
            );
        }
        Ok(format!(
            "{{\"kind\":\"locate-result\",\"version\":\"0.3\",\"located\":[{}],\"unavailableSpans\":[{}]}}",
            entries.join(","),
            unavailable_spans(&tl.model, divisions).join(",")
        ))
    }

    // -- offset --------------------------------------------------------------------

    /// The target of an offset: bar, span (from 0), fraction and time.
    pub type Target = (u64, usize, BigRational, BigRational);

    pub fn offset_target(
        tl: &Tl,
        from: &(u64, usize, BigRational),
        amount: &BigRational,
        unit: Unit,
    ) -> Result<Target, Fault> {
        let spans = ratio(u64::try_from(tl.spans()).expect("small"), 1);
        let (bar, span, fraction, time) = if unit == Unit::Spans {
            let count = ratio(from.0 - 1, 1) * &spans
                + ratio(u64::try_from(from.1).expect("small"), 1)
                + &from.2
                + amount;
            if count < ratio(0, 1) {
                return Err(Fault::BeforeOrigin);
            }
            let bar = floor_u64(&(&count / &spans)).saturating_add(1);
            if bar > BAR_LIMIT {
                return Err(Fault::OffsetBar);
            }
            let whole = count.floor();
            let within = &count - &whole;
            let index = floor_u64(&(&count - ratio(bar - 1, 1) * &spans));
            let span = usize::try_from(index).expect("small");
            let time = tl.time_at(bar, span, &within);
            (bar, span, within, time)
        } else {
            let length = match unit {
                Unit::Frames => ratio(1, 1),
                Unit::Seconds => ratio(tl.request.sample_rate, 1),
                Unit::WholeNotes => tl.whole_note.clone(),
                Unit::Bars => tl.bar_length().clone(),
                Unit::Spans => unreachable!("handled above"),
            };
            let time = tl.time_at(from.0, from.1, &from.2) + amount * length;
            if time < ratio(0, 1) {
                return Err(Fault::BeforeOrigin);
            }
            let (bar, span, fraction) = tl.locate(&time);
            if bar > BAR_LIMIT {
                return Err(Fault::OffsetBar);
            }
            (bar, span, fraction, time)
        };
        Ok((bar, span, fraction, time))
    }

    /// The `offset` result text, or the first fault with its item.
    pub fn offset_result(
        tl: &Tl,
        items: &[ItemIn],
        divisions: &BTreeSet<u64>,
    ) -> Result<String, (usize, Fault)> {
        let mut points = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let from = (
                item.from.0,
                usize::try_from(item.from.1 - 1).expect("small"),
                rat(item.from.2, item.from.3),
            );
            let (bar, span, fraction, time) =
                offset_target(tl, &from, &rat(item.amount.0, item.amount.1), item.unit)
                    .map_err(|fault| (index, fault))?;
            points.push(
                point_text(tl, divisions, bar, span, &fraction, &time)
                    .map_err(|fault| (index, fault))?,
            );
        }
        Ok(format!(
            "{{\"kind\":\"offset-result\",\"version\":\"0.3\",\"points\":[{}],\"unavailableSpans\":[{}]}}",
            points.join(","),
            unavailable_spans(&tl.model, divisions).join(",")
        ))
    }

    // -- the files -------------------------------------------------------------------

    fn locate_file(
        name: &'static str,
        description: &str,
        request: &RefRequest,
        times: &[TimeIn],
        divisions: Option<&[u64]>,
    ) -> Document {
        let tl = Tl::new(request);
        let set: BTreeSet<u64> = divisions.unwrap_or_default().iter().copied().collect();
        let entries: Vec<String> = times
            .iter()
            .enumerate()
            .map(|(index, time)| {
                locate_entry(&tl, &set, &time_value(&tl, time), 2)
                    .unwrap_or_else(|fault| panic!("{name}: times[{index}]: {fault:?}"))
            })
            .collect();
        let expected = format!(
            "    \"kind\": \"locate-result\",\n    \"version\": \"0.3\",\n{}{}",
            list("located", &entries, false),
            list(
                "unavailableSpans",
                &unavailable_spans(&tl.model, &set),
                true
            )
        );
        Document {
            folder: "locate",
            name,
            text: example_file(
                name,
                description,
                &locate_request(&tl, times, divisions),
                &expected,
            ),
        }
    }

    fn offset_file(
        name: &'static str,
        description: &str,
        request: &RefRequest,
        items: &[ItemIn],
        divisions: Option<&[u64]>,
    ) -> Document {
        let tl = Tl::new(request);
        let set: BTreeSet<u64> = divisions.unwrap_or_default().iter().copied().collect();
        let result = offset_result(&tl, items, &set)
            .unwrap_or_else(|(index, fault)| panic!("{name}: items[{index}]: {fault:?}"));
        // The layout of the file: one point to a line.
        let points: Vec<String> = {
            let inner = result
                .split_once("\"points\":[")
                .and_then(|(_, rest)| rest.rsplit_once("],\"unavailableSpans\""))
                .map(|(points, _)| points.to_owned())
                .expect("the result has points");
            split_top_level(&inner)
        };
        let expected = format!(
            "    \"kind\": \"offset-result\",\n    \"version\": \"0.3\",\n{}{}",
            list("points", &points, false),
            list(
                "unavailableSpans",
                &unavailable_spans(&tl.model, &set),
                true
            )
        );
        Document {
            folder: "offset",
            name,
            text: example_file(
                name,
                description,
                &offset_request(&tl, items, divisions),
                &expected,
            ),
        }
    }

    /// Splits `{...},{...}` into its objects (the text holds no braces inside
    /// strings).
    fn split_top_level(text: &str) -> Vec<String> {
        let mut parts = Vec::new();
        let (mut depth, mut start) = (0_i32, 0_usize);
        for (index, character) in text.char_indices() {
            match character {
                '{' => depth += 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(text[start..index].to_owned());
                    start = index + 1;
                }
                _ => {}
            }
        }
        if !text[start..].is_empty() {
            parts.push(text[start..].to_owned());
        }
        parts
    }

    /// `2^127 - 1`, the largest component a request may write.
    const D: i128 = BOUND;

    /// All 21 documents: 12 in `fixtures/locate/`, then 9 in `fixtures/offset/`.
    #[allow(clippy::too_many_lines)]
    pub fn documents() -> Vec<Document> {
        let seconds = TimeIn::Seconds;
        let nearest_b = || with_nearest(timeline_b());
        let ta = timeline_a;
        vec![
            locate_file(
                "locate-origin-and-first-frames",
                "TA: the origin and the first frames of bar 1 (no divisions).",
                &ta(),
                &[frame(0), frame(1), seconds(1, 48_000), frame(95_999)],
                None,
            ),
            locate_file(
                "locate-span-and-bar-boundaries",
                "TC (7/8 grouped 2+2+3): a boundary belongs to the later span and a bar line to the later bar, from frames and from seconds.",
                &timeline_c(),
                &[
                    frame(23_999),
                    frame(24_000),
                    frame(47_999),
                    frame(48_000),
                    frame(83_999),
                    frame(84_000),
                    seconds(7, 4),
                ],
                None,
            ),
            locate_file(
                "locate-bar-line-between-frames",
                "TB: bar 2 starts at frame 82,687 + 1/2; frames either side and the bar line itself, with nearest.",
                &nearest_b(),
                &[
                    frame(82_687),
                    TimeIn::Frame {
                        frame: 82_687,
                        remainder: Some((1, 2)),
                    },
                    frame(82_688),
                ],
                None,
            ),
            locate_file(
                "locate-seconds-and-frames-agree",
                "TA: 1/10 second and frame 4,800 are the same time; a time between frames keeps its exact remainder.",
                &with_nearest(ta()),
                &[seconds(1, 10), frame(4_800), seconds(1, 7)],
                None,
            ),
            locate_file(
                "locate-last-representable-bar",
                "TE: the last whole frame before bar 1,010,001 is in bar 1,010,000.",
                &timeline_e(),
                &[frame(73_075_078_124)],
                None,
            ),
            locate_file(
                "quantize-5-6-ties-and-residuals",
                "TA, divisions [5, 6]: the 1/6 and 1/5 ticks are 4,000 and 4,800; their midpoint 4,400 is a tie that goes to the later tick; the residual is the time minus the tick.",
                &ta(),
                &[
                    frame(0),
                    frame(4_800),
                    frame(4_400),
                    frame(4_399),
                    frame(4_401),
                ],
                Some(&[5, 6]),
            ),
            locate_file(
                "quantize-tie-across-a-beat",
                "TA, divisions [3]: frame 20,000 is 4,000 frames from the 2/3 tick at 16,000 and from the next beat at 24,000; the later tick wins.",
                &ta(),
                &[frame(20_000)],
                Some(&[3]),
            ),
            locate_file(
                "quantize-tie-across-a-bar-line",
                "TA, divisions [1] (span starts): 12,000 and 84,000 are exact midpoints, the second across the bar line; both go to the later tick.",
                &ta(),
                &[frame(12_000), frame(84_000)],
                Some(&[1]),
            ),
            locate_file(
                "quantize-skips-spans-with-no-available-division",
                "TC, division 30,000: available only in the 36,000-frame span 3 (step 1.2 frames); spans 1 and 2 have none. A time in an unavailable span is snapped across it, even into the previous bar.",
                &timeline_c(),
                &[frame(24_000), frame(96_000)],
                Some(&[30_000]),
            ),
            locate_file(
                "quantize-no-division-available",
                "TA, division 24,001: the step is shorter than a frame in every span, so there is no tick: no nearestTick and no residual, and unavailableSpans says why.",
                &ta(),
                &[frame(4_800)],
                Some(&[24_001]),
            ),
            locate_file(
                "quantize-with-nearest-frame-and-seconds",
                "TB, divisions [4], nearest: 1/2 second is 22,050 frames; the tick before it is (1, 2, 0) at 20,671 + 7/8.",
                &nearest_b(),
                &[seconds(1, 2)],
                Some(&[4]),
            ),
            locate_file(
                "locate-wide-intermediate-fits",
                "TX: the time of the 0.2 fixture resolve-wide-intermediate-fits (frame 239,999,760,000,000,000,000 + 60,000,000,000,000/10,000,000,000,000,000,051) located: the intermediates are wide, every reduced output fits.",
                &timeline_x(),
                &[TimeIn::Frame {
                    frame: 239_999_760_000_000_000_000,
                    remainder: Some((60_000_000_000_000, 10_000_000_000_000_000_051)),
                }],
                None,
            ),
            offset_file(
                "offset-dotted-eighth-over-a-beat",
                "TA: from (1, 1, 3/4) by 3/16 whole notes (a dotted eighth, 18,000 frames) lands in span 2.",
                &ta(),
                &[by((1, 1, 3, 4), (3, 16), Unit::WholeNotes)],
                None,
            ),
            offset_file(
                "offset-push-over-a-bar-line",
                "TB, nearest: 10 frames before the bar line of bar 2 is in bar 1, span 4.",
                &nearest_b(),
                &[by((2, 1, 0, 1), (-10, 1), Unit::Frames)],
                None,
            ),
            offset_file(
                "offset-spans-in-7-8",
                "TC (2+2+3): a span is one unit however long it is; the fraction is kept.",
                &timeline_c(),
                &[
                    by((1, 3, 1, 2), (1, 1), Unit::Spans),
                    by((1, 1, 0, 1), (3, 2), Unit::Spans),
                    by((1, 1, 0, 1), (7, 2), Unit::Spans),
                ],
                None,
            ),
            offset_file(
                "offset-bars-seconds-frames-agree",
                "TA: half a bar, a third of a second and 16,000 frames, in their own units.",
                &ta(),
                &[
                    by((1, 4, 1, 2), (1, 2), Unit::Bars),
                    by((1, 1, 0, 1), (1, 3), Unit::Seconds),
                    by((1, 1, 0, 1), (16_000, 1), Unit::Frames),
                ],
                None,
            ),
            offset_file(
                "offset-to-and-from-the-origin",
                "TA: an offset may land exactly on the origin; the origin plus zero is the origin.",
                &ta(),
                &[
                    by((1, 2, 0, 1), (-24_000, 1), Unit::Frames),
                    by((1, 1, 1, 4), (-1, 8), Unit::Seconds),
                    by((1, 1, 0, 1), (0, 1), Unit::Frames),
                ],
                None,
            ),
            offset_file(
                "offset-lands-on-span-and-bar-boundaries",
                "TC: a landing exactly on a span boundary is the later span with fraction 0; on a bar line, the later bar.",
                &timeline_c(),
                &[
                    by((1, 1, 0, 1), (1, 1), Unit::Spans),
                    by((1, 1, 0, 1), (3, 1), Unit::Spans),
                    by((1, 1, 0, 1), (84_000, 1), Unit::Frames),
                    by((1, 1, 0, 1), (1, 1), Unit::Bars),
                    by((1, 3, 35_999, 36_000), (1, 1), Unit::Frames),
                    by((2, 1, 0, 1), (-1, 1), Unit::Frames),
                ],
                None,
            ),
            offset_file(
                "offset-last-nameable-bar",
                "TA: bar 1,010,000 is the last bar a coordinate can name.",
                &ta(),
                &[
                    by((1, 1, 0, 1), (1_009_999, 1), Unit::Bars),
                    by((1, 1, 1, 2), (1_009_999, 1), Unit::Bars),
                ],
                None,
            ),
            offset_file(
                "offset-with-divisions-and-nearest",
                "TA, divisions [3, 4], nearest: the target's membership is listed, as in resolve.",
                &with_nearest(ta()),
                &[
                    by((1, 1, 0, 1), (1, 3), Unit::Spans),
                    by((1, 1, 0, 1), (1, 4), Unit::Spans),
                    by((1, 1, 0, 1), (1, 5), Unit::Spans),
                ],
                Some(&[3, 4]),
            ),
            offset_file(
                "offset-source-beyond-bound-target-fits",
                "TX (0.000001 BPM, 1 MHz): the source coordinate is the one of the raw case resolve-output-beyond-bound, whose seconds need a numerator beyond 2^127 - 1, so resolving it fails; offsetting it by -1/(2^127 - 1) of a span lands on a span start whose outputs all fit.",
                &timeline_x(),
                &[
                    by((1_000_000, 1, 1, D), (-1, D), Unit::Spans),
                    by((1_000_000, 1, 1, D), (-60_000_000_000_000, D), Unit::Frames),
                ],
                None,
            ),
        ]
    }

    // -- random timelines and requests (for the seeded matrix and the properties) ----

    /// A small deterministic generator (SplitMix64).
    pub struct Rng(pub u64);

    impl Rng {
        pub fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        pub fn below(&mut self, bound: u64) -> u64 {
            self.next() % bound
        }

        pub fn pick<T: Clone>(&mut self, items: &[T]) -> T {
            items[usize::try_from(self.next() % items.len() as u64).expect("small")].clone()
        }
    }

    /// A random timeline of the kinds the matrix uses.
    pub fn random_timeline(rng: &mut Rng) -> RefRequest {
        let meters: [(u64, u64, &[u64]); 7] = [
            (4, 4, &[1, 1, 1, 1]),
            (3, 4, &[1, 1, 1]),
            (6, 8, &[3, 3]),
            (7, 8, &[2, 2, 3]),
            (5, 4, &[3, 2]),
            (7, 8, &[3, 2, 2]),
            (9, 8, &[2, 3, 2, 2]),
        ];
        let (numerator, denominator, grouping) = rng.pick(&meters);
        RefRequest {
            tempo_text: rng
                .pick(&["120", "128", "133.3", "90.5", "200", "37.25", "60"])
                .to_owned(),
            note: rng.pick(&["quarter", "eighth", "half"]).to_owned(),
            dotted: rng.below(5) == 0,
            numerator,
            denominator,
            grouping: grouping.to_vec(),
            sample_rate: rng.pick(&[44_100, 48_000, 96_000, 22_050, 8_000]),
            nearest: rng.below(3) == 0,
            ..cases::base()
        }
    }

    /// A random set of divisions, small enough for the scan.
    pub fn random_divisions(rng: &mut Rng) -> Vec<u64> {
        let pool = [1_u64, 2, 3, 4, 5, 6, 7, 8, 12, 16, 24];
        let count = rng.below(4);
        let mut chosen: Vec<u64> = (0..count).map(|_| rng.pick(&pool)).collect();
        // Now and then a division that is too fine for most spans.
        if rng.below(8) == 0 {
            chosen.push(rng.pick(&[30_000, 24_001, 1_000_000]));
        }
        chosen
    }

    pub fn tl_bars_to_frames(tl: &Tl, bars: u64) -> BigRational {
        ratio(bars, 1) * tl.bar_length()
    }

    /// A random time, often near a tick, a boundary or the end of the last bar.
    pub fn random_time(rng: &mut Rng, tl: &Tl, divisions: &[u64]) -> TimeIn {
        let end = tl_bars_to_frames(tl, BAR_LIMIT);
        let bar = match rng.below(6) {
            0 => 1,
            1 => rng.pick(&[2, 3]),
            2 => BAR_LIMIT,
            _ => rng.below(5_000) + 1,
        };
        let span = usize::try_from(rng.below(tl.spans() as u64)).expect("small");
        let fraction = if divisions.is_empty() || rng.below(3) == 0 {
            ratio(rng.below(40), 40)
        } else {
            let division = rng.pick(divisions);
            ratio(rng.below(division), division)
        };
        let near = tl.time_at(bar, span, &fraction);
        let jitter = match rng.below(5) {
            0 => ratio(0, 1),
            1 => ratio(1, 7),
            2 => rat(-3, 2),
            3 => ratio(rng.below(20_000), 1),
            _ => ratio(rng.below(1_000), rng.below(15) + 1),
        };
        let mut time = near + jitter;
        if rng.below(12) == 0 {
            // The last frames of the last nameable bar and the first beyond it.
            time = &end - ratio(rng.below(30_000), rng.below(5) + 1);
        }
        if time < ratio(0, 1) {
            time = ratio(0, 1);
        }
        match rng.below(4) {
            0 => {
                // The same time as seconds, exactly.
                let seconds = &time / ratio(tl.request.sample_rate, 1);
                TimeIn::Seconds(
                    seconds.numer().to_string().parse().expect("n"),
                    seconds.denom().to_string().parse().expect("d"),
                )
            }
            _ => exact_time(&time),
        }
    }

    /// A random offset item on the timeline.
    pub fn random_item(rng: &mut Rng, tl: &Tl) -> ItemIn {
        let bar = match rng.below(5) {
            0 => 1,
            1 => BAR_LIMIT,
            _ => rng.below(3_000) + 1,
        };
        let span = rng.below(tl.spans() as u64) + 1;
        let denominator = rng.pick(&[1_i128, 2, 3, 5, 7, 11]);
        let numerator = i128::from(rng.below(u64::try_from(denominator).expect("small")));
        let unit = rng.pick(&Unit::ALL);
        let scale = match unit {
            Unit::Frames => 200_000,
            Unit::Seconds => 20,
            Unit::WholeNotes | Unit::Spans => 12,
            Unit::Bars => 6,
        };
        let amount = (
            i128::from(rng.below(2 * scale + 1)) - i128::from(scale),
            rng.pick(&[1_i128, 2, 3, 7, 16]),
        );
        by((bar, span, numerator, denominator), amount, unit)
    }
}

/// Writes the 21 success documents of the 0.3 operations into `fixtures/locate/`
/// and `fixtures/offset/`, each the independent model's answer (the second
/// implementation, beside the Python `Fraction` model that wrote the committed
/// files). When `TIMETRAVEL_REGENERATE_DIR` is set they go to that folder
/// instead, a scratch comparison that touches no fixture. A file over the size
/// limit is refused before anything is written.
#[test]
#[ignore = "writes fixtures/locate and fixtures/offset; run on purpose with --ignored --exact regenerate_timing_examples"]
fn regenerate_timing_examples() {
    let root = std::env::var_os("TIMETRAVEL_REGENERATE_DIR")
        .map_or_else(fixtures_directory, PathBuf::from);
    let documents = timing::documents();
    for document in &documents {
        assert!(
            document.text.len() <= timing::SIZE_LIMIT,
            "{} would be {} bytes, over the {} byte limit",
            document.name,
            document.text.len(),
            timing::SIZE_LIMIT
        );
    }
    for document in documents {
        let path = root
            .join(document.folder)
            .join(format!("{}.json", document.name));
        let folder = path.parent().expect("a folder");
        fs::create_dir_all(folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
        fs::write(&path, document.text)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    }
}

fn fixtures_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// The path of one operation file.
fn operation_path(folder: &str, name: &str) -> PathBuf {
    fixtures_directory()
        .join(folder)
        .join(format!("{name}.json"))
}

#[test]
fn operations_the_set_is_two_envelope_eight_resolve_four_reexpress_and_three_inverse_files() {
    let documents = operations::documents();
    let count = |folder: &str| documents.iter().filter(|d| d.folder == folder).count();
    assert_eq!(documents.len(), 14 + 3);
    assert_eq!(
        (
            count("envelope"),
            count("resolve"),
            count("reexpress"),
            count("inverse")
        ),
        (2, 8, 4, 3)
    );
    let names: std::collections::BTreeSet<&str> = documents.iter().map(|d| d.name).collect();
    assert_eq!(names.len(), documents.len(), "the names are unique");
    // 20 inverse pairs in all: six, six and eight.
    let pairs: usize = documents
        .iter()
        .filter(|d| d.folder == "inverse")
        .map(|d| d.text.matches("\"elapsedSeconds\"").count())
        .sum();
    assert_eq!(pairs, 20);
}

#[test]
fn operations_the_inverse_pairs_are_exact_inverses_in_both_directions() {
    // `documents()` asserts it for every pair as it writes the pair: a pair whose
    // time does not locate back to its coordinate stops the writer. Here it runs.
    let documents = operations::documents();
    assert_eq!(
        documents.iter().filter(|d| d.folder == "inverse").count(),
        3
    );
}

#[test]
fn operations_the_model_finds_the_coordinate_of_a_time_with_the_boundary_in_the_later_span() {
    let request = cases::base();
    let timeline = model::timeline(&request);
    // 48,000 frames is the start of span 3 of 4/4 at 120 BPM and 48 kHz, which
    // is also the end of span 2: it belongs to span 3.
    let located = operations::coordinate_of(&timeline, &operations::rat(48_000, 1));
    assert_eq!((located.bar, located.span), (1, 3));
    assert_eq!(located.fraction, operations::rat(0, 1));
    // The bar line, 96,000 frames, belongs to bar 2, span 1.
    let located = operations::coordinate_of(&timeline, &operations::rat(96_000, 1));
    assert_eq!((located.bar, located.span), (2, 1));
    // A time between frames: 1/7 of a beat is 24,000/7 frames.
    let located = operations::coordinate_of(&timeline, &operations::rat(24_000, 7));
    assert_eq!((located.bar, located.span), (1, 1));
    assert_eq!(located.fraction, operations::rat(1, 7));
}

#[test]
fn operations_hand_worked_numbers_of_the_contract_draft() {
    let documents = operations::documents();
    let text = |name: &str| {
        documents
            .iter()
            .find(|document| document.name == name)
            .unwrap_or_else(|| panic!("no document {name}"))
            .text
            .replace(char::is_whitespace, "")
    };
    // RS1: 3,428 + 4/7 frames, nearest 3,429, seconds 1/14, division 7.
    let one_seventh = text("resolve-one-seventh-matches-grid");
    assert!(one_seventh.contains(
        "\"time\":{\"frame\":\"3428\",\"remainder\":{\"numerator\":\"4\",\"denominator\":\"7\"}},\"elapsedSeconds\":{\"numerator\":\"1\",\"denominator\":\"14\"},\"frames\":[\"3428\",\"3429\"],\"nearestFrame\":\"3429\",\"divisions\":[7]"
    ));
    // RS5: every reduced output fits although the time as one fraction does not.
    let wide = text("resolve-wide-intermediate-fits");
    assert!(wide.contains("\"time\":{\"frame\":\"239999760000000000000\",\"remainder\":{\"numerator\":\"60000000000000\",\"denominator\":\"10000000000000000051\"}}"));
    assert!(wide.contains("\"elapsedSeconds\":{\"numerator\":\"2399997600000000012239987820000000\",\"denominator\":\"10000000000000000051\"}"));
    // RS6: unreduced inputs are accepted (sent as 2/14, once, in the request) and
    // returned reduced (1/7).
    let unreduced = text("resolve-unreduced-input");
    assert_eq!(
        unreduced
            .matches("\"numerator\":\"2\",\"denominator\":\"14\"")
            .count(),
        1
    );
    assert!(unreduced.contains("\"coordinate\":{\"bar\":1,\"span\":1,\"fraction\":{\"numerator\":\"1\",\"denominator\":\"7\"}}"));
    // RS7: 24,001 is listed unavailable in all four spans and never a member: the
    // request is the only place that holds both divisions together.
    let unavailable = text("resolve-unavailable-division");
    assert_eq!(unavailable.matches("\"division\":24001").count(), 4);
    assert_eq!(unavailable.matches("\"divisions\":[6,24001]").count(), 1);
    assert_eq!(unavailable.matches("\"divisions\":[6]").count(), 2);
    // RE3: frame 1 at 48 kHz is 147/160 of a frame at 44.1 kHz.
    let frame = text("reexpress-frame-input");
    assert!(frame.contains(
        "\"time\":{\"frame\":\"0\",\"remainder\":{\"numerator\":\"147\",\"denominator\":\"160\"}}"
    ));
    // RE4: the bar line comes back exactly at its own rate.
    let bar_line = text("reexpress-bar-line-at-its-own-rate");
    assert!(bar_line.contains("\"sampleRate\":44100,\"time\":{\"frame\":\"82687\",\"remainder\":{\"numerator\":\"1\",\"denominator\":\"2\"}},\"frames\":[\"82687\",\"82688\"],\"nearestFrame\":\"82688\""));
}

#[test]
fn operations_each_committed_file_equals_what_the_model_writes() {
    for document in operations::documents() {
        let path = operation_path(document.folder, document.name);
        let committed = fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "{}: {error} (write the operation files with: {})",
                path.display(),
                operations::COMMAND
            )
        });
        assert!(
            committed == document.text,
            "{}: {}",
            path.display(),
            text_difference(&committed, &document.text)
        );
    }
}

#[test]
fn operations_each_file_is_at_most_60000_bytes() {
    for document in operations::documents() {
        assert!(
            document.text.len() <= operations::SIZE_LIMIT,
            "{} would be {} bytes, over the {} byte limit",
            document.name,
            document.text.len(),
            operations::SIZE_LIMIT
        );
    }
}

/// Writes the 17 operation examples and the three inverse files into
/// `fixtures/envelope/`, `fixtures/resolve/`, `fixtures/reexpress/` and
/// `fixtures/inverse/`, each the independent model's answer. The 19 error
/// documents of `fixtures/raw/` are written by hand and not here. A file over
/// the size limit is refused before anything is written, and every inverse
/// pair must be its own inverse in both directions before its file is made.
#[test]
#[ignore = "writes fixtures/envelope, resolve, reexpress and inverse; run on purpose with --ignored --exact regenerate_operation_examples"]
fn regenerate_operation_examples() {
    let documents = operations::documents();
    for document in &documents {
        assert!(
            document.text.len() <= operations::SIZE_LIMIT,
            "{} would be {} bytes, over the {} byte limit",
            document.name,
            document.text.len(),
            operations::SIZE_LIMIT
        );
    }
    for document in documents {
        let path = operation_path(document.folder, document.name);
        let folder = path.parent().expect("a folder");
        fs::create_dir_all(folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
        fs::write(&path, document.text)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    }
}

// ===========================================================================
// The 0.3 operations: the model's files, the seeded matrix and the properties
// ===========================================================================

mod timing_checks {
    //! The independent model of `locate`, quantization and `offset`
    //! (`super::timing`) against the committed fixtures and the engine.
    //!
    //! * the 21 success documents the model writes equal the committed files
    //!   (computed by a second independent implementation, a Python `Fraction`
    //!   model) and the engine's answers, as parsed values: a disagreement among
    //!   the three is a finding, never a reason to edit a fixture;
    //! * a seeded matrix of generated `locate` and `offset` requests, with the
    //!   expected output computed by the model at test time;
    //! * the properties of the contract draft, each asserted only for requests
    //!   whose required reduced outputs fit; where an output does not fit the
    //!   request is a refusal, and the model says which.

    use std::collections::BTreeSet;
    use std::fs;
    use std::path::PathBuf;

    use num_rational::BigRational;
    use timetravel_contract::fixtures::parse_operation_example;
    use timetravel_contract::{
        Answer, AnswerOutcome, ContractError, ErrorCode, LocateResult, OffsetResult, Position,
        decode_answer, decode_any_request,
    };
    use timetravel_engine::api::answer_any_encoded;

    use super::model::ratio;
    use super::operations::rat;
    use super::timing::{
        self, BAR_LIMIT, Fault, ItemIn, Rng, TimeIn, Tl, Unit, all_ticks, documents, exact_time,
        fits, frame, locate_request, locate_result, offset_request, offset_result, offset_target,
        quantize_search, random_divisions, random_item, random_time, random_timeline, time_value,
    };
    use super::{fixtures_directory, text_difference};

    fn path_of(folder: &str, name: &str) -> PathBuf {
        fixtures_directory()
            .join(folder)
            .join(format!("{name}.json"))
    }

    // -- the files ---------------------------------------------------------------------

    #[test]
    fn timing_the_set_is_twelve_locate_and_nine_offset_files() {
        let documents = documents();
        let count = |folder: &str| documents.iter().filter(|d| d.folder == folder).count();
        assert_eq!(documents.len(), 21);
        assert_eq!((count("locate"), count("offset")), (12, 9));
        let names: BTreeSet<&str> = documents.iter().map(|d| d.name).collect();
        assert_eq!(names.len(), 21, "the names are unique");
        for document in &documents {
            assert!(
                document.text.len() <= timing::SIZE_LIMIT,
                "{} would be {} bytes, over the {} byte limit",
                document.name,
                document.text.len(),
                timing::SIZE_LIMIT
            );
        }
    }

    #[test]
    fn timing_each_committed_file_equals_the_model_and_the_engine_as_parsed_values() {
        for document in documents() {
            let path = path_of(document.folder, document.name);
            let committed_text = fs::read_to_string(&path).unwrap_or_else(|error| {
                panic!(
                    "{}: {error} (write the files with: {})",
                    path.display(),
                    timing::COMMAND
                )
            });
            let committed = parse_operation_example(&committed_text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            let written = parse_operation_example(&document.text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", document.name));
            // The Python model's file and the Rust model's file say the same.
            assert_eq!(committed.name, written.name);
            assert_eq!(
                committed.description, written.description,
                "{}",
                document.name
            );
            assert_eq!(
                decode_any_request(committed.request.as_bytes()),
                decode_any_request(written.request.as_bytes()),
                "{}: the requests",
                document.name
            );
            assert_eq!(
                committed.expected, written.expected,
                "{}: the Python model and the Rust model disagree",
                document.name
            );
            // And the engine says it too.
            let AnswerOutcome::Answer(expected) = &committed.expected else {
                panic!("{}: a success document", document.name);
            };
            let actual = answer_any_encoded(committed.request.as_bytes());
            assert_eq!(
                actual.as_ref().ok(),
                Some(expected),
                "{}: the engine disagrees with the two models",
                document.name
            );
        }
    }

    #[test]
    fn timing_each_committed_file_is_what_the_model_writes_byte_for_byte() {
        for document in documents() {
            let path = path_of(document.folder, document.name);
            let committed = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert!(
                committed == document.text,
                "{}: {}",
                path.display(),
                text_difference(&committed, &document.text)
            );
        }
    }

    #[test]
    fn timing_hand_worked_numbers_of_the_draft() {
        let documents = documents();
        let text = |name: &str| {
            documents
                .iter()
                .find(|document| document.name == name)
                .unwrap_or_else(|| panic!("no document {name}"))
                .text
                .replace(char::is_whitespace, "")
        };
        // The tie of {5, 6} at frame 4,400 goes to the 1/5 tick at 4,800: -400.
        let ties = text("quantize-5-6-ties-and-residuals");
        assert!(ties.contains("\"residual\":{\"numerator\":\"-400\",\"denominator\":\"1\"}"));
        assert!(ties.contains("\"residual\":{\"numerator\":\"399\",\"denominator\":\"1\"}"));
        assert!(ties.contains("\"residual\":{\"numerator\":\"-399\",\"denominator\":\"1\"}"));
        // The tie across a bar line: 84,000 is 12,000 from 72,000 and from the bar
        // line; the later tick, bar 2, wins.
        let bar_line = text("quantize-tie-across-a-bar-line");
        assert_eq!(
            bar_line
                .matches("\"residual\":{\"numerator\":\"-12000\",\"denominator\":\"1\"}")
                .count(),
            2
        );
        // Snapping across unavailable spans into the previous bar.
        let skips = text("quantize-skips-spans-with-no-available-division");
        assert!(skips.contains("\"residual\":{\"numerator\":\"60006\",\"denominator\":\"5\"}"));
        assert!(skips.contains("\"residual\":{\"numerator\":\"-24000\",\"denominator\":\"1\"}"));
        // No division available: no tick and no residual.
        let none = text("quantize-no-division-available");
        assert!(!none.contains("\"nearestTick\":") && !none.contains("\"residual\":"));
        assert_eq!(none.matches("\"division\":24001").count(), 4);
        // Both items of the source-beyond-bound case are the same target.
        let wide = text("offset-source-beyond-bound-target-fits");
        let target = "{\"coordinate\":{\"bar\":1000000,\"span\":1,\"fraction\":{\"numerator\":\"0\",\"denominator\":\"1\"}},\"time\":{\"frame\":\"239999760000000000000\",\"remainder\":{\"numerator\":\"0\",\"denominator\":\"1\"}},\"elapsedSeconds\":{\"numerator\":\"239999760000000\",\"denominator\":\"1\"},\"frames\":[\"239999760000000000000\"],\"divisions\":[]}";
        assert_eq!(wide.matches(target).count(), 2);
        // The wide-intermediate locate keeps every reduced output.
        let located = text("locate-wide-intermediate-fits");
        assert!(located.contains("\"elapsedSeconds\":{\"numerator\":\"2399997600000000012239987820000000\",\"denominator\":\"10000000000000000051\"}"));
        // A dotted eighth over a beat.
        let dotted = text("offset-dotted-eighth-over-a-beat");
        assert!(dotted.contains("\"coordinate\":{\"bar\":1,\"span\":2,\"fraction\":{\"numerator\":\"1\",\"denominator\":\"2\"}}"));
    }

    // -- the engine, for comparison ------------------------------------------------------

    fn locate_engine(text: &str) -> Result<LocateResult, ContractError> {
        match answer_any_encoded(text.as_bytes())? {
            Answer::Locate(result) => Ok(result),
            other => panic!("a locate result was expected, got {other:?}"),
        }
    }

    fn offset_engine(text: &str) -> Result<OffsetResult, ContractError> {
        match answer_any_encoded(text.as_bytes())? {
            Answer::Offset(result) => Ok(result),
            other => panic!("an offset result was expected, got {other:?}"),
        }
    }

    /// The model's answer, parsed as the contract reads a result.
    fn parsed(model: &str) -> Answer {
        match decode_answer(model) {
            Ok(AnswerOutcome::Answer(answer)) => answer,
            other => panic!("the model's text is not a result: {other:?}: {model}"),
        }
    }

    /// What the engine must say for a fault of the model at `index`.
    fn assert_fault(label: &str, error: &ContractError, list: &str, index: usize, fault: Fault) {
        let (code, rule, field) = match fault {
            Fault::LocatedBar | Fault::TickBar => {
                (ErrorCode::LimitExceeded, None, format!("{list}[{index}]"))
            }
            Fault::OffsetBar => (
                ErrorCode::LimitExceeded,
                None,
                format!("{list}[{index}].by"),
            ),
            Fault::BeforeOrigin => (
                ErrorCode::InvalidField,
                Some("before-origin"),
                format!("{list}[{index}].by"),
            ),
            Fault::TooWide => (
                ErrorCode::UnrepresentableValue,
                Some("exact-value-bound"),
                format!("{list}[{index}]"),
            ),
        };
        assert_eq!(error.code, code, "{label}: {error:?}");
        assert_eq!(error.field.as_deref(), Some(field.as_str()), "{label}");
        if let Some(rule) = rule {
            assert_eq!(error.rule.as_deref(), Some(rule), "{label}");
        }
        assert_eq!(error.version, "0.3", "{label}");
    }

    fn set_of(divisions: &[u64]) -> BTreeSet<u64> {
        divisions.iter().copied().collect()
    }

    fn divisions_option(divisions: &[u64]) -> Option<&[u64]> {
        (!divisions.is_empty()).then_some(divisions)
    }

    // -- the seeded matrix -----------------------------------------------------------------

    /// Counts what a chunk of the matrix produced.
    #[derive(Default)]
    struct Tally {
        answered: u32,
        faults: u32,
        ticks: u32,
    }

    fn compare_locate_chunk(seed: u64, requests: u32) -> Tally {
        let mut rng = Rng(seed);
        let mut tally = Tally::default();
        for case in 0..requests {
            let request = random_timeline(&mut rng);
            let tl = Tl::new(&request);
            let divisions = random_divisions(&mut rng);
            let set = set_of(&divisions);
            let count = rng.below(3) + 1;
            let times: Vec<TimeIn> = (0..count)
                .map(|_| random_time(&mut rng, &tl, &divisions))
                .collect();
            let text = locate_request(&tl, &times, divisions_option(&divisions));
            let label = format!("seed {seed:#x} case {case}: {text}");
            let engine = locate_engine(&text);
            match locate_result(&tl, &times, &set, 1) {
                Ok(model) => {
                    let engine = engine.unwrap_or_else(|error| panic!("{label}: {error:?}"));
                    assert_eq!(Answer::Locate(engine.clone()), parsed(&model), "{label}");
                    tally.answered += 1;
                    tally.ticks += u32::try_from(
                        engine
                            .located
                            .iter()
                            .filter(|entry| entry.nearest_tick.is_some())
                            .count(),
                    )
                    .expect("few");
                }
                Err((index, fault)) => {
                    let error = engine.expect_err(&label);
                    assert_fault(&label, &error, "times", index, fault);
                    tally.faults += 1;
                }
            }
        }
        tally
    }

    fn compare_offset_chunk(seed: u64, requests: u32) -> Tally {
        let mut rng = Rng(seed);
        let mut tally = Tally::default();
        for case in 0..requests {
            let request = random_timeline(&mut rng);
            let tl = Tl::new(&request);
            let divisions = random_divisions(&mut rng);
            let set = set_of(&divisions);
            let count = rng.below(3) + 1;
            let items: Vec<ItemIn> = (0..count).map(|_| random_item(&mut rng, &tl)).collect();
            let text = offset_request(&tl, &items, divisions_option(&divisions));
            let label = format!("seed {seed:#x} case {case}: {text}");
            let engine = offset_engine(&text);
            match offset_result(&tl, &items, &set) {
                Ok(model) => {
                    let engine = engine.unwrap_or_else(|error| panic!("{label}: {error:?}"));
                    assert_eq!(Answer::Offset(engine), parsed(&model), "{label}");
                    tally.answered += 1;
                }
                Err((index, fault)) => {
                    let error = engine.expect_err(&label);
                    assert_fault(&label, &error, "items", index, fault);
                    tally.faults += 1;
                }
            }
        }
        tally
    }

    #[test]
    fn timing_matrix_generated_locate_requests_equal_the_model_first_half() {
        let tally = compare_locate_chunk(0x30C4_7E01, 150);
        assert!(tally.answered > 60, "answered {}", tally.answered);
        assert!(tally.ticks > 40, "ticks {}", tally.ticks);
        assert!(tally.faults > 0, "no request was refused");
    }

    #[test]
    fn timing_matrix_generated_locate_requests_equal_the_model_second_half() {
        let tally = compare_locate_chunk(0x30C4_7E02, 150);
        assert!(tally.answered > 60, "answered {}", tally.answered);
        assert!(tally.ticks > 40, "ticks {}", tally.ticks);
    }

    #[test]
    fn timing_matrix_generated_offset_requests_equal_the_model() {
        let first = compare_offset_chunk(0x30C4_7E03, 400);
        let second = compare_offset_chunk(0x30C4_7E04, 400);
        assert!(first.answered + second.answered > 400);
        assert!(first.faults + second.faults > 20, "too few refusals");
    }

    #[test]
    fn timing_matrix_wide_values_are_refused_exactly_where_the_model_says() {
        // The timeline of the wide fixtures, with fractions and offsets whose
        // reduced denominators straddle 2^127 - 1.
        let request = super::operations::timeline_x();
        let tl = Tl::new(&request);
        let mut rng = Rng(0x57DE_57DE);
        let denominators: [i128; 6] = [
            10_000_000_000_000_000_051,
            i128::MAX,
            i128::MAX - 2,
            1 << 100,
            (1 << 64) + 13,
            1_000_003,
        ];
        let (mut kept, mut refused) = (0, 0);
        for case in 0..160 {
            let denominator = rng.pick(&denominators);
            let numerator = 1 + i128::from(rng.below(5));
            let bar = rng.pick(&[1_000_000_u64, 999_999, 1, 12_345]);
            let (items, label): (Vec<ItemIn>, String) = match rng.below(3) {
                0 => (
                    vec![timing::by(
                        (bar, 1, numerator, denominator),
                        (-numerator, denominator),
                        Unit::Spans,
                    )],
                    "spans".to_owned(),
                ),
                1 => (
                    vec![timing::by(
                        (bar, 1 + rng.below(4), 0, 1),
                        (numerator, denominator),
                        Unit::Frames,
                    )],
                    "frames".to_owned(),
                ),
                _ => (
                    vec![timing::by(
                        (bar, 2, numerator, denominator),
                        (numerator, denominator),
                        rng.pick(&[Unit::Bars, Unit::Seconds, Unit::WholeNotes]),
                    )],
                    "mixed".to_owned(),
                ),
            };
            let text = offset_request(&tl, &items, None);
            let model = offset_result(&tl, &items, &BTreeSet::new());
            let engine = offset_engine(&text);
            let label = format!("case {case} {label}: {text}");
            match model {
                Ok(model) => {
                    kept += 1;
                    assert_eq!(
                        Answer::Offset(engine.unwrap_or_else(|error| panic!("{label}: {error:?}"))),
                        parsed(&model),
                        "{label}"
                    );
                }
                Err((index, fault)) => {
                    refused += 1;
                    assert_fault(&label, &engine.expect_err(&label), "items", index, fault);
                }
            }
            // The same times, located (seconds with a wide denominator).
            let times = [
                TimeIn::Seconds(numerator, denominator),
                TimeIn::Seconds(1, 7),
            ];
            let text = locate_request(&tl, &times, None);
            let engine = locate_engine(&text);
            match locate_result(&tl, &times, &BTreeSet::new(), 1) {
                Ok(model) => {
                    kept += 1;
                    assert_eq!(
                        Answer::Locate(engine.unwrap_or_else(|error| panic!("{text}: {error:?}"))),
                        parsed(&model),
                        "{text}"
                    );
                }
                Err((index, fault)) => {
                    refused += 1;
                    assert_fault(&text, &engine.expect_err(&text), "times", index, fault);
                }
            }
        }
        assert!(kept > 40 && refused > 40, "kept {kept}, refused {refused}");
    }

    #[test]
    fn timing_cost_64_divisions_of_a_million_agree_with_the_models_neighbour_search() {
        // One span of 2,880,000 frames: every division is available. The model's
        // search (no scan: a bar would hold some 256 million ticks) and the
        // engine give the same tick and the same residual.
        let mut request = super::cases::base();
        request.tempo_text = "1".to_owned();
        let tl = Tl::new(&request);
        let divisions: Vec<u64> = (999_937..=1_000_000).collect();
        let set = set_of(&divisions);
        let mut rng = Rng(0xC057);
        let times: Vec<TimeIn> = (0..40)
            .map(|_| TimeIn::Frame {
                frame: i128::from(rng.below(40_000_000)),
                remainder: Some((i128::from(rng.below(6)), 7)),
            })
            .collect();
        let text = locate_request(&tl, &times, Some(&divisions));
        let engine = locate_engine(&text).expect("answered");
        for (time, entry) in times.iter().zip(&engine.located) {
            let value = time_value(&tl, time);
            let tick = quantize_search(&tl, &set, &value).expect("a tick");
            let tick_time = tl.time_at(tick.bar, tick.span, &tick.fraction);
            let expected = timing_residual(&value, &tick_time);
            let got = entry.residual.as_ref().expect("a residual");
            assert_eq!(
                format!("{}/{}", got.numerator, got.denominator),
                expected,
                "{time:?}"
            );
            let engine_tick = entry.nearest_tick.as_ref().expect("a tick");
            assert_eq!(
                engine_tick.coordinate.bar,
                i64::try_from(tick.bar).expect("a bar")
            );
            assert_eq!(
                engine_tick.coordinate.span,
                u64::try_from(tick.span + 1).expect("small")
            );
        }
    }

    fn timing_residual(time: &BigRational, tick: &BigRational) -> String {
        let residual = time - tick;
        format!("{}/{}", residual.numer(), residual.denom())
    }

    // -- the properties ------------------------------------------------------------------

    /// A value as the engine wrote it: `numerator/denominator`.
    fn value_of(numerator: &str, denominator: &str) -> BigRational {
        format!("{numerator}/{denominator}")
            .parse()
            .expect("a rational")
    }

    fn position_time(position: &Position) -> BigRational {
        BigRational::from_integer(position.time.frame.parse().expect("a frame"))
            + value_of(
                &position.time.remainder.numerator,
                &position.time.remainder.denominator,
            )
    }

    fn coordinate_text(position: &Position) -> String {
        format!(
            "{}:{}:{}/{}",
            position.coordinate.bar,
            position.coordinate.span,
            position.coordinate.fraction.numerator,
            position.coordinate.fraction.denominator
        )
    }

    fn resolve_request(tl: &Tl, bar: u64, span: u64, fraction: &BigRational) -> String {
        format!(
            "{{\"version\":\"0.3\",\"operation\":\"resolve\",{},\"points\":[{{\"bar\":{bar},\"span\":{span},\"fraction\":{{\"numerator\":\"{}\",\"denominator\":\"{}\"}}}}]}}",
            super::operations::timeline_fields(&tl.request),
            fraction.numer(),
            fraction.denom()
        )
    }

    #[test]
    fn timing_property_locate_then_resolve_and_resolve_then_locate() {
        let mut rng = Rng(0x10CA_7E5E);
        let (mut forward, mut backward) = (0, 0);
        for case in 0..220 {
            let request = random_timeline(&mut rng);
            let tl = Tl::new(&request);
            // resolve then locate: a coordinate to its time and back.
            let any_bar = rng.below(5_000) + 1;
            let bar = rng.pick(&[1_u64, 2, 777, BAR_LIMIT, any_bar]);
            let span = rng.below(tl.spans() as u64);
            let division = rng.pick(&[1_u64, 2, 3, 7, 11, 1_000]);
            let fraction = ratio(rng.below(division), division);
            let time = tl.time_at(bar, usize::try_from(span).expect("small"), &fraction);
            let label = format!("case {case}: {request:?} at {bar}:{span}:{fraction}");
            let resolved = {
                let text = resolve_request(&tl, bar, span + 1, &fraction);
                match answer_any_encoded(text.as_bytes()) {
                    Ok(Answer::Resolve(result)) => result,
                    other => panic!("{label}: {other:?}"),
                }
            };
            assert_eq!(position_time(&resolved.points[0]), time, "{label}");
            let text = locate_request(&tl, &[exact_time(&time)], None);
            let located = locate_engine(&text).unwrap_or_else(|error| panic!("{label}: {error:?}"));
            assert_eq!(
                located.located[0].point.coordinate, resolved.points[0].coordinate,
                "{label}"
            );
            assert_eq!(
                located.located[0].point.time, resolved.points[0].time,
                "{label}"
            );
            forward += 1;
            // locate then resolve: a time to its coordinate and back.
            let random = random_time(&mut rng, &tl, &[]);
            let text = locate_request(&tl, &[random], None);
            let Ok(located) = locate_engine(&text) else {
                continue; // a refusal: no property is claimed there
            };
            let point = &located.located[0].point;
            let text = resolve_request(
                &tl,
                u64::try_from(point.coordinate.bar).expect("a bar"),
                point.coordinate.span,
                &value_of(
                    &point.coordinate.fraction.numerator,
                    &point.coordinate.fraction.denominator,
                ),
            );
            let Ok(Answer::Resolve(back)) = answer_any_encoded(text.as_bytes()) else {
                panic!("{label}: a located coordinate resolves");
            };
            assert_eq!(back.points[0].time, point.time, "{label}");
            assert_eq!(position_time(point), time_value(&tl, &random), "{label}");
            backward += 1;
        }
        assert!(forward == 220 && backward > 100, "{forward} {backward}");
    }

    #[test]
    fn timing_property_a_tick_quantizes_to_itself_and_a_tie_goes_to_the_later_tick() {
        let mut rng = Rng(0x71C4_71C4);
        let (mut itself, mut ties) = (0, 0);
        for case in 0..90 {
            let request = random_timeline(&mut rng);
            let tl = Tl::new(&request);
            let mut divisions = random_divisions(&mut rng);
            divisions.retain(|d| *d <= 24);
            if divisions.is_empty() {
                divisions.push(rng.pick(&[1, 3, 5, 6]));
            }
            let set = set_of(&divisions);
            if !tl.any_available(&set) {
                continue;
            }
            let bar = rng.below(300) + 2;
            let ticks = all_ticks(&tl, &set, bar, bar + 1);
            let label = format!("case {case}: {request:?} {divisions:?}");
            // A tick is its own nearest tick, with residual 0.
            let index = usize::try_from(rng.below(ticks.len() as u64 - 1)).expect("small");
            let (tick_time, tick) = &ticks[index];
            let text = locate_request(&tl, &[exact_time(tick_time)], Some(&divisions));
            let result = locate_engine(&text).unwrap_or_else(|error| panic!("{label}: {error:?}"));
            let entry = &result.located[0];
            let found = entry.nearest_tick.as_ref().expect("a tick");
            assert_eq!(
                found.coordinate.bar,
                i64::try_from(tick.bar).expect("a bar"),
                "{label}"
            );
            assert_eq!(
                found.coordinate.span,
                u64::try_from(tick.span + 1).expect("s")
            );
            assert_eq!(
                value_of(
                    &found.coordinate.fraction.numerator,
                    &found.coordinate.fraction.denominator
                ),
                tick.fraction,
                "{label}"
            );
            let residual = entry.residual.as_ref().expect("a residual");
            assert_eq!(
                (residual.numerator.as_str(), residual.denominator.as_str()),
                ("0", "1"),
                "{label}"
            );
            assert_eq!(entry.point.coordinate, found.coordinate, "{label}");
            itself += 1;
            // The exact midpoint of two neighbouring ticks goes to the later one,
            // with a negative residual of half the gap.
            let (earlier_time, _) = &ticks[index];
            let (later_time, later) = &ticks[index + 1];
            let midpoint = (earlier_time + later_time) / ratio(2, 1);
            let text = locate_request(&tl, &[exact_time(&midpoint)], Some(&divisions));
            let result = locate_engine(&text).unwrap_or_else(|error| panic!("{label}: {error:?}"));
            let entry = &result.located[0];
            let found = entry.nearest_tick.as_ref().expect("a tick");
            assert_eq!(
                position_time(found),
                *later_time,
                "{label}: a tie goes later"
            );
            assert_eq!(
                found.coordinate.bar,
                i64::try_from(later.bar).expect("a bar"),
                "{label}"
            );
            let residual = entry.residual.as_ref().expect("a residual");
            let expected = (earlier_time - later_time) / ratio(2, 1);
            assert_eq!(
                value_of(&residual.numerator, &residual.denominator),
                expected,
                "{label}"
            );
            assert!(expected < ratio(0, 1));
            ties += 1;
        }
        assert!(itself > 50 && ties > 50, "{itself} {ties}");
    }

    fn gcd(a: &BigRational, b: &BigRational) -> BigRational {
        let (mut a, mut b) = (a.clone(), b.clone());
        while b != ratio(0, 1) {
            let rest = &a % &b;
            a = b;
            b = rest;
        }
        a
    }

    #[test]
    fn timing_property_the_residual_identity_and_its_denominator_divides_the_lcm() {
        let mut rng = Rng(0x0E51_D0A1);
        let (mut checked, mut strictly_smaller) = (0, 0);
        for case in 0..300 {
            let request = random_timeline(&mut rng);
            let tl = Tl::new(&request);
            let mut divisions = random_divisions(&mut rng);
            if divisions.is_empty() {
                divisions.push(rng.pick(&[1, 3, 5, 7]));
            }
            // A time with a remainder, so the denominators differ.
            let time = TimeIn::Frame {
                frame: i128::from(rng.below(400_000)),
                remainder: Some((i128::from(rng.below(13)), 14)),
            };
            let value = time_value(&tl, &time);
            let text = locate_request(&tl, &[time], Some(&divisions));
            let Ok(result) = locate_engine(&text) else {
                continue;
            };
            let entry = &result.located[0];
            let (Some(tick), Some(residual)) = (&entry.nearest_tick, &entry.residual) else {
                continue;
            };
            let label = format!("case {case}: {text}");
            let tick_time = position_time(tick);
            let residual = value_of(&residual.numerator, &residual.denominator);
            // The time of the point is the time given; the tick plus the residual
            // is the time again.
            assert_eq!(position_time(&entry.point), value, "{label}");
            assert_eq!(&tick_time + &residual, value, "{label}");
            // The reduced denominator of the residual divides the least common
            // multiple of the two denominators.
            let (da, db) = (
                BigRational::from_integer(value.denom().clone()),
                BigRational::from_integer(tick_time.denom().clone()),
            );
            let lcm = &da * &db / gcd(&da, &db);
            let denominator = BigRational::from_integer(residual.denom().clone());
            assert!((&lcm / &denominator).is_integer(), "{label}");
            strictly_smaller += i32::from(denominator < lcm);
            checked += 1;
        }
        assert!(checked > 200, "{checked}");
        let _ = strictly_smaller; // not claimed: the draft saw 5 in 400
    }

    #[test]
    fn timing_property_offset_zero_is_the_identity_the_units_agree_and_offsets_compose() {
        let mut rng = Rng(0x0FF5_E70F);
        let (mut identities, mut agreements, mut compositions) = (0, 0, 0);
        for case in 0..200 {
            let request = random_timeline(&mut rng);
            let tl = Tl::new(&request);
            let item = random_item(&mut rng, &tl);
            let label = format!("case {case}: {request:?} {item:?}");
            let from = (
                item.from.0,
                usize::try_from(item.from.1 - 1).expect("small"),
                rat(item.from.2, item.from.3),
            );
            let source_time = tl.time_at(from.0, from.1, &from.2);
            // offset of 0 is the identity.
            let zero = ItemIn {
                amount: (0, 1),
                ..item
            };
            let result = offset_engine(&offset_request(&tl, &[zero], None))
                .unwrap_or_else(|error| panic!("{label}: {error:?}"));
            let point = &result.points[0];
            assert_eq!(position_time(point), source_time, "{label}");
            assert_eq!(
                (point.coordinate.bar, point.coordinate.span),
                (i64::try_from(item.from.0).expect("a bar"), item.from.1),
                "{label}"
            );
            assert_eq!(
                value_of(
                    &point.coordinate.fraction.numerator,
                    &point.coordinate.fraction.denominator
                ),
                from.2,
                "{label}"
            );
            identities += 1;
            // The units agree on the same distance: d frames is d / sampleRate
            // seconds, d / W whole notes and d / B bars.
            let distance = i128::from(rng.below(300_000)) + 1;
            let (seconds, whole, bars) = (
                rat(distance, i128::from(tl.request.sample_rate)),
                BigRational::from_integer(distance.into()) / &tl.whole_note,
                BigRational::from_integer(distance.into()) / tl.bar_length(),
            );
            let in_unit = |unit: Unit, amount: &BigRational| ItemIn {
                amount: (
                    amount.numer().to_string().parse().expect("n"),
                    amount.denom().to_string().parse().expect("d"),
                ),
                unit,
                ..item
            };
            let items = [
                in_unit(Unit::Frames, &rat(distance, 1)),
                in_unit(Unit::Seconds, &seconds),
                in_unit(Unit::WholeNotes, &whole),
                in_unit(Unit::Bars, &bars),
            ];
            let text = offset_request(&tl, &items, None);
            match offset_engine(&text) {
                Ok(result) => {
                    for point in &result.points[1..] {
                        assert_eq!(point, &result.points[0], "{label}: {text}");
                    }
                    agreements += 1;
                }
                Err(error) => {
                    // A refusal is the same for all four, or the model says so.
                    let model = offset_result(&tl, &items, &BTreeSet::new());
                    let (index, fault) = model.expect_err("the model refuses too");
                    assert_fault(&text, &error, "items", index, fault);
                }
            }
            // n spans are one bar later.
            let spans = tl.spans() as i128;
            let by_spans = ItemIn {
                amount: (spans, 1),
                unit: Unit::Spans,
                ..item
            };
            let by_bar = ItemIn {
                amount: (1, 1),
                unit: Unit::Bars,
                ..item
            };
            let text = offset_request(&tl, &[by_spans, by_bar], None);
            if let Ok(result) = offset_engine(&text) {
                assert_eq!(result.points[0], result.points[1], "{label}");
            }
            // Offsets compose: a then b equals a + b when the first target is a
            // valid output.
            let (a, b) = (item.amount, (i128::from(rng.below(9)) - 4, 3_i128));
            let first = ItemIn { amount: a, ..item };
            let target = offset_target(&tl, &from, &rat(a.0, a.1), item.unit);
            let Ok((bar, span, fraction, _)) = target else {
                continue;
            };
            if !fits(&fraction) {
                continue;
            }
            let Ok(first_result) = offset_engine(&offset_request(&tl, &[first], None)) else {
                continue;
            };
            let target_point = &first_result.points[0];
            let second = ItemIn {
                from: (
                    bar,
                    u64::try_from(span + 1).expect("small"),
                    fraction.numer().to_string().parse().expect("n"),
                    fraction.denom().to_string().parse().expect("d"),
                ),
                amount: b,
                unit: item.unit,
            };
            let combined_amount = rat(a.0, a.1) + rat(b.0, b.1);
            let combined = ItemIn {
                amount: (
                    combined_amount.numer().to_string().parse().expect("n"),
                    combined_amount.denom().to_string().parse().expect("d"),
                ),
                ..item
            };
            let two_steps = offset_engine(&offset_request(&tl, &[second], None));
            let one_step = offset_engine(&offset_request(&tl, &[combined], None));
            assert_eq!(
                two_steps.is_ok(),
                one_step.is_ok(),
                "{label}: a then b is a + b"
            );
            assert_eq!(
                coordinate_text(target_point),
                format!(
                    "{bar}:{}:{}/{}",
                    span + 1,
                    fraction.numer(),
                    fraction.denom()
                ),
                "{label}"
            );
            if let (Ok(two), Ok(one)) = (two_steps, one_step) {
                assert_eq!(two.points[0], one.points[0], "{label}");
                compositions += 1;
            }
        }
        assert!(identities == 200, "{identities}");
        assert!(agreements > 60, "{agreements}");
        assert!(compositions > 60, "{compositions}");
    }

    #[test]
    fn timing_the_model_itself_agrees_with_its_two_quantizers_on_the_edges() {
        // The search and the scan agree at the origin, where there is no tick
        // before the first, and with only one span of the meter active.
        let tl = Tl::new(&super::operations::timeline_c());
        let set = set_of(&[30_000]);
        for frame_number in [
            0, 1, 100, 23_999, 24_000, 47_999, 48_000, 83_999, 84_000, 96_000,
        ] {
            let time = time_value(&tl, &frame(frame_number));
            let found = quantize_search(&tl, &set, &time);
            assert!(found.is_some(), "frame {frame_number}");
        }
        // No tick at all when nothing is available.
        assert!(quantize_search(&tl, &set_of(&[40_000]), &ratio(5, 1)).is_none());
        // A model fault: the edge of the last bar.
        let te = Tl::new(&super::operations::timeline_e());
        let end = timing::tl_bars_to_frames(&te, BAR_LIMIT);
        let entry = timing::locate_entry(&te, &set_of(&[1]), &(&end - ratio(1, 1)), 2);
        assert_eq!(entry, Err(Fault::TickBar));
        let entry = timing::locate_entry(&te, &set_of(&[]), &end, 2);
        assert_eq!(entry, Err(Fault::LocatedBar));
    }
}

// ===========================================================================
// The 0.4 operations: window, count, phase, unphase and coincidence
// ===========================================================================

mod v04 {
    //! `window`, `count`, `phase`, `unphase` and `coincidence`, computed the
    //! slow and obvious way with `BigRational`, from the contract draft alone
    //! (`docs/proposals/contract-0.4.md`, sections 2.2 to 2.8, 3 and 4). The
    //! model reads a request through the contract's decoder (the shared wire
    //! types) and calls no engine code: it shares nothing with `src/`.
    //!
    //! **It never writes a fixture.** The expected documents of
    //! `fixtures/window`, `count`, `phase`, `unphase` and `coincidence` were
    //! derived by the Python model under `fixtures/derivation/`; this model must
    //! reproduce every one of them, and a disagreement is a finding to report.
    //!
    //! * `window`: the ticks are found by looking at **every** tick `j/d` of
    //!   every available division of every bar that overlaps the exact interval
    //!   (no clipping, no merge but the set), keeping those whose exact time is
    //!   in the interval cut to `[0, L)`. A second enumeration clips each span
    //!   to the interval, as the contract specifies, and the two must agree.
    //! * `count`: the number of reduced fractions `p/q` of a clipped span with
    //!   `q` dividing an available division, by inclusion-exclusion (Moebius)
    //!   over the squarefree divisors of `q`; whole bars are counted once. It
    //!   is checked against the enumeration whenever that is affordable and
    //!   against Euler's phi formula for whole bars.
    //! * the position limit is decided from the count, before any position is
    //!   built, and the endpoints are `ceil(L)` and `ceil(L + 1/2)`.
    //! * `phase` and `unphase`: the position of an instant in cycle units is
    //!   `(time - anchor) / length` (in span counts for `spans`), the cycle is
    //!   its floor and the phase the rest.
    //! * `coincidence`: the period is found by the closed formula for the least
    //!   common multiple of fractions and by a brute-force search over the
    //!   multiples of the first cycle.

    use std::collections::BTreeSet;

    use num_rational::BigRational;
    use timetravel_contract::{
        AnyRequest, CycleLengthInput, FractionInput, InstantInput, Meter, SignedFractionInput,
        Tempo, WholeNumber, decode_any_request,
    };

    use super::model::{RefRequest, distinct_fractions, ratio};
    use super::operations::{fraction_text, rat, unavailable_spans};
    use super::timing::{BAR_LIMIT, Tl, Unit, fits, floor_u64, point_text};

    /// The most positions a window may hold.
    pub const CAP: i128 = 200_000;

    /// How many candidate ticks the brute force may look at before the model
    /// falls back to the clipped enumeration alone.
    pub const BRUTE_BUDGET: u128 = 600_000;

    /// The budget of the ignored run that also puts the two densest files (a
    /// million candidate ticks) through the brute force.
    pub const DENSE_BUDGET: u128 = 1_500_000;

    /// Why the model refuses a request that decodes.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Fault {
        /// The window ends after the endpoint of its assignment.
        End,
        /// The window holds more than 200,000 positions.
        Positions,
        /// Spans mixed with another unit in an unequal grouping, at this entry.
        UnitMix(usize),
        /// An `unphase` item lands before the origin.
        BeforeOrigin(usize),
        /// An instant or an item lands in a bar above the limit.
        Bar(usize),
        /// A coincidence point lands in a bar above the limit.
        CountBar,
        /// A required reduced output is beyond `2^127 - 1`.
        TooWide,
    }

    // -- numbers ---------------------------------------------------------------------

    pub fn int(value: i128) -> BigRational {
        rat(value, 1)
    }

    /// A whole number as an `i128`.
    pub fn to_i128(value: &BigRational) -> i128 {
        assert!(value.is_integer(), "{value} is not a whole number");
        value
            .to_integer()
            .to_string()
            .parse()
            .expect("a whole number that fits an i128")
    }

    /// The numerator and the denominator of a value that fits an `i128`.
    pub fn parts(value: &BigRational) -> (i128, i128) {
        (
            value.numer().to_string().parse().expect("a numerator"),
            value.denom().to_string().parse().expect("a denominator"),
        )
    }

    fn parse(text: &str) -> i128 {
        text.parse()
            .expect("canonical decimal text of a modest size")
    }

    fn spans_in_bar(tl: &Tl) -> BigRational {
        int(i128::try_from(tl.spans()).expect("a small number of spans"))
    }

    // -- the timeline ------------------------------------------------------------------

    /// The plain values of a request's timeline fields.
    pub fn ref_request(
        tempo: &Tempo,
        meter: &Meter,
        grouping: &[WholeNumber],
        rate: &WholeNumber,
    ) -> RefRequest {
        let whole = |number: &WholeNumber| number.to_u64().expect("a small number");
        RefRequest {
            tempo_text: tempo.value.clone(),
            note: tempo.note.clone(),
            dotted: tempo.dotted,
            numerator: whole(&meter.numerator),
            denominator: whole(&meter.denominator),
            grouping: grouping.iter().map(whole).collect(),
            sample_rate: whole(rate),
            start_bar: 1,
            bar_count: 1,
            divisions: Vec::new(),
            nearest: false,
        }
    }

    /// `L`: the exact end of the supported timeline, the end of bar 1,010,000.
    pub fn end_of(tl: &Tl) -> BigRational {
        tl.bar_length() * ratio(BAR_LIMIT, 1)
    }

    /// The largest legal exclusive endpoint: `ceil(L)`, or `ceil(L + 1/2)` under
    /// `nearest-frame`.
    pub fn endpoint(tl: &Tl, nearest: bool) -> i128 {
        let end = end_of(tl);
        let shifted = if nearest { end + rat(1, 2) } else { end };
        to_i128(&shifted.ceil())
    }

    /// The exact interval of a window of whole frames, cut to `[0, L)`.
    pub fn interval(tl: &Tl, first: i128, end: i128, nearest: bool) -> (BigRational, BigRational) {
        let shift = if nearest { rat(1, 2) } else { int(0) };
        let lo = (int(first) - &shift).max(int(0));
        let hi = (int(end) - &shift).min(end_of(tl));
        (lo, hi)
    }

    /// The first and the last bar (from 1) that the non-empty interval overlaps.
    fn bars_overlapping(tl: &Tl, lo: &BigRational, hi: &BigRational) -> (u64, u64) {
        let first = floor_u64(&(lo / tl.bar_length())) + 1;
        let last = floor_u64(&(hi / tl.bar_length()).ceil());
        (first, last.max(first))
    }

    fn bar_start(tl: &Tl, bar: u64) -> BigRational {
        tl.time_at(bar, 0, &int(0))
    }

    // -- the ticks of a window ------------------------------------------------------------

    /// A tick: a bar, a span (from 0) and a reduced fraction of the span. The
    /// derived order is ascending exact time.
    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Tick {
        pub bar: u64,
        pub span: usize,
        pub fraction: BigRational,
    }

    impl Tick {
        /// The exact time of the tick, in frames.
        pub fn time_of(&self, tl: &Tl) -> BigRational {
            tl.time_at(self.bar, self.span, &self.fraction)
        }
    }

    /// How many candidate ticks the brute force looks at.
    pub fn brute_cost(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        lo: &BigRational,
        hi: &BigRational,
    ) -> u128 {
        if hi <= lo {
            return 0;
        }
        let (first, last) = bars_overlapping(tl, lo, hi);
        let per_bar: u128 = (0..tl.spans())
            .map(|span| {
                tl.available(divisions, span)
                    .iter()
                    .map(|division| u128::from(*division))
                    .sum::<u128>()
            })
            .sum();
        per_bar * u128::from(last - first + 1)
    }

    /// Every tick of every bar that overlaps `[lo, hi)`, kept when its exact
    /// time is in `[lo, hi)`: no clipping.
    pub fn brute_ticks(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        lo: &BigRational,
        hi: &BigRational,
    ) -> Vec<Tick> {
        if hi <= lo {
            return Vec::new();
        }
        let end = end_of(tl);
        let (first, last) = bars_overlapping(tl, lo, hi);
        let available: Vec<Vec<u64>> = (0..tl.spans())
            .map(|span| tl.available(divisions, span))
            .collect();
        let mut found = BTreeSet::new();
        for bar in first..=last.min(BAR_LIMIT) {
            let base = bar_start(tl, bar);
            for (span, in_span) in available.iter().enumerate() {
                let start = &base + &tl.model.starts[span];
                for &division in in_span {
                    for j in 0..division {
                        let fraction = rat(i128::from(j), i128::from(division));
                        let time = &start + &fraction * &tl.model.lengths[span];
                        if *lo <= time && time < *hi && time < end {
                            found.insert(Tick {
                                bar,
                                span,
                                fraction,
                            });
                        }
                    }
                }
            }
        }
        found.into_iter().collect()
    }

    /// The ticks of `[lo, hi)` by the contract's clipped enumeration: each span
    /// the interval overlaps keeps the fractions from `flo` up to, not
    /// including, `fhi`, and each available division contributes `j/d` for
    /// `ceil(d flo) <= j < ceil(d fhi)`.
    pub fn clipped_ticks(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        lo: &BigRational,
        hi: &BigRational,
    ) -> Vec<Tick> {
        if hi <= lo {
            return Vec::new();
        }
        let (first, last) = bars_overlapping(tl, lo, hi);
        let mut found = BTreeSet::new();
        for bar in first..=last.min(BAR_LIMIT) {
            let base = bar_start(tl, bar);
            for span in 0..tl.spans() {
                let length = &tl.model.lengths[span];
                let start = &base + &tl.model.starts[span];
                let from = lo.clone().max(start.clone());
                let to = hi.clone().min(&start + length);
                if from >= to {
                    continue;
                }
                let flo = (&from - &start) / length;
                let fhi = (&to - &start) / length;
                for division in tl.available(divisions, span) {
                    let d = int(i128::from(division));
                    let low = to_i128(&(&d * &flo).ceil());
                    let high = to_i128(&(&d * &fhi).ceil());
                    for j in low..high {
                        found.insert(Tick {
                            bar,
                            span,
                            fraction: rat(j, i128::from(division)),
                        });
                    }
                }
            }
        }
        found.into_iter().collect()
    }

    /// The ticks of `[lo, hi)`: the brute force when it is affordable (and then
    /// the clipped enumeration must agree with it), the clipped enumeration
    /// alone above that.
    pub fn ticks(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        lo: &BigRational,
        hi: &BigRational,
        budget: u128,
    ) -> Vec<Tick> {
        if brute_cost(tl, divisions, lo, hi) <= budget {
            let brute = brute_ticks(tl, divisions, lo, hi);
            assert!(
                brute == clipped_ticks(tl, divisions, lo, hi),
                "the clipped enumeration disagrees with the brute force on [{lo}, {hi})"
            );
            brute
        } else {
            clipped_ticks(tl, divisions, lo, hi)
        }
    }

    // -- the count -----------------------------------------------------------------------------

    /// The distinct primes of `n`.
    fn primes_of(mut n: u64) -> Vec<u64> {
        let mut primes = Vec::new();
        let mut factor = 2;
        while factor * factor <= n {
            if n.is_multiple_of(factor) {
                primes.push(factor);
                while n.is_multiple_of(factor) {
                    n /= factor;
                }
            }
            factor += 1;
        }
        if n > 1 {
            primes.push(n);
        }
        primes
    }

    /// The squarefree divisors of `q` with their Moebius values.
    fn squarefree_divisors(q: u64) -> Vec<(i128, i128)> {
        let mut terms = vec![(1_i128, 1_i128)];
        for prime in primes_of(q) {
            let more: Vec<(i128, i128)> = terms
                .iter()
                .map(|(e, sign)| (e * i128::from(prime), -sign))
                .collect();
            terms.extend(more);
        }
        terms
    }

    /// Every divisor of `n`.
    fn divisors_of(n: u64) -> Vec<u64> {
        let mut found = Vec::new();
        let mut candidate = 1;
        while candidate * candidate <= n {
            if n.is_multiple_of(candidate) {
                found.push(candidate);
                found.push(n / candidate);
            }
            candidate += 1;
        }
        found
    }

    /// How many integers `p` with `lo <= p < hi` are coprime to `q`, by
    /// inclusion-exclusion over the squarefree divisors `e` of `q`:
    /// `sum mu(e) (floor((hi - 1) / e) - floor((lo - 1) / e))`.
    pub fn coprime_in(q: u64, lo: i128, hi: i128) -> i128 {
        if hi <= lo {
            return 0;
        }
        squarefree_divisors(q)
            .iter()
            .map(|(e, mu)| mu * ((hi - 1).div_euclid(*e) - (lo - 1).div_euclid(*e)))
            .sum()
    }

    /// The distinct ticks of one span between the fractions `flo` and `fhi` (at
    /// most 1): the reduced fractions whose denominator divides some available
    /// division.
    pub fn span_ticks(available: &[u64], flo: &BigRational, fhi: &BigRational) -> i128 {
        let denominators: BTreeSet<u64> = available
            .iter()
            .flat_map(|division| divisors_of(*division))
            .collect();
        denominators
            .into_iter()
            .map(|q| {
                let scale = int(i128::from(q));
                coprime_in(
                    q,
                    to_i128(&(&scale * flo).ceil()),
                    to_i128(&(&scale * fhi).ceil()),
                )
            })
            .sum()
    }

    /// The ticks of the non-empty `[lo, hi)` (already cut to `[0, L)`) inside
    /// one bar.
    fn bar_ticks(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        bar: u64,
        lo: &BigRational,
        hi: &BigRational,
    ) -> i128 {
        let base = bar_start(tl, bar);
        (0..tl.spans())
            .map(|span| {
                let length = &tl.model.lengths[span];
                let start = &base + &tl.model.starts[span];
                let from = lo.clone().max(start.clone());
                let to = hi.clone().min(&start + length);
                if from >= to {
                    return 0;
                }
                span_ticks(
                    &tl.available(divisions, span),
                    &((&from - &start) / length),
                    &((&to - &start) / length),
                )
            })
            .sum()
    }

    /// The number of distinct ticks of `[lo, hi)` (already cut to `[0, L)`):
    /// the bars the interval cuts are clipped, the whole bars between them are
    /// counted once.
    pub fn count_mobius(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        lo: &BigRational,
        hi: &BigRational,
    ) -> i128 {
        if hi <= lo {
            return 0;
        }
        let (first, last) = bars_overlapping(tl, lo, hi);
        if first == last {
            return bar_ticks(tl, divisions, first, lo, hi);
        }
        let whole = bar_ticks(tl, divisions, 1, &bar_start(tl, 1), &bar_start(tl, 2));
        bar_ticks(tl, divisions, first, lo, &bar_start(tl, first + 1))
            + bar_ticks(tl, divisions, last, &bar_start(tl, last), hi)
            + i128::from(last - first - 1) * whole
    }

    /// The distinct ticks of a whole bar by Euler's phi formula (the grid
    /// model's closed form): the sum over the spans of the distinct fractions.
    pub fn whole_bar_ticks(tl: &Tl, divisions: &BTreeSet<u64>) -> i128 {
        (0..tl.spans())
            .map(|span| i128::from(distinct_fractions(&tl.available(divisions, span))))
            .sum()
    }

    /// The count, checked against the enumeration where that is affordable and
    /// against the phi formula for an interval of whole bars.
    pub fn checked_count(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        lo: &BigRational,
        hi: &BigRational,
        budget: u128,
    ) -> i128 {
        let count = count_mobius(tl, divisions, lo, hi);
        if brute_cost(tl, divisions, lo, hi) <= budget {
            let found = i128::try_from(brute_ticks(tl, divisions, lo, hi).len()).expect("small");
            assert!(
                found == count,
                "the enumeration finds {found} ticks in [{lo}, {hi}), the Moebius count {count}"
            );
        }
        if hi > lo && (lo / tl.bar_length()).is_integer() && (hi / tl.bar_length()).is_integer() {
            let bars = to_i128(&((hi - lo) / tl.bar_length()));
            assert!(
                count == bars * whole_bar_ticks(tl, divisions),
                "the count of {bars} whole bars is not bars x the phi formula"
            );
        }
        count
    }

    // -- unavailable spans ----------------------------------------------------------------------

    /// The beat-span numbers (from 0) the interval overlaps in at least one bar.
    pub fn touched(tl: &Tl, lo: &BigRational, hi: &BigRational) -> BTreeSet<usize> {
        let mut spans = BTreeSet::new();
        if hi <= lo {
            return spans;
        }
        let (first, last) = bars_overlapping(tl, lo, hi);
        // A third bar is always whole inside a longer interval, so it touches
        // every span and nothing past it can add one.
        for bar in first..=last.min(first + 2) {
            let base = bar_start(tl, bar);
            for span in 0..tl.spans() {
                let start = &base + &tl.model.starts[span];
                let end = &start + &tl.model.lengths[span];
                if lo.clone().max(start) < hi.clone().min(end) {
                    spans.insert(span);
                }
            }
        }
        spans
    }

    /// The requested divisions unavailable in the touched spans, by division
    /// then span.
    fn unavailable_touched(
        tl: &Tl,
        divisions: &BTreeSet<u64>,
        touched: &BTreeSet<usize>,
    ) -> Vec<String> {
        let mut entries = Vec::new();
        for &division in divisions {
            for &span in touched {
                let length = &tl.model.lengths[span];
                if ratio(division, 1) > *length {
                    entries.push(format!(
                        "{{\"division\":{division},\"span\":{},\"reason\":\"step-shorter-than-one-frame\",\"framesPerStep\":{}}}",
                        span + 1,
                        fraction_text(&(length / ratio(division, 1)))
                    ));
                }
            }
        }
        entries
    }

    // -- window and count -------------------------------------------------------------------------

    /// A `window` or `count` query as plain values.
    #[derive(Debug, Clone)]
    pub struct WindowQuery {
        pub first: i128,
        pub end: i128,
        pub divisions: BTreeSet<u64>,
        pub nearest_assign: bool,
        pub rounding: bool,
    }

    fn bounds_text(first: i128, end: i128) -> String {
        format!(
            "{{\"firstFrame\":\"{first}\",\"endFrameExclusive\":\"{end}\",\"frameCount\":\"{}\"}}",
            end - first
        )
    }

    /// The `window-result` text, or the first refusal: the end against the
    /// endpoint, then the count against the cap (decided before any position is
    /// built).
    pub fn window_doc(
        request: &RefRequest,
        query: &WindowQuery,
        budget: u128,
    ) -> Result<String, Fault> {
        let mut request = request.clone();
        request.nearest = query.nearest_assign || query.rounding;
        let tl = Tl::new(&request);
        if query.end > endpoint(&tl, query.nearest_assign) {
            return Err(Fault::End);
        }
        let (lo, hi) = interval(&tl, query.first, query.end, query.nearest_assign);
        let count = checked_count(&tl, &query.divisions, &lo, &hi, budget);
        if count > CAP {
            return Err(Fault::Positions);
        }
        let found = ticks(&tl, &query.divisions, &lo, &hi, budget);
        assert!(
            i128::try_from(found.len()).expect("small") == count,
            "the window holds {} ticks, the count says {count}",
            found.len()
        );
        let mut positions = Vec::with_capacity(found.len());
        for tick in &found {
            let time = tl.time_at(tick.bar, tick.span, &tick.fraction);
            positions.push(
                point_text(
                    &tl,
                    &query.divisions,
                    tick.bar,
                    tick.span,
                    &tick.fraction,
                    &time,
                )
                .map_err(|_| Fault::TooWide)?,
            );
        }
        let unavailable = unavailable_touched(&tl, &query.divisions, &touched(&tl, &lo, &hi));
        Ok(format!(
            "{{\"kind\":\"window-result\",\"version\":\"0.4\",\"window\":{},\"positions\":[{}],\"unavailableSpans\":[{}]}}",
            bounds_text(query.first, query.end),
            positions.join(","),
            unavailable.join(",")
        ))
    }

    /// The `count-result` text, or the refusal of an end past the endpoint.
    pub fn count_doc(
        request: &RefRequest,
        query: &WindowQuery,
        budget: u128,
    ) -> Result<String, Fault> {
        let tl = Tl::new(request);
        if query.end > endpoint(&tl, query.nearest_assign) {
            return Err(Fault::End);
        }
        let (lo, hi) = interval(&tl, query.first, query.end, query.nearest_assign);
        let count = checked_count(&tl, &query.divisions, &lo, &hi, budget);
        let unavailable = unavailable_touched(&tl, &query.divisions, &touched(&tl, &lo, &hi));
        Ok(format!(
            "{{\"kind\":\"count-result\",\"version\":\"0.4\",\"window\":{},\"count\":\"{count}\",\"unavailableSpans\":[{}]}}",
            bounds_text(query.first, query.end),
            unavailable.join(",")
        ))
    }

    // -- cycles ----------------------------------------------------------------------------------------

    /// A cycle length: an amount in a unit.
    #[derive(Debug, Clone)]
    pub struct Cycle {
        pub amount: BigRational,
        pub unit: Unit,
    }

    pub fn unit_of(text: &str) -> Unit {
        match text {
            "frames" => Unit::Frames,
            "seconds" => Unit::Seconds,
            "whole-notes" => Unit::WholeNotes,
            "bars" => Unit::Bars,
            "spans" => Unit::Spans,
            other => panic!("not a unit: {other}"),
        }
    }

    fn fraction_of(input: &FractionInput) -> BigRational {
        rat(
            parse(input.numerator.as_str()),
            parse(input.denominator.as_str()),
        )
    }

    fn signed_fraction_of(input: &SignedFractionInput) -> BigRational {
        rat(
            parse(&input.numerator.to_string()),
            parse(input.denominator.as_str()),
        )
    }

    pub fn cycle_of(input: &CycleLengthInput) -> Cycle {
        Cycle {
            amount: fraction_of(&input.amount),
            unit: unit_of(&input.unit),
        }
    }

    /// The time, in frames, of an instant.
    pub fn instant_time(tl: &Tl, instant: &InstantInput) -> BigRational {
        match instant {
            InstantInput::Coordinate(coordinate) => {
                let bar = coordinate.bar.to_u64().expect("a bar");
                let span = coordinate.span.to_u64().expect("a span");
                tl.time_at(
                    bar,
                    usize::try_from(span - 1).expect("a small span"),
                    &fraction_of(&coordinate.fraction),
                )
            }
            InstantInput::Frame { frame, remainder } => {
                int(parse(&frame.to_string()))
                    + remainder.as_ref().map_or_else(|| int(0), fraction_of)
            }
            InstantInput::Seconds(seconds) => {
                signed_fraction_of(seconds) * ratio(tl.request.sample_rate, 1)
            }
        }
    }

    /// The length of one unit in frames; `None` for `spans`.
    fn unit_frames(tl: &Tl, unit: Unit) -> Option<BigRational> {
        match unit {
            Unit::Frames => Some(int(1)),
            Unit::Seconds => Some(ratio(tl.request.sample_rate, 1)),
            Unit::WholeNotes => Some(tl.whole_note.clone()),
            Unit::Bars => Some(tl.bar_length().clone()),
            Unit::Spans => None,
        }
    }

    fn equal_spans(tl: &Tl) -> bool {
        tl.model
            .lengths
            .iter()
            .all(|length| *length == tl.model.lengths[0])
    }

    /// The span count of a time: `(bar - 1) n + (span - 1) + fraction`.
    fn span_count_of(tl: &Tl, time: &BigRational) -> BigRational {
        let (bar, span, fraction) = tl.locate(time);
        spans_in_bar(tl) * ratio(bar - 1, 1) + int(i128::try_from(span).expect("small")) + fraction
    }

    /// The cycle's length in frames, in the supported cases only: the unit is
    /// not `spans`; or it is and every span is equal; or it is and the amount
    /// is a whole multiple of the spans of a bar.
    pub fn cycle_frames(tl: &Tl, cycle: &Cycle) -> Option<BigRational> {
        if let Some(unit) = unit_frames(tl, cycle.unit) {
            return Some(&cycle.amount * unit);
        }
        if equal_spans(tl) {
            return Some(&cycle.amount * &tl.model.lengths[0]);
        }
        let bars = &cycle.amount / spans_in_bar(tl);
        bars.is_integer().then(|| bars * tl.bar_length())
    }

    /// `"cycleFrames":...,"loopCycles":...,"loopFrames":...,` or nothing.
    fn summary_text(tl: &Tl, cycle: &Cycle) -> Result<String, Fault> {
        let Some(frames) = cycle_frames(tl, cycle) else {
            return Ok(String::new());
        };
        if !fits(&frames) {
            return Err(Fault::TooWide);
        }
        Ok(format!(
            "\"cycleFrames\":{},\"loopCycles\":\"{}\",\"loopFrames\":\"{}\",",
            fraction_text(&frames),
            frames.denom(),
            frames.numer()
        ))
    }

    /// The position of a time in cycle units from the anchor.
    fn cycle_position(
        tl: &Tl,
        cycle: &Cycle,
        anchor: &BigRational,
        time: &BigRational,
    ) -> BigRational {
        match unit_frames(tl, cycle.unit) {
            Some(unit) => (time - anchor) / (&cycle.amount * unit),
            None => (span_count_of(tl, time) - span_count_of(tl, anchor)) / &cycle.amount,
        }
    }

    // -- phase -------------------------------------------------------------------------------------------------

    /// The `phase-result` text for the instants `points` (their times), or the
    /// first refusal.
    pub fn phase_doc(
        request: &RefRequest,
        cycle: &Cycle,
        anchor: &BigRational,
        points: &[BigRational],
    ) -> Result<String, Fault> {
        let tl = Tl::new(request);
        let summary = summary_text(&tl, cycle)?;
        let mut entries = Vec::new();
        for (index, time) in points.iter().enumerate() {
            let (bar, span, fraction) = tl.locate(time);
            if bar > BAR_LIMIT {
                return Err(Fault::Bar(index));
            }
            let x = cycle_position(&tl, cycle, anchor, time);
            let whole = x.floor();
            let phase = &x - &whole;
            if !(fits(&fraction) && fits(&whole) && fits(&phase)) {
                return Err(Fault::TooWide);
            }
            entries.push(format!(
                "{{\"coordinate\":{{\"bar\":{bar},\"span\":{},\"fraction\":{}}},\"cycle\":\"{}\",\"phase\":{}}}",
                span + 1,
                fraction_text(&fraction),
                whole.to_integer(),
                fraction_text(&phase)
            ));
        }
        Ok(format!(
            "{{\"kind\":\"phase-result\",\"version\":\"0.4\",{summary}\"points\":[{}]}}",
            entries.join(",")
        ))
    }

    // -- unphase ---------------------------------------------------------------------------------------------------

    /// Where a position falls outside the timeline.
    enum Placement {
        BeforeOrigin,
        Bar,
    }

    /// The target of `anchor + x cycles`: bar, span (from 0), fraction, time.
    fn place(
        tl: &Tl,
        cycle: &Cycle,
        anchor: &BigRational,
        x: &BigRational,
    ) -> Result<(u64, usize, BigRational, BigRational), Placement> {
        match unit_frames(tl, cycle.unit) {
            Some(unit) => {
                let time = anchor + x * &cycle.amount * unit;
                if time < int(0) {
                    return Err(Placement::BeforeOrigin);
                }
                let (bar, span, fraction) = tl.locate(&time);
                if bar > BAR_LIMIT {
                    return Err(Placement::Bar);
                }
                Ok((bar, span, fraction, time))
            }
            None => {
                let n = spans_in_bar(tl);
                let count = span_count_of(tl, anchor) + x * &cycle.amount;
                if count < int(0) {
                    return Err(Placement::BeforeOrigin);
                }
                let bar = floor_u64(&(&count / &n)) + 1;
                if bar > BAR_LIMIT {
                    return Err(Placement::Bar);
                }
                let within = &count - count.floor();
                let span = usize::try_from(floor_u64(&(&count - ratio(bar - 1, 1) * &n)))
                    .expect("a small span");
                let time = tl.time_at(bar, span, &within);
                Ok((bar, span, within, time))
            }
        }
    }

    /// The `unphase-result` text for the items (cycle index, phase), or the
    /// first refusal: the summary, then each item in order.
    pub fn unphase_doc(
        request: &RefRequest,
        cycle: &Cycle,
        anchor: &BigRational,
        items: &[(i128, BigRational)],
        divisions: &BTreeSet<u64>,
    ) -> Result<String, Fault> {
        let tl = Tl::new(request);
        let summary = summary_text(&tl, cycle)?;
        let mut points = Vec::new();
        for (index, (index_of_cycle, phase)) in items.iter().enumerate() {
            let x = int(*index_of_cycle) + phase;
            let (bar, span, fraction, time) =
                place(&tl, cycle, anchor, &x).map_err(|why| match why {
                    Placement::BeforeOrigin => Fault::BeforeOrigin(index),
                    Placement::Bar => Fault::Bar(index),
                })?;
            points.push(
                point_text(&tl, divisions, bar, span, &fraction, &time)
                    .map_err(|_| Fault::TooWide)?,
            );
        }
        Ok(format!(
            "{{\"kind\":\"unphase-result\",\"version\":\"0.4\",{summary}\"points\":[{}],\"unavailableSpans\":[{}]}}",
            points.join(","),
            unavailable_spans(&tl.model, divisions).join(",")
        ))
    }

    // -- coincidence ---------------------------------------------------------------------------------------------------

    fn gcd_of(a: &BigRational, b: &BigRational) -> BigRational {
        let (mut a, mut b) = (a.clone(), b.clone());
        while b != int(0) {
            let rest = &a % &b;
            a = b;
            b = rest;
        }
        a
    }

    /// The least common multiple of positive fractions: `x y / gcd(x, y)`,
    /// folded over the list.
    pub fn period_formula(lengths: &[BigRational]) -> BigRational {
        lengths
            .iter()
            .skip(1)
            .fold(lengths[0].clone(), |period, length| {
                &period * length / gcd_of(&period, length)
            })
    }

    /// The least positive length that is a whole multiple of every length, by
    /// trying the multiples of the first one, or `None` when none of the first
    /// `limit` multiples is.
    pub fn period_search(lengths: &[BigRational], limit: u64) -> Option<BigRational> {
        (1..=limit).find_map(|multiple| {
            let period = &lengths[0] * int(i128::from(multiple));
            lengths
                .iter()
                .all(|length| (&period / length).is_integer())
                .then_some(period)
        })
    }

    /// The `coincidence-result` text: the period, then `count` points from the
    /// anchor, or the first refusal.
    pub fn coincidence_doc(
        request: &RefRequest,
        cycles: &[Cycle],
        anchor: &BigRational,
        count: u64,
        divisions: &BTreeSet<u64>,
    ) -> Result<String, Fault> {
        let tl = Tl::new(request);
        let all_spans = cycles.iter().all(|cycle| cycle.unit == Unit::Spans);
        if !equal_spans(&tl) {
            let first_is_spans = cycles[0].unit == Unit::Spans;
            if let Some(index) = cycles
                .iter()
                .position(|cycle| (cycle.unit == Unit::Spans) != first_is_spans)
            {
                return Err(Fault::UnitMix(index));
            }
        }
        // The lengths the period is found in: span counts when every cycle is
        // in spans, frames otherwise.
        let lengths: Vec<BigRational> = cycles
            .iter()
            .map(|cycle| match unit_frames(&tl, cycle.unit) {
                Some(unit) => &cycle.amount * unit,
                None if all_spans => cycle.amount.clone(),
                None => &cycle.amount * &tl.model.lengths[0],
            })
            .collect();
        let period = period_formula(&lengths);
        let multiples = &period / &lengths[0];
        if multiples <= int(20_000) {
            assert!(
                period_search(&lengths, 20_000).as_ref() == Some(&period),
                "the brute-force period search disagrees with the formula {period}"
            );
        }
        let (frames, spans) = if all_spans {
            let frames = cycle_frames(
                &tl,
                &Cycle {
                    amount: period.clone(),
                    unit: Unit::Spans,
                },
            );
            (frames, Some(period.clone()))
        } else {
            (Some(period.clone()), None)
        };
        let fields = [Some(&period), frames.as_ref(), spans.as_ref()];
        if fields.iter().flatten().any(|value| !fits(value)) {
            return Err(Fault::TooWide);
        }
        let mut period_text = String::new();
        if let Some(frames) = &frames {
            period_text.push_str(&format!(
                "\"periodFrames\":{},\"periodSeconds\":{},",
                fraction_text(frames),
                fraction_text(&(frames / ratio(tl.request.sample_rate, 1)))
            ));
        }
        if let Some(spans) = &spans {
            period_text.push_str(&format!("\"periodSpans\":{},", fraction_text(spans)));
        }
        // The points: the anchor plus k periods, all or nothing.
        let step = Cycle {
            amount: period,
            unit: if all_spans { Unit::Spans } else { Unit::Frames },
        };
        let mut points = Vec::new();
        for k in 0..count {
            let (bar, span, fraction, time) =
                place(&tl, &step, anchor, &int(i128::from(k))).map_err(|_| Fault::CountBar)?;
            points.push(
                point_text(&tl, divisions, bar, span, &fraction, &time)
                    .map_err(|_| Fault::TooWide)?,
            );
        }
        Ok(format!(
            "{{\"kind\":\"coincidence-result\",\"version\":\"0.4\",{period_text}\"points\":[{}],\"unavailableSpans\":[{}]}}",
            points.join(","),
            unavailable_spans(&tl.model, divisions).join(",")
        ))
    }

    // -- a request of the wire --------------------------------------------------------------------------------------------

    fn division_set(divisions: &[WholeNumber]) -> BTreeSet<u64> {
        divisions
            .iter()
            .map(|division| division.to_u64().expect("a small division"))
            .collect()
    }

    /// The model's expected document for a request text of one of the five
    /// operations (every success fixture), or its refusal.
    pub fn expected_text(request: &str) -> Result<String, Fault> {
        expected_text_with(request, BRUTE_BUDGET)
    }

    /// `expected_text` with the brute force allowed up to `budget` candidate
    /// ticks for a window or a count.
    pub fn expected_text_with(request: &str, budget: u128) -> Result<String, Fault> {
        let decoded = decode_any_request(request.as_bytes())
            .unwrap_or_else(|error| panic!("not a request: {error:?}: {request}"));
        match decoded {
            AnyRequest::Window(r) => {
                let base = ref_request(&r.tempo, &r.meter, &r.beat_grouping, &r.sample_rate);
                window_doc(
                    &base,
                    &WindowQuery {
                        first: parse(&r.window.first_frame.to_string()),
                        end: parse(&r.window.end_frame_exclusive.to_string()),
                        divisions: division_set(&r.divisions),
                        nearest_assign: r.assign.as_deref() == Some("nearest-frame"),
                        rounding: r.frame_rounding.as_deref() == Some("nearest"),
                    },
                    budget,
                )
            }
            AnyRequest::Count(r) => {
                let base = ref_request(&r.tempo, &r.meter, &r.beat_grouping, &r.sample_rate);
                count_doc(
                    &base,
                    &WindowQuery {
                        first: parse(&r.window.first_frame.to_string()),
                        end: parse(&r.window.end_frame_exclusive.to_string()),
                        divisions: division_set(&r.divisions),
                        nearest_assign: r.assign.as_deref() == Some("nearest-frame"),
                        rounding: false,
                    },
                    budget,
                )
            }
            AnyRequest::Phase(r) => {
                let base = ref_request(&r.tempo, &r.meter, &r.beat_grouping, &r.sample_rate);
                let tl = Tl::new(&base);
                let anchor = r
                    .anchor
                    .as_ref()
                    .map_or_else(|| int(0), |anchor| instant_time(&tl, anchor));
                let points: Vec<BigRational> = r
                    .points
                    .iter()
                    .map(|point| instant_time(&tl, point))
                    .collect();
                phase_doc(&base, &cycle_of(&r.cycle_length), &anchor, &points)
            }
            AnyRequest::Unphase(r) => {
                let mut base = ref_request(&r.tempo, &r.meter, &r.beat_grouping, &r.sample_rate);
                base.nearest = r.frame_rounding.as_deref() == Some("nearest");
                let tl = Tl::new(&base);
                let anchor = r
                    .anchor
                    .as_ref()
                    .map_or_else(|| int(0), |anchor| instant_time(&tl, anchor));
                let items: Vec<(i128, BigRational)> = r
                    .items
                    .iter()
                    .map(|item| (parse(&item.cycle.to_string()), fraction_of(&item.phase)))
                    .collect();
                unphase_doc(
                    &base,
                    &cycle_of(&r.cycle_length),
                    &anchor,
                    &items,
                    &division_set(&r.divisions),
                )
            }
            AnyRequest::Coincidence(r) => {
                let mut base = ref_request(&r.tempo, &r.meter, &r.beat_grouping, &r.sample_rate);
                base.nearest = r.frame_rounding.as_deref() == Some("nearest");
                let tl = Tl::new(&base);
                let anchor = r
                    .anchor
                    .as_ref()
                    .map_or_else(|| int(0), |anchor| instant_time(&tl, anchor));
                let cycles: Vec<Cycle> = r.cycle_lengths.iter().map(cycle_of).collect();
                coincidence_doc(
                    &base,
                    &cycles,
                    &anchor,
                    r.count
                        .as_ref()
                        .map_or(3, |count| count.to_u64().expect("a small count")),
                    &division_set(&r.divisions),
                )
            }
            other => panic!("not an operation of the 0.4 model: {other:?}"),
        }
    }
}

// ===========================================================================
// The 0.4 operations: the model against the committed files and the engine
// ===========================================================================

mod v04_checks {
    //! The independent model of `window`, `count`, `phase`, `unphase` and
    //! `coincidence` (`super::v04`) against the committed fixtures and the
    //! engine, which is only the system under test here (through the public
    //! `answer_any_encoded` entry).
    //!
    //! * the 73 success documents of `fixtures/window`, `count`, `phase`,
    //!   `unphase` and `coincidence` were derived by the Python model under
    //!   `fixtures/derivation/`. The Rust model reproduces each of them byte for
    //!   byte (the compact text of the committed `expected`, white space
    //!   removed) and **writes none**: a disagreement is a finding, reported
    //!   and not edited away. The engine must give the same text;
    //! * the raw cases whose refusal the model decides (the endpoints, the
    //!   position limit, the unit mix, before the origin, the last bar);
    //! * seeded deterministic properties, each compared with the model at run
    //!   time. The small ones run in every test run; the larger ones are
    //!   `#[ignore]`d like the existing model checks and run with `--ignored`.

    use std::collections::BTreeSet;
    use std::fs;

    use num_rational::BigRational;
    use timetravel_contract::fixtures::{RawInput, parse_operation_example, parse_raw_input_case};
    use timetravel_contract::{Answer, ContractError, ErrorCode, Position, encode_answer};
    use timetravel_engine::api::answer_any_encoded;

    use super::model::{RefRequest, distinct_fractions, ratio};
    use super::operations::{fraction_text, numbers, rat, rounding, timeline_fields};
    use super::timing::{BAR_LIMIT, ItemIn, Rng, Tl, Unit, item_text, random_timeline};
    use super::v04::{self, Cycle, Fault, WindowQuery};
    use super::{cases, fixtures_directory, text_difference};

    /// The most candidate ticks the model's brute force looks at in a seeded
    /// case before it falls back to the clipped enumeration alone.
    const SEEDED_BUDGET: u128 = 60_000;

    /// The most positions a seeded window may hold.
    const SEEDED_POSITIONS: i128 = 5_000;

    // -- helpers ---------------------------------------------------------------------

    fn timeline_of(
        tempo: &str,
        numerator: u64,
        denominator: u64,
        grouping: &[u64],
        rate: u64,
    ) -> RefRequest {
        RefRequest {
            tempo_text: tempo.to_owned(),
            note: "quarter".to_owned(),
            dotted: false,
            numerator,
            denominator,
            grouping: grouping.to_vec(),
            sample_rate: rate,
            nearest: false,
            ..cases::base()
        }
    }

    /// 120 BPM, 4/4, 48 kHz.
    fn ta() -> RefRequest {
        timeline_of("120", 4, 4, &[1, 1, 1, 1], 48_000)
    }

    /// 128 BPM, 4/4, 44.1 kHz: a bar of 82,687.5 frames.
    fn tb() -> RefRequest {
        timeline_of("128", 4, 4, &[1, 1, 1, 1], 44_100)
    }

    /// 120 BPM, 7/8 as 2+2+3, 48 kHz.
    fn tc() -> RefRequest {
        timeline_of("120", 7, 8, &[2, 2, 3], 48_000)
    }

    /// 130 BPM, 4/4, 48 kHz: `L` is not a whole number.
    fn tf() -> RefRequest {
        timeline_of("130", 4, 4, &[1, 1, 1, 1], 48_000)
    }

    /// 120 BPM, 10/8 as 2+3+2+3, 48 kHz.
    fn tg() -> RefRequest {
        timeline_of("120", 10, 8, &[2, 3, 2, 3], 48_000)
    }

    /// 60 BPM, 4/4, 1,000,000 Hz: every span is 1,000,000 frames.
    fn tw() -> RefRequest {
        timeline_of("60", 4, 4, &[1, 1, 1, 1], 1_000_000)
    }

    fn set_of(divisions: &[u64]) -> BTreeSet<u64> {
        divisions.iter().copied().collect()
    }

    fn model_count(
        base: &RefRequest,
        first: i128,
        end: i128,
        divisions: &[u64],
        nearest: bool,
    ) -> i128 {
        let tl = Tl::new(base);
        let (lo, hi) = v04::interval(&tl, first, end, nearest);
        v04::count_mobius(&tl, &set_of(divisions), &lo, &hi)
    }

    fn request_text(
        base: &RefRequest,
        operation: &str,
        first: i128,
        end: i128,
        divisions: &BTreeSet<u64>,
        assign: Option<&str>,
        frame_rounding: bool,
    ) -> String {
        let divisions = if divisions.is_empty() {
            String::new()
        } else {
            let list: Vec<u64> = divisions.iter().copied().collect();
            format!(",\"divisions\":{}", numbers(&list))
        };
        let assign = assign.map_or_else(String::new, |word| format!(",\"assign\":\"{word}\""));
        let frame_rounding = if frame_rounding {
            ",\"frameRounding\":\"nearest\""
        } else {
            ""
        };
        format!(
            "{{\"version\":\"0.4\",\"operation\":\"{operation}\",{},\"window\":{{\"firstFrame\":\"{first}\",\"endFrameExclusive\":\"{end}\"}}{divisions}{assign}{frame_rounding}}}",
            timeline_fields(base)
        )
    }

    fn ask(text: &str) -> Result<Answer, ContractError> {
        answer_any_encoded(text.as_bytes())
    }

    fn engine_positions(text: &str) -> Vec<Position> {
        match ask(text) {
            Ok(Answer::Window(result)) => result.positions,
            other => panic!("a window result was expected: {other:?}\n{text}"),
        }
    }

    fn engine_count(text: &str) -> i128 {
        match ask(text) {
            Ok(Answer::Count(result)) => result.count.parse().expect("a count"),
            other => panic!("a count result was expected: {other:?}\n{text}"),
        }
    }

    /// The exact time of a position: `frame + remainder`.
    fn position_time(position: &Position) -> BigRational {
        let part = |text: &str| -> i128 { text.parse().expect("a decimal number") };
        rat(part(&position.time.frame), 1)
            + rat(
                part(&position.time.remainder.numerator),
                part(&position.time.remainder.denominator),
            )
    }

    type Key = (i64, u64, String, String);

    /// A window of the cap test: label, timeline, divisions, first frame, end
    /// frame and whether the assignment is `nearest-frame`.
    type CapCase = (&'static str, RefRequest, Vec<u64>, i128, i128, bool);

    fn engine_key(position: &Position) -> Key {
        (
            position.coordinate.bar,
            position.coordinate.span,
            position.coordinate.fraction.numerator.clone(),
            position.coordinate.fraction.denominator.clone(),
        )
    }

    fn model_key(tick: &v04::Tick) -> Key {
        (
            i64::try_from(tick.bar).expect("a bar"),
            u64::try_from(tick.span + 1).expect("a small span"),
            tick.fraction.numer().to_string(),
            tick.fraction.denom().to_string(),
        )
    }

    /// What the engine's error must say for the model's refusal.
    fn assert_error_is(label: &str, operation: &str, fault: Fault, error: &ContractError) {
        let (code, rule, limit, field): (ErrorCode, Option<&str>, Option<&str>, Option<String>) =
            match fault {
                Fault::End => (
                    ErrorCode::LimitExceeded,
                    None,
                    Some("bar-number"),
                    Some("window.endFrameExclusive".to_owned()),
                ),
                Fault::Positions => (ErrorCode::LimitExceeded, None, Some("positions"), None),
                Fault::UnitMix(index) => (
                    ErrorCode::InvalidField,
                    Some("unit-mix"),
                    None,
                    Some(format!("cycleLengths[{index}].unit")),
                ),
                Fault::BeforeOrigin(index) => (
                    ErrorCode::InvalidField,
                    Some("before-origin"),
                    None,
                    Some(format!("items[{index}].cycle")),
                ),
                Fault::Bar(index) => (
                    ErrorCode::LimitExceeded,
                    None,
                    Some("bar-number"),
                    Some(if operation == "unphase" {
                        format!("items[{index}].cycle")
                    } else {
                        format!("points[{index}]")
                    }),
                ),
                Fault::CountBar => (
                    ErrorCode::LimitExceeded,
                    None,
                    Some("bar-number"),
                    Some("count".to_owned()),
                ),
                Fault::TooWide => (ErrorCode::UnrepresentableValue, None, None, None),
            };
        assert_eq!(error.code, code, "{label}: {fault:?}: {error:?}");
        if fault != Fault::TooWide {
            assert_eq!(error.field, field, "{label}: {fault:?}");
            assert_eq!(error.rule.as_deref(), rule, "{label}: {fault:?}");
            assert_eq!(
                error.limit.as_ref().map(|limit| limit.name.as_str()),
                limit,
                "{label}: {fault:?}"
            );
        }
    }

    /// The engine says what the model says: the same text, or the error the
    /// model's refusal names. Returns whether it was an answer.
    fn assert_engine_agrees(
        label: &str,
        operation: &str,
        request: &str,
        model: Result<String, Fault>,
    ) -> bool {
        match (model, ask(request)) {
            (Ok(text), Ok(answer)) => {
                let written = encode_answer(&answer);
                assert!(
                    written == text,
                    "{label}: the engine and the model disagree: {}\n{request}",
                    text_difference(&written, &text)
                );
                true
            }
            (Err(fault), Err(error)) => {
                assert_error_is(label, operation, fault, &error);
                false
            }
            (Ok(_), Err(error)) => {
                panic!("{label}: the engine refuses what the model answers: {error:?}\n{request}")
            }
            (Err(fault), Ok(_)) => {
                panic!("{label}: the engine answers what the model refuses ({fault:?})\n{request}")
            }
        }
    }

    // -- random inputs -------------------------------------------------------------------

    /// Divisions that keep the brute force small, now and then one too fine for
    /// most spans.
    fn divisions_of(rng: &mut Rng) -> BTreeSet<u64> {
        const POOL: [u64; 17] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 16, 24, 32, 48, 60, 64, 100];
        let count = rng.below(3) + 1;
        let mut set: BTreeSet<u64> = (0..count).map(|_| rng.pick(&POOL)).collect();
        match rng.below(10) {
            0 => {
                set.insert(1_000);
            }
            1 => {
                set.insert(30_000);
            }
            _ => {}
        }
        set
    }

    fn random_bar(rng: &mut Rng) -> u64 {
        match rng.below(8) {
            0 => 1,
            1 => BAR_LIMIT,
            2 => 2,
            _ => rng.below(3_000) + 1,
        }
    }

    fn random_span(rng: &mut Rng, tl: &Tl) -> usize {
        usize::try_from(rng.below(u64::try_from(tl.spans()).expect("small"))).expect("small")
    }

    fn random_fraction(rng: &mut Rng) -> BigRational {
        let q = i128::from(rng.below(6)) + 1;
        rat(i128::from(rng.below(u64::try_from(q).expect("small"))), q)
    }

    /// A whole-frame window `[first, end)`, often near a tick, a bar line or the
    /// endpoint, never beyond the endpoint of its assignment.
    fn random_frames(rng: &mut Rng, tl: &Tl, nearest: bool) -> (i128, i128) {
        let endpoint = v04::endpoint(tl, nearest);
        let near = v04::to_i128(
            &tl.time_at(random_bar(rng), random_span(rng, tl), &random_fraction(rng))
                .floor(),
        );
        let first = if rng.below(8) == 0 {
            endpoint - i128::from(rng.below(3_000))
        } else {
            near + i128::from(rng.below(5)) - 2
        }
        .clamp(0, endpoint);
        let length = i128::from(rng.pick(&[0_u64, 1, 2, 5, 40, 500, 5_000, 40_000]));
        (first, (first + length).min(endpoint))
    }

    /// An instant as the request writes it, with its time in frames.
    fn random_instant(rng: &mut Rng, tl: &Tl) -> (String, BigRational) {
        let bar = random_bar(rng);
        let span = random_span(rng, tl);
        let fraction = random_fraction(rng);
        let tick = tl.time_at(bar, span, &fraction);
        match rng.below(3) {
            0 => (
                format!(
                    "{{\"coordinate\":{{\"bar\":{bar},\"span\":{},\"fraction\":{}}}}}",
                    span + 1,
                    fraction_text(&fraction)
                ),
                tick,
            ),
            1 => {
                let shift = if bar == BAR_LIMIT {
                    v04::int(0)
                } else {
                    rat(i128::from(rng.below(5)), i128::from(rng.below(4)) + 1)
                };
                let time = tick + shift;
                let frame = time.floor();
                let rest = &time - &frame;
                let json = if rest == v04::int(0) {
                    format!("{{\"frame\":\"{}\"}}", frame.to_integer())
                } else {
                    format!(
                        "{{\"frame\":\"{}\",\"remainder\":{}}}",
                        frame.to_integer(),
                        fraction_text(&rest)
                    )
                };
                (json, time)
            }
            _ => {
                let seconds = &tick / ratio(tl.request.sample_rate, 1);
                (format!("{{\"seconds\":{}}}", fraction_text(&seconds)), tick)
            }
        }
    }

    fn random_cycle(rng: &mut Rng, units: &[Unit]) -> (String, Cycle) {
        let unit = rng.pick(units);
        let (numerator, denominator) = match unit {
            Unit::Frames => (rng.below(9_000) + 1, rng.below(3) + 1),
            _ => (rng.below(9) + 1, rng.below(4) + 1),
        };
        let amount = rat(i128::from(numerator), i128::from(denominator));
        (
            format!(
                "{{\"amount\":{},\"unit\":\"{}\"}}",
                fraction_text(&amount),
                unit.word()
            ),
            Cycle { amount, unit },
        )
    }

    fn anchor_member(anchor: Option<&str>) -> String {
        anchor.map_or_else(String::new, |anchor| format!(",\"anchor\":{anchor}"))
    }

    /// A `phase`, `unphase` or `coincidence`-style request around one cycle.
    fn cycle_request(
        base: &RefRequest,
        operation: &str,
        cycle: &str,
        anchor: Option<&str>,
        tail: &str,
    ) -> String {
        format!(
            "{{\"version\":\"0.4\",\"operation\":\"{operation}\",{},\"cycleLength\":{cycle}{}{tail}}}",
            timeline_fields(base),
            anchor_member(anchor)
        )
    }

    fn coordinate_instant(position: &Position) -> String {
        let coordinate = &position.coordinate;
        format!(
            "{{\"coordinate\":{{\"bar\":{},\"span\":{},\"fraction\":{{\"numerator\":\"{}\",\"denominator\":\"{}\"}}}}}}",
            coordinate.bar,
            coordinate.span,
            coordinate.fraction.numerator,
            coordinate.fraction.denominator
        )
    }

    fn divisions_member(divisions: &BTreeSet<u64>) -> String {
        if divisions.is_empty() {
            String::new()
        } else {
            let list: Vec<u64> = divisions.iter().copied().collect();
            format!(",\"divisions\":{}", numbers(&list))
        }
    }

    // -- the committed files ---------------------------------------------------------------

    /// The compact text of the `expected` member of a committed file.
    fn committed_expected_text(text: &str) -> String {
        let start = text.find("\"expected\":").expect("an expected member") + "\"expected\":".len();
        let body = text[start..]
            .trim_end()
            .strip_suffix('}')
            .expect("the fixture object closes after its expected member");
        body.chars().filter(|c| !c.is_whitespace()).collect()
    }

    fn fixture_paths(folder: &str) -> Vec<std::path::PathBuf> {
        let mut paths: Vec<std::path::PathBuf> = fs::read_dir(fixtures_directory().join(folder))
            .unwrap_or_else(|error| panic!("{folder}: {error}"))
            .map(|entry| entry.expect("a readable entry").path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .collect();
        paths.sort();
        paths
    }

    /// The model, and the engine, reproduce every committed file of a folder.
    fn reproduce(folder: &str, files: usize) {
        reproduce_with(folder, files, v04::BRUTE_BUDGET);
    }

    fn reproduce_with(folder: &str, files: usize, budget: u128) {
        let paths = fixture_paths(folder);
        assert_eq!(paths.len(), files, "the files of fixtures/{folder}");
        for path in paths {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let example = parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            let committed = committed_expected_text(&text);
            let model = v04::expected_text_with(&example.request, budget).unwrap_or_else(|fault| {
                panic!(
                    "{}: the model refuses a recorded success: {fault:?}",
                    example.name
                )
            });
            assert!(
                model == committed,
                "{}: the Rust model and the Python derivation disagree: {}",
                example.name,
                text_difference(&committed, &model)
            );
            let engine = ask(&example.request).unwrap_or_else(|error| {
                panic!("{}: the engine refuses it: {error:?}", example.name)
            });
            let written = encode_answer(&engine);
            assert!(
                written == committed,
                "{}: the engine and the committed file disagree: {}",
                example.name,
                text_difference(&committed, &written)
            );
        }
    }

    #[test]
    fn v04_the_model_reproduces_every_committed_window_file() {
        reproduce("window", 31);
    }

    #[test]
    fn v04_the_model_reproduces_every_committed_count_file() {
        reproduce("count", 13);
    }

    #[test]
    fn v04_the_model_reproduces_every_committed_phase_file() {
        reproduce("phase", 12);
    }

    #[test]
    fn v04_the_model_reproduces_every_committed_unphase_file() {
        reproduce("unphase", 6);
    }

    #[test]
    fn v04_the_model_reproduces_every_committed_coincidence_file() {
        reproduce("coincidence", 11);
    }

    #[test]
    fn v04_the_model_refusals_are_the_errors_the_raw_cases_record() {
        let cases: [(&str, &str, Fault); 12] = [
            ("window-beyond-the-endpoint-time", "window", Fault::End),
            (
                "window-beyond-the-endpoint-nearest-frame",
                "window",
                Fault::End,
            ),
            (
                "window-beyond-the-endpoint-fractional-end",
                "window",
                Fault::End,
            ),
            ("count-beyond-the-endpoint-time", "count", Fault::End),
            (
                "count-beyond-the-endpoint-nearest-frame",
                "count",
                Fault::End,
            ),
            ("window-5001-bars-over-the-cap", "window", Fault::Positions),
            (
                "window-one-beyond-the-positions-limit",
                "window",
                Fault::Positions,
            ),
            (
                "coincidence-point-beyond-the-last-bar",
                "coincidence",
                Fault::CountBar,
            ),
            ("coincidence-unit-mix", "coincidence", Fault::UnitMix(1)),
            ("unphase-before-origin", "unphase", Fault::BeforeOrigin(0)),
            ("unphase-bar-beyond-the-limit", "unphase", Fault::Bar(0)),
            ("phase-instant-beyond-the-last-bar", "phase", Fault::Bar(0)),
        ];
        for (name, operation, fault) in cases {
            let path = fixtures_directory()
                .join("raw")
                .join(format!("{name}.json"));
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let case = parse_raw_input_case(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            let RawInput::Text(request) = &case.input else {
                panic!("{name}: a text case");
            };
            assert_eq!(v04::expected_text(request), Err(fault), "{name}: the model");
            assert_error_is(name, operation, fault, &case.expected);
            let engine = ask(request).expect_err("the engine refuses it");
            assert_error_is(name, operation, fault, &engine);
        }
    }

    // -- hand-worked numbers -------------------------------------------------------------------

    #[test]
    fn v04_hand_worked_numbers_of_the_contract() {
        // The endpoints: TA's L is a whole number, TF's is 89,501,538,461 + 7/13.
        let (tl_a, tl_f) = (Tl::new(&ta()), Tl::new(&tf()));
        assert_eq!(v04::endpoint(&tl_a, false), 96_960_000_000);
        assert_eq!(v04::endpoint(&tl_a, true), 96_960_000_001);
        assert_eq!(v04::end_of(&tl_f), rat(1_163_520_000_000, 13));
        assert_eq!(v04::endpoint(&tl_f, false), 89_501_538_462);
        assert_eq!(v04::endpoint(&tl_f, true), 89_501_538_463);
        // 3.1: a bar, 8 bars, 32 bars and the cap, divisions 5 and 6.
        let counts = |end: i128| model_count(&ta(), 0, end, &[5, 6], false);
        assert_eq!(counts(96_000), 40);
        assert_eq!(counts(768_000), 320);
        assert_eq!(counts(3_072_000), 1_280);
        assert_eq!(counts(480_000_000), 200_000);
        assert_eq!(counts(480_096_000), 200_040);
        // Eight divisions: 44,800 ticks a bar, so 4 bars are within the cap and 5 are not.
        let dense = [1_000, 1_500, 2_000, 2_400, 3_000, 4_000, 4_800, 6_000];
        assert_eq!(model_count(&ta(), 0, 96_000, &dense, false), 44_800);
        assert_eq!(model_count(&ta(), 0, 384_000, &dense, false), 179_200);
        assert_eq!(model_count(&ta(), 0, 480_000, &dense, false), 224_000);
        // 12 divisions: 624 a bar.
        let twelve = [5, 6, 7, 9, 10, 12, 16, 24, 32, 48, 60, 64];
        assert_eq!(model_count(&ta(), 0, 96_000, &twelve, false), 624);
        // CT2 and CT3 on the one-million-hertz timeline.
        assert_eq!(
            model_count(&tw(), 0, 4_000_000, &[250_000], false),
            1_000_000
        );
        assert_eq!(
            model_count(&tw(), 0, 4_000_000_000_000, &[1_000_000, 250_000, 3], false),
            4_000_008_000_000
        );
        // Two ticks that round to one sample are two ticks.
        assert_eq!(model_count(&ta(), 1, 2, &[24_000, 23_999], false), 2);
    }

    #[test]
    fn v04_hand_worked_exact_sections_of_the_bar_line_at_82687_and_a_half() {
        // 3.2 (2): TB, divisions [4]. Bar 1 is [0, 82,687.5); its covering window
        // [0, 82,688) holds 17 ticks, the 17th being the bar-2 downbeat, which
        // the exact filter drops: 16. Bar 2 is [82,687.5, 165,375); its covering
        // window [82,687, 165,375) holds 16 and the filter drops none.
        let tl = Tl::new(&tb());
        let divisions = set_of(&[4]);
        let (lo, hi) = v04::interval(&tl, 0, 82_688, false);
        assert_eq!(v04::count_mobius(&tl, &divisions, &lo, &hi), 17);
        let (lo, hi) = v04::interval(&tl, 82_687, 82_688, false);
        assert_eq!(v04::count_mobius(&tl, &divisions, &lo, &hi), 1);
        let bar_one = v04::brute_ticks(&tl, &divisions, &v04::int(0), &rat(165_375, 2));
        assert_eq!(bar_one.len(), 16);
        let (lo, hi) = v04::interval(&tl, 82_687, 165_375, false);
        let covering = v04::brute_ticks(&tl, &divisions, &lo, &hi);
        assert_eq!(covering.len(), 16);
        assert_eq!(covering[0].bar, 2);
        assert_eq!(covering[0].time_of(&tl), rat(165_375, 2));
        let bar_two = v04::brute_ticks(&tl, &divisions, &rat(165_375, 2), &rat(165_375, 1));
        assert_eq!(bar_two, covering);
    }

    #[test]
    fn v04_the_high_divisor_count_workload_has_the_numbers_of_the_contract() {
        const HIGH: [u64; 64] = [
            332_640, 360_360, 393_120, 415_800, 443_520, 471_240, 480_480, 491_400, 498_960,
            514_080, 524_160, 526_680, 540_540, 554_400, 556_920, 574_560, 582_120, 589_680,
            600_600, 604_800, 617_760, 622_440, 628_320, 637_560, 642_600, 655_200, 665_280,
            685_440, 687_960, 693_000, 695_520, 702_240, 706_860, 718_200, 720_720, 739_200,
            742_560, 748_440, 753_480, 756_000, 766_080, 771_120, 772_200, 776_160, 785_400,
            786_240, 790_020, 803_880, 807_840, 813_960, 831_600, 856_800, 861_840, 887_040,
            900_900, 907_200, 917_280, 926_640, 942_480, 957_600, 960_960, 970_200, 982_800,
            997_920,
        ];
        assert_eq!(set_of(&HIGH).len(), 64);
        // One span: the Moebius count and the independent sum of Euler's phi.
        assert_eq!(
            v04::span_ticks(&HIGH, &v04::int(0), &v04::int(1)),
            28_428_240
        );
        assert_eq!(i128::from(distinct_fractions(&HIGH)), 28_428_240);
        // A bar and a million bars, by the model and by the engine.
        for (end, ticks) in [
            (4_000_000_i128, 113_712_960_i128),
            (4_000_000_000_000, 113_712_960_000_000),
        ] {
            assert_eq!(model_count(&tw(), 0, end, &HIGH, false), ticks);
            let text = request_text(&tw(), "count", 0, end, &set_of(&HIGH), None, false);
            assert_eq!(engine_count(&text), ticks);
        }
    }

    // -- the endpoints and the last tick ---------------------------------------------------------

    #[test]
    fn v04_the_endpoints_are_valid_one_frame_beyond_is_refused_and_the_last_tick_is_retrievable() {
        for (name, base) in [
            ("TA", ta()),
            ("TF", tf()),
            ("TG", tg()),
            ("TC", tc()),
            ("TB", tb()),
        ] {
            let tl = Tl::new(&base);
            let divisions = set_of(&[7]);
            for nearest in [false, true] {
                let word = if nearest { "nearest-frame" } else { "time" };
                let endpoint = v04::endpoint(&tl, nearest);
                for (end, valid) in [(endpoint, true), (endpoint + 1, false)] {
                    let label = format!("{name} {word} end {end}");
                    let query = WindowQuery {
                        first: endpoint - 3,
                        end,
                        divisions: divisions.clone(),
                        nearest_assign: nearest,
                        rounding: false,
                    };
                    for operation in ["window", "count"] {
                        let text = request_text(
                            &base,
                            operation,
                            endpoint - 3,
                            end,
                            &divisions,
                            Some(word),
                            false,
                        );
                        let model = if operation == "window" {
                            v04::window_doc(&base, &query, v04::BRUTE_BUDGET)
                        } else {
                            v04::count_doc(&base, &query, v04::BRUTE_BUDGET)
                        };
                        assert_eq!(model.is_ok(), valid, "{label} {operation}");
                        assert_engine_agrees(&label, operation, &text, model);
                    }
                }
                // The last tick of the timeline is in its assigned bin, which is
                // never beyond the endpoint.
                let end_of = v04::end_of(&tl);
                let last_bar = (&end_of - tl.bar_length().clone(), end_of);
                let ticks = v04::brute_ticks(&tl, &divisions, &last_bar.0, &last_bar.1);
                let last = ticks.last().expect("the last bar has ticks");
                let time = last.time_of(&tl);
                let shifted = if nearest {
                    &time + rat(1, 2)
                } else {
                    time.clone()
                };
                let bin = v04::to_i128(&shifted.floor());
                assert!(bin < endpoint, "{name} {word}: the bin of the last tick");
                let text =
                    request_text(&base, "window", bin, bin + 1, &divisions, Some(word), false);
                let keys: Vec<Key> = engine_positions(&text).iter().map(engine_key).collect();
                assert!(
                    keys.contains(&model_key(last)),
                    "{name} {word}: the last tick is not in its bin {bin}"
                );
            }
        }
    }

    // -- seeded properties: window and count ---------------------------------------------------------

    #[test]
    fn v04_seeded_count_equals_the_window_length_and_the_model_in_both_assignments() {
        let mut rng = Rng(0x0400_C0DE);
        let (mut compared, mut with_positions) = (0_u32, 0_u32);
        for case in 0..80_u32 {
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let divisions = divisions_of(&mut rng);
            let nearest_assign = case % 2 == 1;
            let (first, end) = random_frames(&mut rng, &tl, nearest_assign);
            let (lo, hi) = v04::interval(&tl, first, end, nearest_assign);
            let count = v04::count_mobius(&tl, &divisions, &lo, &hi);
            if count > SEEDED_POSITIONS {
                continue;
            }
            let frame_rounding = rng.below(3) == 0;
            let assign = if nearest_assign {
                Some("nearest-frame")
            } else if rng.below(2) == 0 {
                Some("time")
            } else {
                None
            };
            let query = WindowQuery {
                first,
                end,
                divisions: divisions.clone(),
                nearest_assign,
                rounding: frame_rounding,
            };
            let label = format!("case {case}");
            let window = request_text(
                &base,
                "window",
                first,
                end,
                &divisions,
                assign,
                frame_rounding,
            );
            let counted = request_text(&base, "count", first, end, &divisions, assign, false);
            assert!(assert_engine_agrees(
                &label,
                "window",
                &window,
                v04::window_doc(&base, &query, SEEDED_BUDGET)
            ));
            assert!(assert_engine_agrees(
                &label,
                "count",
                &counted,
                v04::count_doc(&base, &query, SEEDED_BUDGET)
            ));
            // The engine's two answers agree with each other and with the model.
            let positions = engine_positions(&window).len();
            assert_eq!(i128::try_from(positions).expect("small"), count, "{label}");
            assert_eq!(engine_count(&counted), count, "{label}");
            compared += 1;
            with_positions += u32::from(positions > 0);
        }
        assert!(compared >= 50, "{compared} windows compared");
        assert!(with_positions >= 30, "{with_positions} windows held a tick");
    }

    #[test]
    fn v04_seeded_adjacent_windows_tile_under_both_assignments_including_the_endpoint() {
        let mut rng = Rng(0x0400_711E);
        let (mut checked, mut at_endpoint, mut non_empty) = (0_u32, 0_u32, 0_u32);
        for case in 0..90_u32 {
            let nearest_assign = case % 2 == 1;
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let divisions = divisions_of(&mut rng);
            let endpoint = v04::endpoint(&tl, nearest_assign);
            let (a, c) = if case % 3 == 0 {
                (
                    (endpoint - 1 - i128::from(rng.below(2_500))).max(0),
                    endpoint,
                )
            } else {
                random_frames(&mut rng, &tl, nearest_assign)
            };
            let b = a + i128::from(rng.below(u64::try_from(c - a + 1).expect("small")));
            let (lo, hi) = v04::interval(&tl, a, c, nearest_assign);
            if v04::count_mobius(&tl, &divisions, &lo, &hi) > SEEDED_POSITIONS {
                continue;
            }
            let word = Some(if nearest_assign {
                "nearest-frame"
            } else {
                "time"
            });
            let first = engine_positions(&request_text(
                &base, "window", a, b, &divisions, word, false,
            ));
            let second = engine_positions(&request_text(
                &base, "window", b, c, &divisions, word, false,
            ));
            let whole = engine_positions(&request_text(
                &base, "window", a, c, &divisions, word, false,
            ));
            let mut joined = first;
            joined.extend(second);
            assert_eq!(
                joined, whole,
                "case {case}: [{a}, {b}) and [{b}, {c}) tile [{a}, {c})"
            );
            // Each tick once, and exactly the model's ticks of [a, c).
            let keys: Vec<Key> = whole.iter().map(engine_key).collect();
            let unique: BTreeSet<&Key> = keys.iter().collect();
            assert_eq!(unique.len(), keys.len(), "case {case}: no tick twice");
            let ticks = v04::brute_ticks(&tl, &divisions, &lo, &hi);
            let expected: Vec<Key> = ticks.iter().map(model_key).collect();
            assert_eq!(keys, expected, "case {case}");
            checked += 1;
            at_endpoint += u32::from(c == endpoint);
            non_empty += u32::from(!whole.is_empty());
        }
        assert!(checked >= 50, "{checked} tilings");
        assert!(at_endpoint >= 15, "{at_endpoint} tilings to the endpoint");
        assert!(non_empty >= 25, "{non_empty} tilings held a tick");
    }

    #[test]
    fn v04_seeded_exact_sections_by_covering_window_equal_a_brute_force_exact_selection() {
        let mut rng = Rng(0x0400_5EC7);
        let (mut checked, mut dropped, mut kept_total) = (0_u32, 0_usize, 0_usize);
        for case in 0..80_u32 {
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let divisions = divisions_of(&mut rng);
            let tick = tl.time_at(
                random_bar(&mut rng),
                random_span(&mut rng, &tl),
                &random_fraction(&mut rng),
            );
            let a = (tick + rat(i128::from(rng.below(9)) - 4, i128::from(rng.below(4)) + 1))
                .max(v04::int(0));
            let b = (&a + rat(i128::from(rng.below(3_000)), i128::from(rng.below(5)) + 1))
                .min(v04::end_of(&tl));
            if b < a {
                continue;
            }
            // The covering window [floor a, ceil b), assigned by time.
            let first = v04::to_i128(&a.floor());
            let end = v04::to_i128(&b.ceil());
            let (lo, hi) = v04::interval(&tl, first, end, false);
            if v04::count_mobius(&tl, &divisions, &lo, &hi) > SEEDED_POSITIONS {
                continue;
            }
            let text = request_text(&base, "window", first, end, &divisions, Some("time"), false);
            let covering = engine_positions(&text);
            let kept: Vec<Key> = covering
                .iter()
                .filter(|position| {
                    let time = position_time(position);
                    a <= time && time < b
                })
                .map(engine_key)
                .collect();
            let exact: Vec<Key> = v04::brute_ticks(&tl, &divisions, &a, &b)
                .iter()
                .map(model_key)
                .collect();
            assert_eq!(kept, exact, "case {case}: the section [{a}, {b})");
            dropped += covering.len() - kept.len();
            kept_total += kept.len();
            checked += 1;
        }
        assert!(checked >= 50, "{checked} sections");
        assert!(dropped > 0, "the filter dropped a slack tick at least once");
        assert!(kept_total > 50, "{kept_total} ticks kept");
    }

    #[test]
    fn v04_the_positions_limit_is_decided_from_the_count_before_any_position_is_built() {
        let dense: Vec<u64> = vec![1_000, 1_500, 2_000, 2_400, 3_000, 4_000, 4_800, 6_000];
        let cases: Vec<CapCase> = vec![
            ("TA a bar", ta(), vec![5, 6], 0, 96_000, false),
            ("TA 5000 bars", ta(), vec![5, 6], 0, 480_000_000, false),
            ("TA 5001 bars", ta(), vec![5, 6], 0, 480_096_000, false),
            (
                "TA 5001 bars nearest",
                ta(),
                vec![5, 6],
                0,
                480_096_000,
                true,
            ),
            ("dense 4 bars", ta(), dense.clone(), 0, 384_000, false),
            ("dense 5 bars", ta(), dense.clone(), 0, 480_000, false),
            ("TW a bar", tw(), vec![250_000], 0, 4_000_000, false),
            ("TW a bar nearest", tw(), vec![250_000], 1, 4_000_001, true),
            (
                "TW a million bars",
                tw(),
                vec![1_000_000, 250_000, 3],
                0,
                4_000_000_000_000,
                false,
            ),
            (
                "TA 200,001 of division 6",
                ta(),
                vec![6],
                0,
                800_000_001,
                false,
            ),
            (
                "TA 200,000 of division 6",
                ta(),
                vec![6],
                0,
                800_000_000,
                false,
            ),
        ];
        let mut refused = 0;
        let mut answered = 0;
        for (label, base, divisions, first, end, nearest) in &cases {
            let divisions = set_of(divisions);
            let word = Some(if *nearest { "nearest-frame" } else { "time" });
            let count = {
                let tl = Tl::new(base);
                let (lo, hi) = v04::interval(&tl, *first, *end, *nearest);
                v04::count_mobius(&tl, &divisions, &lo, &hi)
            };
            let counted = request_text(base, "count", *first, *end, &divisions, word, false);
            assert_eq!(engine_count(&counted), count, "{label}: count");
            let window = request_text(base, "window", *first, *end, &divisions, word, false);
            if count > v04::CAP {
                let error = ask(&window).expect_err("a window above the cap is refused");
                assert_error_is(label, "window", Fault::Positions, &error);
                assert_eq!(
                    error.limit.as_ref().map(|l| l.value.as_str()),
                    Some("200000")
                );
                refused += 1;
            } else if count <= SEEDED_POSITIONS {
                assert_eq!(
                    i128::try_from(engine_positions(&window).len()).expect("small"),
                    count,
                    "{label}"
                );
                answered += 1;
            }
        }
        assert!(refused >= 6, "{refused} refusals");
        assert!(answered >= 1, "{answered} answered windows");

        // At the threshold itself: the largest end whose count is within the cap
        // is counted by the engine and the next frame is refused as a window.
        let tl = Tl::new(&ta());
        let divisions = set_of(&dense);
        let count_at = |end: i128| {
            let (lo, hi) = v04::interval(&tl, 0, end, false);
            v04::count_mobius(&tl, &divisions, &lo, &hi)
        };
        let (mut low, mut high) = (0_i128, 480_000_i128);
        assert!(count_at(low) <= v04::CAP && count_at(high) > v04::CAP);
        while high - low > 1 {
            let middle = (low + high) / 2;
            if count_at(middle) <= v04::CAP {
                low = middle;
            } else {
                high = middle;
            }
        }
        assert!(count_at(low) <= v04::CAP && count_at(low + 1) > v04::CAP);
        let at = request_text(&ta(), "count", 0, low, &divisions, None, false);
        assert_eq!(engine_count(&at), count_at(low));
        let beyond = request_text(&ta(), "count", 0, low + 1, &divisions, None, false);
        assert_eq!(engine_count(&beyond), count_at(low + 1));
        let refusal = ask(&request_text(
            &ta(),
            "window",
            0,
            low + 1,
            &divisions,
            None,
            false,
        ))
        .expect_err("one frame above the cap");
        assert_error_is("threshold", "window", Fault::Positions, &refusal);
    }

    #[test]
    fn v04_seeded_long_windows_are_counted_by_the_engine_as_the_model_counts_them() {
        let mut rng = Rng(0x0400_CA95);
        let pool: [u64; 12] = [
            1_000, 1_500, 2_000, 2_400, 3_000, 4_000, 4_800, 6_000, 5, 6, 24_000, 7,
        ];
        let (mut refused, mut small) = (0_u32, 0_u32);
        for case in 0..40_u32 {
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let nearest_assign = case % 2 == 0;
            let divisions: BTreeSet<u64> = (0..rng.below(4) + 1).map(|_| rng.pick(&pool)).collect();
            let endpoint = v04::endpoint(&tl, nearest_assign);
            let first = v04::to_i128(&tl.time_at(random_bar(&mut rng), 0, &v04::int(0)).floor())
                .min(endpoint);
            let end = (first
                + i128::from(rng.pick(&[3_u64, 3_000, 500_000, 5_000_000, 50_000_000])))
            .min(endpoint);
            let (lo, hi) = v04::interval(&tl, first, end, nearest_assign);
            let count = v04::count_mobius(&tl, &divisions, &lo, &hi);
            let word = Some(if nearest_assign {
                "nearest-frame"
            } else {
                "time"
            });
            assert_eq!(
                engine_count(&request_text(
                    &base, "count", first, end, &divisions, word, false
                )),
                count,
                "case {case}"
            );
            let window = request_text(&base, "window", first, end, &divisions, word, false);
            if count > v04::CAP {
                let error = ask(&window).expect_err("above the cap");
                assert_error_is(&format!("case {case}"), "window", Fault::Positions, &error);
                refused += 1;
            } else if count <= 1_500 {
                assert_eq!(
                    i128::try_from(engine_positions(&window).len()).expect("small"),
                    count,
                    "case {case}"
                );
                small += 1;
            }
        }
        assert!(refused >= 3, "{refused} windows above the cap");
        assert!(small >= 10, "{small} small windows built");
    }

    // -- seeded properties: phase, unphase and coincidence -----------------------------------------------------

    #[test]
    fn v04_seeded_phase_and_unphase_are_exact_inverses_in_both_directions() {
        let mut rng = Rng(0x0400_9A5E);
        let (mut forward, mut backward, mut refused) = (0_u32, 0_u32, 0_u32);
        for case in 0..80_u32 {
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let (cycle_json, cycle) = random_cycle(&mut rng, &Unit::ALL);
            let (anchor_json, anchor) = if rng.below(2) == 0 {
                (None, v04::int(0))
            } else {
                let (json, time) = random_instant(&mut rng, &tl);
                (Some(json), time)
            };
            let anchor_json = anchor_json.as_deref();
            let label = format!("case {case}");

            // Phase of random instants, then unphase of what it said: the same time.
            let points: Vec<(String, BigRational)> =
                (0..5).map(|_| random_instant(&mut rng, &tl)).collect();
            let list: Vec<&str> = points.iter().map(|(json, _)| json.as_str()).collect();
            let times: Vec<BigRational> = points.iter().map(|(_, time)| time.clone()).collect();
            let phase_text = cycle_request(
                &base,
                "phase",
                &cycle_json,
                anchor_json,
                &format!(",\"points\":[{}]", list.join(",")),
            );
            assert!(assert_engine_agrees(
                &label,
                "phase",
                &phase_text,
                v04::phase_doc(&base, &cycle, &anchor, &times)
            ));
            let Ok(Answer::Phase(phased)) = ask(&phase_text) else {
                panic!("{label}: a phase result");
            };
            let items: Vec<String> = phased
                .points
                .iter()
                .map(|point| {
                    format!(
                        "{{\"cycle\":\"{}\",\"phase\":{{\"numerator\":\"{}\",\"denominator\":\"{}\"}}}}",
                        point.cycle, point.phase.numerator, point.phase.denominator
                    )
                })
                .collect();
            let unphase_text = cycle_request(
                &base,
                "unphase",
                &cycle_json,
                anchor_json,
                &format!(",\"items\":[{}]{}", items.join(","), rounding(&base)),
            );
            let Ok(Answer::Unphase(unphased)) = ask(&unphase_text) else {
                panic!("{label}: the unphase of what phase returned is refused: {unphase_text}");
            };
            for (position, time) in unphased.points.iter().zip(&times) {
                assert_eq!(
                    &position_time(position),
                    time,
                    "{label}: unphase(phase(t)) is t"
                );
            }
            forward += 1;

            // Unphase of random (cycle, phase) items; when it is within the timeline
            // the phase of what it returned is the same cycle and phase.
            let wanted: Vec<(i128, BigRational)> = (0..4)
                .map(|_| {
                    let q = i128::from(rng.below(7)) + 1;
                    (
                        i128::from(rng.below(8)) - 2,
                        rat(i128::from(rng.below(u64::try_from(q).expect("small"))), q),
                    )
                })
                .collect();
            let written: Vec<String> = wanted
                .iter()
                .map(|(index, phase)| {
                    format!(
                        "{{\"cycle\":\"{index}\",\"phase\":{}}}",
                        fraction_text(phase)
                    )
                })
                .collect();
            let divisions = set_of(&[2, 3]);
            let request = cycle_request(
                &base,
                "unphase",
                &cycle_json,
                anchor_json,
                &format!(
                    ",\"items\":[{}]{}{}",
                    written.join(","),
                    divisions_member(&divisions),
                    rounding(&base)
                ),
            );
            let model = v04::unphase_doc(&base, &cycle, &anchor, &wanted, &divisions);
            if !assert_engine_agrees(&label, "unphase", &request, model) {
                refused += 1;
                continue;
            }
            let Ok(Answer::Unphase(result)) = ask(&request) else {
                panic!("{label}: an unphase result");
            };
            let instants: Vec<String> = result.points.iter().map(coordinate_instant).collect();
            let back = cycle_request(
                &base,
                "phase",
                &cycle_json,
                anchor_json,
                &format!(",\"points\":[{}]", instants.join(",")),
            );
            let Ok(Answer::Phase(again)) = ask(&back) else {
                panic!("{label}: the phase of an unphased position is refused: {back}");
            };
            for (point, (index, phase)) in again.points.iter().zip(&wanted) {
                assert_eq!(
                    point.cycle,
                    index.to_string(),
                    "{label}: phase(unphase(c, p)) is c"
                );
                assert_eq!(point.phase.numerator, phase.numer().to_string(), "{label}");
                assert_eq!(
                    point.phase.denominator,
                    phase.denom().to_string(),
                    "{label}"
                );
            }
            backward += 1;
        }
        assert_eq!(forward, 80);
        assert!(backward >= 15, "{backward} backward round trips");
        assert!(
            refused >= 5,
            "{refused} items before the origin or past the last bar"
        );
    }

    #[test]
    fn v04_seeded_unphase_is_offset_of_the_anchor_by_the_cycle_and_phase_times_the_length() {
        let mut rng = Rng(0x0400_0FF5);
        let (mut compared, mut refused) = (0_u32, 0_u32);
        for case in 0..120_u32 {
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let (cycle_json, cycle) = random_cycle(&mut rng, &Unit::ALL);
            let bar = random_bar(&mut rng) % 2_000 + 1;
            let span = random_span(&mut rng, &tl);
            let fraction = random_fraction(&mut rng);
            let anchor_json = format!(
                "{{\"coordinate\":{{\"bar\":{bar},\"span\":{},\"fraction\":{}}}}}",
                span + 1,
                fraction_text(&fraction)
            );
            let anchor = tl.time_at(bar, span, &fraction);
            let q = i128::from(rng.below(7)) + 1;
            let phase = rat(i128::from(rng.below(u64::try_from(q).expect("small"))), q);
            let index = i128::from(rng.below(9)) - 4;
            let divisions = set_of(&[2, 3]);
            let unphase = cycle_request(
                &base,
                "unphase",
                &cycle_json,
                Some(&anchor_json),
                &format!(
                    ",\"items\":[{{\"cycle\":\"{index}\",\"phase\":{}}}]{}{}",
                    fraction_text(&phase),
                    divisions_member(&divisions),
                    rounding(&base)
                ),
            );
            // offset: from the anchor's coordinate by (cycle + phase) x amount of the unit.
            let from = (
                bar,
                u64::try_from(span + 1).expect("small"),
                v04::parts(&fraction).0,
                v04::parts(&fraction).1,
            );
            let amount = v04::parts(&((v04::int(index) + &phase) * &cycle.amount));
            let offset_text = format!(
                "{{\"version\":\"0.4\",\"operation\":\"offset\",{},\"items\":[{}]{}{}}}",
                timeline_fields(&base),
                item_text(&ItemIn {
                    from,
                    amount,
                    unit: cycle.unit
                }),
                divisions_member(&divisions),
                rounding(&base)
            );
            let label = format!("case {case}");
            match (ask(&unphase), ask(&offset_text)) {
                (Ok(Answer::Unphase(unphased)), Ok(Answer::Offset(offset))) => {
                    assert_eq!(unphased.points, offset.points, "{label}: the position");
                    assert_eq!(
                        unphased.unavailable_spans, offset.unavailable_spans,
                        "{label}"
                    );
                    // And the model's own unphase says the same.
                    let model =
                        v04::unphase_doc(&base, &cycle, &anchor, &[(index, phase)], &divisions);
                    assert_eq!(
                        model.as_deref().ok(),
                        Some(encode_answer(&Answer::Unphase(unphased)).as_str()),
                        "{label}"
                    );
                    compared += 1;
                }
                (Err(unphase_error), Err(_)) => {
                    // Both refuse (before the origin or past the last bar), and the model says so.
                    let model =
                        v04::unphase_doc(&base, &cycle, &anchor, &[(index, phase)], &divisions);
                    assert_error_is(
                        &label,
                        "unphase",
                        model.expect_err("the model refuses it"),
                        &unphase_error,
                    );
                    refused += 1;
                }
                (unphased, offset) => panic!(
                    "{label}: unphase {unphased:?} but offset {offset:?}\n{unphase}\n{offset_text}"
                ),
            }
        }
        assert!(compared >= 40, "{compared} equal positions");
        assert!(refused >= 5, "{refused} refusals");
    }

    #[test]
    fn v04_seeded_coincidence_points_are_at_phase_zero_for_every_cycle() {
        let mut rng = Rng(0x0400_C01C);
        let time_units = [Unit::Frames, Unit::Seconds, Unit::WholeNotes, Unit::Bars];
        let (mut answered, mut unit_mix, mut beyond, mut checked) = (0_u32, 0_u32, 0_u32, 0_u32);
        for case in 0..120_u32 {
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let units: &[Unit] = match rng.below(3) {
                0 => &time_units,
                1 => &[Unit::Spans],
                _ => &Unit::ALL,
            };
            let cycles: Vec<(String, Cycle)> = (0..rng.below(4) + 1)
                .map(|_| random_cycle(&mut rng, units))
                .collect();
            let (anchor_json, anchor) = if rng.below(2) == 0 {
                (None, v04::int(0))
            } else {
                let (json, time) = random_instant(&mut rng, &tl);
                (Some(json), time)
            };
            let count = if rng.below(3) == 0 {
                None
            } else {
                Some(rng.below(7))
            };
            let divisions = if rng.below(3) == 0 {
                set_of(&[2, 3])
            } else {
                BTreeSet::new()
            };
            let lengths: Vec<&str> = cycles.iter().map(|(json, _)| json.as_str()).collect();
            let request = format!(
                "{{\"version\":\"0.4\",\"operation\":\"coincidence\",{},\"cycleLengths\":[{}]{}{}{}{}}}",
                timeline_fields(&base),
                lengths.join(","),
                anchor_member(anchor_json.as_deref()),
                count.map_or_else(String::new, |count| format!(",\"count\":{count}")),
                divisions_member(&divisions),
                rounding(&base)
            );
            let label = format!("case {case}");
            let plain: Vec<Cycle> = cycles.iter().map(|(_, cycle)| cycle.clone()).collect();
            let model =
                v04::coincidence_doc(&base, &plain, &anchor, count.unwrap_or(3), &divisions);
            match &model {
                Err(Fault::UnitMix(_)) => unit_mix += 1,
                Err(Fault::CountBar) => beyond += 1,
                _ => {}
            }
            if !assert_engine_agrees(&label, "coincidence", &request, model) {
                continue;
            }
            answered += 1;
            // Every cycle is at phase 0 at every point (checked with `phase`).
            let Ok(Answer::Coincidence(result)) = ask(&request) else {
                panic!("{label}: a coincidence result");
            };
            if result.points.is_empty() {
                continue;
            }
            let instants: Vec<String> = result.points.iter().map(coordinate_instant).collect();
            for (cycle_json, _) in &cycles {
                let text = cycle_request(
                    &base,
                    "phase",
                    cycle_json,
                    anchor_json.as_deref(),
                    &format!(",\"points\":[{}]", instants.join(",")),
                );
                let Ok(Answer::Phase(phased)) = ask(&text) else {
                    panic!("{label}: phase of a coincidence point is refused: {text}");
                };
                for point in &phased.points {
                    assert_eq!(
                        point.phase.numerator, "0",
                        "{label}: a cycle is not at phase 0 at a coincidence point"
                    );
                }
                checked += 1;
            }
        }
        assert!(answered >= 40, "{answered} answered");
        assert!(unit_mix >= 3, "{unit_mix} unit mixes");
        assert!(beyond >= 1, "{beyond} points beyond the last bar");
        assert!(
            checked >= 50,
            "{checked} cycles checked at their coincidence points"
        );
    }

    // -- the larger checks (ignored; run with --ignored) --------------------------------------------------------

    #[test]
    #[ignore = "larger: puts the two densest files (a million candidate ticks each) through the brute force too; run with `cargo test -p timetravel-engine --locked --test reference_model -- --ignored v04_`"]
    fn v04_ignored_the_model_reproduces_the_window_and_count_files_by_brute_force_alone() {
        reproduce_with("window", 31, v04::DENSE_BUDGET);
        reproduce_with("count", 13, v04::DENSE_BUDGET);
    }

    #[test]
    #[ignore = "larger: 3,000 random windows, the Moebius count against the enumeration and the engine; run with `cargo test -p timetravel-engine --locked --test reference_model -- --ignored v04_`"]
    fn v04_ignored_the_moebius_count_equals_the_enumeration_on_3000_random_windows() {
        let mut rng = Rng(0x0400_3000);
        let mut with_ticks = 0_u32;
        for case in 0..3_000_u32 {
            let base = random_timeline(&mut rng);
            let tl = Tl::new(&base);
            let divisions = divisions_of(&mut rng);
            let nearest_assign = case % 2 == 1;
            let (first, end) = random_frames(&mut rng, &tl, nearest_assign);
            let (lo, hi) = v04::interval(&tl, first, end, nearest_assign);
            // `checked_count` compares the count with the enumeration and, for
            // whole bars, with the phi formula; it panics on a difference.
            let count = v04::checked_count(&tl, &divisions, &lo, &hi, SEEDED_BUDGET);
            let word = Some(if nearest_assign {
                "nearest-frame"
            } else {
                "time"
            });
            assert_eq!(
                engine_count(&request_text(
                    &base, "count", first, end, &divisions, word, false
                )),
                count,
                "case {case}"
            );
            with_ticks += u32::from(count > 0);
        }
        assert!(with_ticks > 1_500, "{with_ticks} windows held a tick");
    }

    #[test]
    #[ignore = "larger: the 200,000-position window (WI5b) and the 8- and 32-bar windows (WS1) against the model; run with `cargo test -p timetravel-engine --locked --test reference_model -- --ignored v04_`"]
    fn v04_ignored_the_200000_position_window_and_the_8_and_32_bar_windows_equal_the_model() {
        let base = ta();
        let divisions = set_of(&[5, 6]);
        // WI5b: 5,000 bars of 40 ticks, exactly 200,000 positions, built by the engine.
        // WS1: 8 and 32 bars, and the four 8-bar tiles equal the 32-bar window.
        let mut tiles = Vec::new();
        for (first, end) in [
            (0, 768_000),
            (768_000, 1_536_000),
            (1_536_000, 2_304_000),
            (2_304_000, 3_072_000),
        ] {
            let text = request_text(&base, "window", first, end, &divisions, None, false);
            let query = WindowQuery {
                first,
                end,
                divisions: divisions.clone(),
                nearest_assign: false,
                rounding: false,
            };
            assert!(assert_engine_agrees(
                "an 8-bar tile",
                "window",
                &text,
                v04::window_doc(&base, &query, v04::BRUTE_BUDGET)
            ));
            tiles.extend(engine_positions(&text));
        }
        let whole_text = request_text(&base, "window", 0, 3_072_000, &divisions, None, false);
        let query = WindowQuery {
            first: 0,
            end: 3_072_000,
            divisions: divisions.clone(),
            nearest_assign: false,
            rounding: false,
        };
        assert!(assert_engine_agrees(
            "32 bars",
            "window",
            &whole_text,
            v04::window_doc(&base, &query, v04::BRUTE_BUDGET)
        ));
        assert_eq!(
            tiles,
            engine_positions(&whole_text),
            "four 8-bar tiles are the 32-bar window"
        );
        assert_eq!(tiles.len(), 1_280);
        for nearest_assign in [false, true] {
            let word = Some(if nearest_assign {
                "nearest-frame"
            } else {
                "time"
            });
            let text = request_text(&base, "window", 0, 480_000_000, &divisions, word, false);
            let query = WindowQuery {
                first: 0,
                end: 480_000_000,
                divisions: divisions.clone(),
                nearest_assign,
                rounding: false,
            };
            assert!(assert_engine_agrees(
                "WI5b",
                "window",
                &text,
                v04::window_doc(&base, &query, v04::BRUTE_BUDGET)
            ));
        }
    }
}
