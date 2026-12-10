//! **Internal**: not part of the consumer API; it may change without notice.
//!
//! The fixture formats of contract section C4: grid fixtures (`RecordedExample`),
//! raw-input cases (`RawInputCase`) and, from contract 0.2, operation examples
//! (`RecordedExample` for `grid`, `resolve` and `reexpress`, and from 0.3 for
//! `locate` and `offset`) and inverse cases (`InverseCase`).
//!
//! U1 records its own fixtures in these formats and U2 reuses them. The shapes
//! are strict, as the schema says (`additionalProperties: false`). A grid
//! fixture and an operation example keep their request exactly as written, so a
//! check can send it unchanged; the expected outcome is typed.

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::encode::string_literal;
use crate::error::ContractError;
use crate::number::WholeNumber;
use crate::request::{ExactText, Meter, Tempo};
use crate::result::{Answer, AnswerOutcome, Fraction, FramePosition, MusicalCoordinate, Outcome};

/// Why a fixture file could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureError(pub String);

/// A grid fixture: one request and its expected outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridFixture {
    /// The stable, unique example name.
    pub name: String,
    /// What the example shows.
    pub description: String,
    /// The request document exactly as it would be sent.
    pub request: String,
    /// The expected result or error.
    pub expected: Outcome,
}

/// An operation example (contract 0.2): one request of any operation and its
/// expected result or error. The same shape as a [`GridFixture`], with the
/// expected outcome of any operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationExample {
    /// The stable, unique example name.
    pub name: String,
    /// What the example shows.
    pub description: String,
    /// The request document exactly as it would be sent.
    pub request: String,
    /// The expected result or error.
    pub expected: AnswerOutcome,
}

/// The timeline of an inverse case: the four fields every operation shares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InverseTimeline {
    /// The tempo.
    pub tempo: Tempo,
    /// The meter.
    pub meter: Meter,
    /// The beat grouping.
    pub beat_grouping: Vec<WholeNumber>,
    /// Frames a second.
    pub sample_rate: WholeNumber,
}

/// One coordinate and the time it names, on the case's timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InversePair {
    /// The coordinate, with its fraction in lowest terms.
    pub coordinate: MusicalCoordinate,
    /// The exact time of the coordinate.
    pub time: FramePosition,
    /// The exact elapsed seconds of the time.
    pub elapsed_seconds: Fraction,
}

/// An inverse case (contract 0.2): coordinate and time pairs on one timeline.
/// `resolve` is checked against them from 0.2 (each coordinate resolves to its
/// time and seconds), and `locate` from 0.3 reproduces them unchanged in the
/// other direction (each time, and each amount of elapsed seconds, locates to
/// its coordinate).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InverseCase {
    /// The stable, unique case name.
    pub name: String,
    /// What the case shows.
    pub description: String,
    /// The timeline all the pairs belong to.
    pub timeline: InverseTimeline,
    /// The pairs, at least one.
    pub pairs: Vec<InversePair>,
}

impl InverseCase {
    /// The timeline fields of a request document, written as a request writes
    /// them (`"tempo":{...},"meter":{...},"beatGrouping":[...],"sampleRate":N`).
    fn timeline_text(&self) -> String {
        let timeline = &self.timeline;
        let dotted = if timeline.tempo.dotted {
            r#","dotted":true"#
        } else {
            ""
        };
        let grouping = timeline
            .beat_grouping
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        format!(
            concat!(
                r#""tempo":{{"value":{value},"note":{note}{dotted}}},"#,
                r#""meter":{{"numerator":{numerator},"denominator":{denominator}}},"#,
                r#""beatGrouping":[{grouping}],"sampleRate":{rate}"#
            ),
            value = string_literal(&timeline.tempo.value),
            note = string_literal(&timeline.tempo.note),
            dotted = dotted,
            numerator = timeline.meter.numerator,
            denominator = timeline.meter.denominator,
            grouping = grouping,
            rate = timeline.sample_rate,
        )
    }

