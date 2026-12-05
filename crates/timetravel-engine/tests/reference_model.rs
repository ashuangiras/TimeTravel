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

    /// The exact tempo: the digits over ten to the number of decimal digits.
    fn tempo_value(text: &str) -> BigRational {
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
                bar,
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
                    bar,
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
            start_bar: request.start_bar,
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
        start_bar: request.start_bar,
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
    bar: u64,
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

    fn numbers(values: &[u64]) -> String {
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

    fn timeline_fields(request: &RefRequest) -> String {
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

    fn rounding(request: &RefRequest) -> &'static str {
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

    fn fraction_text(value: &BigRational) -> String {
        format!(
            "{{\"numerator\":\"{}\",\"denominator\":\"{}\"}}",
            value.numer(),
            value.denom()
        )
    }

    /// `{"frame":"...","remainder":{...}}` for a time in frames.
    fn position_text(time: &BigRational) -> String {
        let floor = time.floor();
        format!(
            "{{\"frame\":\"{}\",\"remainder\":{}}}",
            floor.to_integer(),
            fraction_text(&(time - &floor))
        )
    }

    /// The whole frames a time sits between: one when it is on a frame, else
    /// the frame before and the frame after.
    fn frames_text(time: &BigRational) -> String {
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
    fn nearest_text(request: &RefRequest, time: &BigRational) -> String {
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
    fn unavailable_spans(timeline: &Timeline, divisions: &BTreeSet<u64>) -> Vec<String> {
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
    fn list(key: &str, lines: &[String], last: bool) -> String {
        let comma = if last { "" } else { "," };
        if lines.is_empty() {
            return format!("    \"{key}\": []{comma}\n");
        }
        let entries: Vec<String> = lines.iter().map(|line| format!("      {line}")).collect();
        format!("    \"{key}\": [\n{}\n    ]{comma}\n", entries.join(",\n"))
    }

    /// A recorded example: the C4 shape, with the request compact on one line.
    fn example_file(name: &str, description: &str, request: &str, expected: &str) -> String {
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

    fn timeline_a() -> RefRequest {
        cases::base()
    }

    fn timeline_b() -> RefRequest {
        RefRequest {
            tempo_text: "128".to_owned(),
            sample_rate: 44_100,
            ..cases::base()
        }
    }

    fn timeline_c() -> RefRequest {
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

    fn timeline_e() -> RefRequest {
        RefRequest {
            numerator: 7,
            denominator: 8,
            grouping: vec![2, 2, 3],
            ..timeline_b()
        }
    }

    fn timeline_x() -> RefRequest {
        RefRequest {
            tempo_text: "0.000001".to_owned(),
            sample_rate: 1_000_000,
            ..cases::base()
        }
    }

    fn nearest(request: RefRequest) -> RefRequest {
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
