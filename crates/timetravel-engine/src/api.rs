//! `EngineApi`: the one entry point that takes a request, typed or decoded, and
//! returns one result or one error through the same checks (BR5.1).
//!
//! It is the only place that knows both the contract's vocabulary and the
//! engine's (ADR-002): it checks the version (typed requests), applies the two
//! narrow U1 limits (step 5b), recognizes the two supported cases **before any
//! timeline arithmetic** (BR2.1), runs the engine, and translates the answer
//! into the contract's result with every exact number as decimal text (BR4.6).
//! A decoded request arrives after the shared decoder; a typed request starts
//! at the version check, so both reach the same checks in the same order.

use timetravel_contract::{
    self as wire, ContractError, GridRequest, GridResult, decode_request, limits,
};

use crate::exact::{ExactError, ExactFraction, FramePosition};
use crate::generator::{Division, FrameRounding, Grid, generate};
use crate::range::{BarRange, resolve};
use crate::timeline::{CountedNote, Timeline, TimelineError};

/// One of the two requests U1 answers (BR2.1). It exists only in the first
/// slice; U2 removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportedCase {
    bar_count: u64,
    divisions: Vec<u64>,
    nearest_frames: bool,
}

impl SupportedCase {
    /// The number of bars: 1 or 2.
    #[must_use]
    pub const fn bar_count(&self) -> u64 {
        self.bar_count
    }

    /// The set of divisions, ascending and without repeats: `[5, 6]` or
    /// `[2, 3, 4, 5, 6]`.
    #[must_use]
    pub fn divisions(&self) -> &[u64] {
        &self.divisions
    }

    /// Whether the request asked for `frameRounding: "nearest"`.
    #[must_use]
    pub const fn nearest_frames(&self) -> bool {
        self.nearest_frames
    }
}

/// Answers a typed request.
///
/// # Errors
/// One [`ContractError`]: the first problem found, in the order version, the
/// two narrow limits, support, then the engine's own failures (BR1.7).
pub fn answer(request: &GridRequest) -> Result<GridResult, ContractError> {
    answer_with(request, |case| build_result(request, case))
}

/// Answers an encoded request: the shared decoder, then the same path as
/// [`answer`].
///
/// # Errors
/// One [`ContractError`]: a decoder error or any error of [`answer`].
pub fn answer_encoded(input: &[u8]) -> Result<GridResult, ContractError> {
    answer(&decode_request(input)?)
}

/// The checks of [`answer`] with the engine step supplied by the caller.
///
/// `build` runs only for a request that passed the version, the narrow limits
/// and support. This is the test seam for mapping a boundary error from the
/// exact layer to `unrepresentable-value` without a request that could cause it.
///
/// # Errors
/// As [`answer`]; an [`ExactError`] from `build` is mapped by
/// [`map_exact_error`].
pub fn answer_with<F>(request: &GridRequest, build: F) -> Result<GridResult, ContractError>
where
    F: FnOnce(&SupportedCase) -> Result<GridResult, ExactError>,
{
    if !request.version.is_supported() {
        return Err(ContractError::unsupported_version(request.version.as_str()));
    }
    check_narrow_limits(request)?;
    let case = recognize(request).ok_or_else(ContractError::not_yet_supported)?;
    build(&case).map_err(map_exact_error)
}

/// Maps a failure of the exact layer to the contract's error: a result beyond
/// `2^127 - 1` is `unrepresentable-value` (BR2.3); any other arithmetic fault
/// cannot be caused by a request and is an `internal-failure`.
#[must_use]
pub fn map_exact_error(error: ExactError) -> ContractError {
    match error {
        ExactError::Overflow => ContractError::unrepresentable_value(),
        ExactError::DivisionByZero | ExactError::Negative => ContractError::engine_failure(),
    }
}

// ---------------------------------------------------------------------------
// Step 5b: the two narrow limits (BR1.6)
// ---------------------------------------------------------------------------

/// Splits tempo text of the form digits with an optional decimal point and
/// digits into its whole and decimal digits, as supplied. Any other text is not
/// counted and gives `None`.
fn tempo_digits(text: &str) -> Option<(&str, &str)> {
    let all_digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    match text.split_once('.') {
        Some((whole, decimals)) if all_digits(whole) && all_digits(decimals) => {
            Some((whole, decimals))
        }
        None if all_digits(text) => Some((text, "")),
        _ => None,
    }
}