    /// The 0.2 `resolve` request document (compact JSON, with `"version":"0.2"`
    /// and `"operation":"resolve"`, the four timeline fields, no `divisions` and
    /// no `frameRounding`) whose `points` are the coordinates of the pairs at
    /// `pair_indexes`, in that order. An index past the last pair is ignored.
    #[must_use]
    pub fn resolve_request_text(&self, pair_indexes: &[usize]) -> String {
        let points = pair_indexes
            .iter()
            .filter_map(|index| self.pairs.get(*index))
            .map(|pair| {
                let coordinate = &pair.coordinate;
                format!(
                    r#"{{"bar":{},"span":{},"fraction":{{"numerator":{},"denominator":{}}}}}"#,
                    coordinate.bar,
                    coordinate.span,
                    string_literal(&coordinate.fraction.numerator),
                    string_literal(&coordinate.fraction.denominator),
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"version":"0.2","operation":"resolve",{},"points":[{points}]}}"#,
            self.timeline_text()
        )
    }

    /// The 0.3 `locate` request document (compact JSON, with `"version":"0.3"`
    /// and `"operation":"locate"`, the four timeline fields, no `divisions` and
    /// no `frameRounding`) whose `times` are the times of the pairs at
    /// `pair_indexes`, in that order: each pair's `time` as a frame and its
    /// remainder, or with `from_seconds` its `elapsedSeconds` as a `seconds`
    /// time. Locating each must give the pair's coordinate. An index past the
    /// last pair is ignored.
    #[must_use]
    pub fn locate_request_text(&self, pair_indexes: &[usize], from_seconds: bool) -> String {
        let fraction_text = |fraction: &Fraction| {
            format!(
                r#"{{"numerator":{},"denominator":{}}}"#,
                string_literal(&fraction.numerator),
                string_literal(&fraction.denominator),
            )
        };
        let times = pair_indexes
            .iter()
            .filter_map(|index| self.pairs.get(*index))
            .map(|pair| {
                if from_seconds {
                    format!(r#"{{"seconds":{}}}"#, fraction_text(&pair.elapsed_seconds))
                } else {
                    format!(
                        r#"{{"frame":{},"remainder":{}}}"#,
                        string_literal(&pair.time.frame),
                        fraction_text(&pair.time.remainder),
                    )
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"version":"0.3","operation":"locate",{},"times":[{times}]}}"#,
            self.timeline_text()
        )
    }
}

/// Raw input exactly as it arrives at the command line or the bridge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawInput {
    /// Raw JSON text.
    Text(String),
    /// Raw bytes, for input that is not valid UTF-8.
    Bytes(Vec<u8>),
}

impl RawInput {
    /// The input as the bytes a surface receives.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Text(text) => text.as_bytes().to_vec(),
            Self::Bytes(bytes) => bytes.clone(),
        }
    }
}