fn check_narrow_limits(request: &GridRequest) -> Result<(), ContractError> {
    if let Some((whole, decimals)) = tempo_digits(&request.tempo.value) {
        if whole.len() > limits::TEMPO_WHOLE_DIGITS {
            return Err(ContractError::tempo_whole_digits());
        }
        if decimals.len() > limits::TEMPO_DECIMAL_DIGITS {
            return Err(ContractError::tempo_decimal_digits());
        }
    }
    if request.divisions.len() > limits::DIVISIONS_PER_REQUEST {
        return Err(ContractError::divisions_per_request());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Support (BR2.1): decided before any timeline arithmetic
// ---------------------------------------------------------------------------

/// Whether the tempo text reads as exactly 120: `120`, `120.0` and `0120` do.
fn tempo_is_120(text: &str) -> bool {
    tempo_digits(text).is_some_and(|(whole, decimals)| {
        whole.trim_start_matches('0') == "120" && decimals.bytes().all(|b| b == b'0')
    })
}

fn values_of(numbers: &[wire::WholeNumber]) -> Option<Vec<u64>> {
    numbers.iter().map(wire::WholeNumber::to_u64).collect()
}

fn recognize(request: &GridRequest) -> Option<SupportedCase> {
    let nearest_frames = match request.frame_rounding.as_deref() {
        None => false,
        Some("nearest") => true,
        Some(_) => return None,
    };
    let reference_settings = tempo_is_120(&request.tempo.value)
        && request.tempo.note == "quarter"
        && !request.tempo.dotted
        && request.meter.numerator.to_u64() == Some(4)
        && request.meter.denominator.to_u64() == Some(4)
        && values_of(&request.beat_grouping)? == [1, 1, 1, 1]
        && request.sample_rate.to_u64() == Some(48_000)
        && request.start_bar.to_u64() == Some(1);
    if !reference_settings {
        return None;
    }
    let bar_count = request.bar_count.to_u64()?;
    let mut divisions = values_of(&request.divisions)?;
    divisions.sort_unstable();
    divisions.dedup();
    match (bar_count, divisions.as_slice()) {
        (1, [5, 6]) | (2, [2, 3, 4, 5, 6]) => Some(SupportedCase {
            bar_count,
            divisions,
            nearest_frames,
        }),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The engine step: request -> timeline -> range -> grid -> result
// ---------------------------------------------------------------------------

/// A failure that no recognized request can cause: it is reported as an
/// arithmetic fault and mapped to `internal-failure`.
const FAULT: ExactError = ExactError::DivisionByZero;

fn tempo_fraction(text: &str) -> Result<ExactFraction, ExactError> {
    let (whole, decimals) = tempo_digits(text).ok_or(FAULT)?;
    let digits = format!("{whole}{decimals}");
    let numerator: i128 = digits.parse().map_err(|_| ExactError::Overflow)?;
    let denominator = 10_i128
        .checked_pow(u32::try_from(decimals.len()).map_err(|_| ExactError::Overflow)?)
        .ok_or(ExactError::Overflow)?;
    ExactFraction::new(numerator, denominator)
}

fn note_from_name(name: &str) -> Option<CountedNote> {
    match name {
        "whole" => Some(CountedNote::Whole),
        "half" => Some(CountedNote::Half),
        "quarter" => Some(CountedNote::Quarter),
        "eighth" => Some(CountedNote::Eighth),
        "sixteenth" => Some(CountedNote::Sixteenth),
        "thirty-second" => Some(CountedNote::ThirtySecond),
        _ => None,
    }
}

fn timeline_from(request: &GridRequest) -> Result<Timeline, ExactError> {
    let small = |number: &wire::WholeNumber| {
        number
            .to_u64()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(FAULT)
    };
    let grouping = request
        .beat_grouping
        .iter()
        .map(small)
        .collect::<Result<Vec<u32>, ExactError>>()?;
    Timeline::new(
        tempo_fraction(&request.tempo.value)?,
        note_from_name(&request.tempo.note).ok_or(FAULT)?,
        request.tempo.dotted,
        small(&request.meter.numerator)?,
        small(&request.meter.denominator)?,
        &grouping,
        request.sample_rate.to_u64().ok_or(FAULT)?,
    )
    .map_err(|error| match error {
        TimelineError::Exact(exact) => exact,
        _ => FAULT,
    })
}

fn build_result(request: &GridRequest, case: &SupportedCase) -> Result<GridResult, ExactError> {
    let timeline = timeline_from(request)?;
    let start_bar = request.start_bar.to_u64().ok_or(FAULT)?;
    let range = resolve(&timeline, start_bar, case.bar_count()).map_err(|error| match error {
        crate::range::RangeError::Exact(exact) => exact,
        crate::range::RangeError::ZeroBar => FAULT,
    })?;
    let divisions = case
        .divisions()
        .iter()
        .map(|number| Division::new(*number).ok_or(FAULT))
        .collect::<Result<Vec<Division>, ExactError>>()?;
    let rounding = if case.nearest_frames() {
        FrameRounding::Nearest
    } else {
        FrameRounding::Off
    };
    let grid = generate(&timeline, &range, &divisions, rounding)?;
    translate(request, &range, &grid, case.nearest_frames())
}

// ---------------------------------------------------------------------------
// Translation to the contract's result (BR4.6)
// ---------------------------------------------------------------------------

fn fraction_text(value: ExactFraction) -> wire::Fraction {
    wire::Fraction {
        numerator: value.numerator().to_string(),
        denominator: value.denominator().to_string(),
    }
}

fn frame_text(position: &FramePosition) -> wire::FramePosition {
    wire::FramePosition {
        frame: position.frame().to_string(),
        remainder: fraction_text(position.remainder()),
    }
}

fn boundary(position: &FramePosition, nearest: bool) -> Result<wire::BoundaryPoint, ExactError> {
    Ok(wire::BoundaryPoint {
        frame: position.frame().to_string(),
        remainder: fraction_text(position.remainder()),
        nearest_frame: if nearest {
            Some(position.nearest_frame()?.to_string())
        } else {
            None
        },
    })
}

fn bar_text(bar: &crate::range::Bar, nearest: bool) -> Result<wire::Bar, ExactError> {
    let beat_spans = bar
        .beat_spans()
        .iter()
        .map(|span| {
            Ok(wire::BeatSpan {
                span: u64::from(span.span()),
                start: boundary(&span.start(), nearest)?,
                end: boundary(&span.end(), nearest)?,
            })
        })
        .collect::<Result<Vec<wire::BeatSpan>, ExactError>>()?;
    Ok(wire::Bar {
        bar: bar.bar(),
        start: boundary(&bar.start(), nearest)?,
        end: boundary(&bar.end(), nearest)?,
        beat_spans,
    })
}

fn translate(
    request: &GridRequest,
    range: &BarRange,
    grid: &Grid,
    nearest: bool,
) -> Result<GridResult, ExactError> {
    let bars = range
        .bars()
        .iter()
        .map(|bar| bar_text(bar, nearest))
        .collect::<Result<Vec<wire::Bar>, ExactError>>()?;
    let positions = grid
        .positions()
        .iter()
        .map(|position| wire::Position {
            coordinate: wire::MusicalCoordinate {
                bar: position.bar(),
                span: u64::from(position.span()),
                fraction: fraction_text(position.fraction()),
            },
            time: frame_text(&position.time()),
            elapsed_seconds: fraction_text(position.elapsed_seconds()),
            frames: position.frames().iter().map(ToString::to_string).collect(),
            nearest_frame: position.nearest_frame().map(|frame| frame.to_string()),
            divisions: position.divisions().to_vec(),
        })
        .collect();
    let unavailable_spans = grid
        .unavailable_spans()
        .iter()
        .map(|entry| wire::UnavailableSpan {
            division: entry.division(),
            span: u64::from(entry.span()),
            reason: "step-shorter-than-one-frame".to_owned(),
            frames_per_step: fraction_text(entry.frames_per_step()),
        })
        .collect();
    Ok(GridResult {
        version: request.version.as_str().to_owned(),
        range: wire::Range {
            start_bar: range.start_bar(),
            bar_count: range.bar_count(),
            first_frame: range.first_frame().to_string(),
            end_frame_exclusive: range.end_frame_exclusive().to_string(),
            frame_count: range.frame_count().to_string(),
        },
        bars,
        positions,
        unavailable_spans,
    })
}