/// A raw-input case: a boundary test and its expected error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawInputCase {
    /// The stable, unique case name.
    pub name: String,
    /// What the case shows.
    pub description: String,
    /// The input.
    pub input: RawInput,
    /// The expected error.
    pub expected: ContractError,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GridFixtureWire {
    name: String,
    description: String,
    request: Box<RawValue>,
    expected: Outcome,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InputWire {
    text: Option<String>,
    #[serde(rename = "bytesHex")]
    bytes_hex: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawInputCaseWire {
    name: String,
    description: String,
    input: InputWire,
    expected: Outcome,
}

fn fail(message: impl Into<String>) -> FixtureError {
    FixtureError(message.into())
}

/// Reads a grid fixture file.
///
/// # Errors
/// A [`FixtureError`] when the text is not a fixture of the C4 shape.
pub fn parse_grid_fixture(text: &str) -> Result<GridFixture, FixtureError> {
    let wire: GridFixtureWire =
        serde_json::from_str(text).map_err(|error| fail(error.to_string()))?;
    let request = wire.request.get();
    if !request.starts_with('{') {
        return Err(fail("a grid fixture's request must be a JSON object"));
    }
    Ok(GridFixture {
        name: wire.name,
        description: wire.description,
        request: request.to_owned(),
        expected: wire.expected,
    })
}

/// Reads lowercase hexadecimal, two digits to a byte.
fn bytes_from_hex(hex: &str) -> Result<Vec<u8>, FixtureError> {
    let digits = hex
        .bytes()
        .map(|byte| match byte {
            b'0'..=b'9' => Ok(byte - b'0'),
            b'a'..=b'f' => Ok(byte - b'a' + 10),
            _ => Err(fail("bytesHex must be lowercase hexadecimal")),
        })
        .collect::<Result<Vec<u8>, FixtureError>>()?;
    if digits.len() % 2 != 0 {
        return Err(fail("bytesHex must have an even number of digits"));
    }
    Ok(digits
        .chunks_exact(2)
        .map(|pair| pair.iter().fold(0_u8, |acc, digit| (acc << 4) | digit))
        .collect())
}

/// Reads a raw-input case file.
///
/// # Errors
/// A [`FixtureError`] when the text is not a raw-input case of the C4 shape.
pub fn parse_raw_input_case(text: &str) -> Result<RawInputCase, FixtureError> {
    let wire: RawInputCaseWire =
        serde_json::from_str(text).map_err(|error| fail(error.to_string()))?;
    let input = match (wire.input.text, wire.input.bytes_hex) {
        (Some(text), None) => RawInput::Text(text),
        (None, Some(hex)) => RawInput::Bytes(bytes_from_hex(&hex)?),
        _ => return Err(fail("input must hold exactly one of text and bytesHex")),
    };
    let Outcome::Error(expected) = wire.expected else {
        return Err(fail("a raw-input case expects an error"));
    };
    Ok(RawInputCase {
        name: wire.name,
        description: wire.description,
        input,
        expected,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OperationExampleWire {
    name: String,
    description: String,
    request: Box<RawValue>,
    expected: AnswerOutcome,
}

/// Reads an operation example file (contract 0.2, from 0.3 the `locate` and
/// `offset` examples, and from 0.4 the `window`, `count`, `phase`, `unphase`
/// and `coincidence` examples).
///
/// # Errors
/// A [`FixtureError`] when the text is not an operation example of the C4
/// shape: an unknown or missing property, a request that is not a JSON object,
/// or an expected outcome that is not a result of one of the ten operations
/// or an error. A `locate` entry that has a `nearestTick` without a `residual`,
/// or a `residual` without a `nearestTick`, is refused too: the contract writes
/// them together or not at all. So is a 0.4 result whose cycle summary
/// (`cycleFrames`, `loopCycles`, `loopFrames`) is partial or inconsistent
/// (`loopCycles` is the denominator and `loopFrames` the numerator of
/// `cycleFrames`), whose `periodFrames` and `periodSeconds` are not together,
/// or that has a phase of 1 or more.
pub fn parse_operation_example(text: &str) -> Result<OperationExample, FixtureError> {
    let wire: OperationExampleWire =
        serde_json::from_str(text).map_err(|error| fail(error.to_string()))?;
    let request = wire.request.get();
    if !request.starts_with('{') {
        return Err(fail("an example's request must be a JSON object"));
    }
    let unpaired = match &wire.expected {
        AnswerOutcome::Answer(Answer::Locate(result)) => result
            .located
            .iter()
            .position(|entry| entry.nearest_tick.is_some() != entry.residual.is_some()),
        _ => None,
    };
    if let Some(index) = unpaired {
        return Err(fail(format!(
            "located[{index}] must have nearestTick and residual together or neither"
        )));
    }
    if let AnswerOutcome::Answer(answer) = &wire.expected {
        check_0_4_result(answer)?;
    }
    Ok(OperationExample {
        name: wire.name,
        description: wire.description,
        request: request.to_owned(),
        expected: wire.expected,
    })
}

/// The cycle summary of a `phase` or `unphase` result is written in full or not
/// at all, and `loopCycles` and `loopFrames` are the denominator and the
/// numerator of `cycleFrames`.
fn check_cycle_summary(
    frames: Option<&Fraction>,
    cycles: Option<&String>,
    loop_frames: Option<&String>,
) -> Result<(), FixtureError> {
    match (frames, cycles, loop_frames) {
        (None, None, None) => Ok(()),
        (Some(frames), Some(cycles), Some(loop_frames)) => {
            if *cycles != frames.denominator {
                return Err(fail("loopCycles must be the denominator of cycleFrames"));
            }
            if *loop_frames != frames.numerator {
                return Err(fail("loopFrames must be the numerator of cycleFrames"));
            }
            Ok(())
        }
        _ => Err(fail(
            "cycleFrames, loopCycles and loopFrames must come together or not at all",
        )),
    }
}

/// Whether a fraction of canonical decimal text is below 1.
fn is_below_one(fraction: &Fraction) -> bool {
    match (
        ExactText::parse(&fraction.numerator),
        ExactText::parse(&fraction.denominator),
    ) {
        (Some(numerator), Some(denominator)) => {
            (numerator.as_str().len(), numerator.as_str())
                < (denominator.as_str().len(), denominator.as_str())
        }
        _ => false,
    }
}

/// What the format promises of a 0.4 result that the types do not: the cycle
/// summary together or not at all, `periodFrames` and `periodSeconds` together,
/// and a phase of at least 0 and below 1.
fn check_0_4_result(answer: &Answer) -> Result<(), FixtureError> {
    match answer {
        Answer::Phase(result) => {
            check_cycle_summary(
                result.cycle_frames.as_ref(),
                result.loop_cycles.as_ref(),
                result.loop_frames.as_ref(),
            )?;
            match result
                .points
                .iter()
                .position(|point| !is_below_one(&point.phase))
            {
                Some(index) => Err(fail(format!("points[{index}] phase must be below 1"))),
                None => Ok(()),
            }
        }
        Answer::Unphase(result) => check_cycle_summary(
            result.cycle_frames.as_ref(),
            result.loop_cycles.as_ref(),
            result.loop_frames.as_ref(),
        ),
        Answer::Coincidence(result) => {
            if result.period_frames.is_some() == result.period_seconds.is_some() {
                Ok(())
            } else {
                Err(fail(
                    "periodFrames and periodSeconds must come together or not at all",
                ))
            }
        }
        Answer::Grid(_)
        | Answer::Resolve(_)
        | Answer::Reexpress(_)
        | Answer::Locate(_)
        | Answer::Offset(_)
        | Answer::Window(_)
        | Answer::Count(_)
        | Answer::Pulses(_)
        | Answer::PulseCount(_) => Ok(()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FractionWire {
    numerator: String,
    denominator: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TempoWire {
    value: String,
    note: String,
    #[serde(default)]
    dotted: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MeterWire {
    numerator: u64,
    denominator: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TimelineWire {
    tempo: TempoWire,
    meter: MeterWire,
    #[serde(rename = "beatGrouping")]
    beat_grouping: Vec<u64>,
    #[serde(rename = "sampleRate")]
    sample_rate: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CoordinateWire {
    bar: u64,
    span: u64,
    fraction: FractionWire,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TimeWire {
    frame: String,
    remainder: FractionWire,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PairWire {
    coordinate: CoordinateWire,
    time: TimeWire,
    #[serde(rename = "elapsedSeconds")]
    elapsed_seconds: FractionWire,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InverseCaseWire {
    name: String,
    description: String,
    timeline: TimelineWire,
    pairs: Vec<PairWire>,
}

/// An exact integer of a pair: canonical decimal text of at most `2^127 - 1`,
/// read as a number.
fn exact_value(text: &str, what: &str) -> Result<u128, FixtureError> {
    let exact = ExactText::parse(text)
        .filter(|exact| !exact.exceeds_bound())
        .ok_or_else(|| {
            fail(format!(
                "{what} must be canonical decimal text up to 2^127 - 1"
            ))
        })?;
    exact
        .as_str()
        .parse()
        .map_err(|_| fail(format!("{what} is not a number")))
}

fn greatest_common_divisor(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

/// A fraction of a pair: canonical, with a positive denominator and in lowest
/// terms (`0/1` for zero); with `below_one`, also below 1.
fn exact_fraction(
    wire: FractionWire,
    what: &str,
    below_one: bool,
) -> Result<Fraction, FixtureError> {
    let numerator = exact_value(&wire.numerator, &format!("{what} numerator"))?;
    let denominator = exact_value(&wire.denominator, &format!("{what} denominator"))?;
    if denominator == 0 {
        return Err(fail(format!("{what} has a zero denominator")));
    }
    if greatest_common_divisor(numerator, denominator) != 1 {
        return Err(fail(format!("{what} is not in lowest terms")));
    }
    if below_one && numerator >= denominator {
        return Err(fail(format!("{what} must be below 1")));
    }
    Ok(Fraction {
        numerator: wire.numerator,
        denominator: wire.denominator,
    })
}

fn inverse_pair(wire: PairWire, index: usize) -> Result<InversePair, FixtureError> {
    let label = format!("pair {index}");
    if wire.coordinate.bar == 0 || wire.coordinate.span == 0 {
        return Err(fail(format!("{label}: a bar and a span count from 1")));
    }
    exact_value(&wire.time.frame, &format!("{label} time frame"))?;
    let bar = i64::try_from(wire.coordinate.bar)
        .map_err(|_| fail(format!("{label}: the bar is too large")))?;
    Ok(InversePair {
        coordinate: MusicalCoordinate {
            bar,
            span: wire.coordinate.span,
            fraction: exact_fraction(
                wire.coordinate.fraction,
                &format!("{label} coordinate fraction"),
                true,
            )?,
        },
        time: FramePosition {
            frame: wire.time.frame,
            remainder: exact_fraction(
                wire.time.remainder,
                &format!("{label} time remainder"),
                true,
            )?,
        },
        elapsed_seconds: exact_fraction(
            wire.elapsed_seconds,
            &format!("{label} elapsed seconds"),
            false,
        )?,
    })
}

/// Reads an inverse case file (contract 0.2). The shape is strict, and the
/// parser checks what the format promises: every coordinate fraction and time
/// remainder is below 1, every fraction is canonical and in lowest terms with a
/// positive denominator, every frame is canonical decimal text, and a bar and a
/// span count from 1.
///
/// # Errors
/// A [`FixtureError`] when the text is not an inverse case of the C4 shape, or
/// has no pairs.
pub fn parse_inverse_case(text: &str) -> Result<InverseCase, FixtureError> {
    let wire: InverseCaseWire =
        serde_json::from_str(text).map_err(|error| fail(error.to_string()))?;
    if wire.pairs.is_empty() {
        return Err(fail("an inverse case needs at least one pair"));
    }
    let timeline = InverseTimeline {
        tempo: Tempo {
            value: wire.timeline.tempo.value,
            note: wire.timeline.tempo.note,
            dotted: wire.timeline.tempo.dotted,
        },
        meter: Meter {
            numerator: WholeNumber::from(wire.timeline.meter.numerator),
            denominator: WholeNumber::from(wire.timeline.meter.denominator),
        },
        beat_grouping: wire
            .timeline
            .beat_grouping
            .into_iter()
            .map(WholeNumber::from)
            .collect(),
        sample_rate: WholeNumber::from(wire.timeline.sample_rate),
    };
    let pairs = wire
        .pairs
        .into_iter()
        .enumerate()
        .map(|(index, pair)| inverse_pair(pair, index))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(InverseCase {
        name: wire.name,
        description: wire.description,
        timeline,
        pairs,
    })
}
