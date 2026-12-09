//! The typed entries of the five contract 0.4 operations, for the cross-surface
//! tests (contract 0.4, plan Step 8).
//!
//! `agreement.rs` answers every request through the dispatcher that the real
//! program and the bridge run (the decoded path). Rust callers can also skip the
//! text and call the typed entry of an operation (`answer_window_typed` and its
//! four siblings), so the agreement test asks that path too and requires the
//! same answer. This module builds the typed request from the decoded request of
//! the same text, field for field and with no default of its own beyond the two
//! the contract names (the anchor is the origin, `count` is 3).
//!
//! The typed request holds bounded Rust integers. A request the decoder refuses
//! never reaches it, and a decoded request with a value too large for those
//! integers (a count of 10^30, say) cannot be written as a typed request at all:
//! [`answer_through_the_typed_entry`] returns `None` for it, which is the typed
//! API's own limit and not a disagreement.
//!
//! The engine's `tests/fixtures.rs` holds the same conversion for its own
//! fixture checks; a test crate cannot import another's test file, so this is a
//! second copy, kept small and unchanged in meaning.

use timetravel_contract::{
    Answer, AnyRequest, Assign, ContractError, CoordinateInput, CycleLengthInput, DurationUnit,
    FractionInput, InstantInput, Meter, SignedFractionInput, Tempo, TimelineChange, WholeNumber,
    decode_any_request,
};
use timetravel_engine::api::{
    TypedChange, TypedCoincidenceRequest, TypedCoordinate, TypedCountRequest, TypedCycleLength,
    TypedFraction, TypedInstant, TypedMeter, TypedPhaseRequest, TypedSignedFraction, TypedTempo,
    TypedUnphaseItem, TypedUnphaseRequest, TypedWindow, TypedWindowRequest,
    answer_coincidence_typed, answer_count_typed, answer_phase_typed, answer_unphase_typed,
    answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

fn typed_note(note: &str) -> Option<CountedNote> {
    Some(match note {
        "whole" => CountedNote::Whole,
        "half" => CountedNote::Half,
        "quarter" => CountedNote::Quarter,
        "eighth" => CountedNote::Eighth,
        "sixteenth" => CountedNote::Sixteenth,
        "thirty-second" => CountedNote::ThirtySecond,
        _ => return None,
    })
}

fn typed_tempo(tempo: &Tempo) -> Option<TypedTempo> {
    Some(TypedTempo {
        value: tempo.value.clone(),
        note: typed_note(&tempo.note)?,
        dotted: tempo.dotted,
    })
}

fn typed_meter(meter: &Meter) -> Option<TypedMeter> {
    Some(TypedMeter {
        numerator: meter.numerator.to_u64()?,
        denominator: meter.denominator.to_u64()?,
    })
}

fn numbers(values: &[WholeNumber]) -> Option<Vec<u64>> {
    values.iter().map(WholeNumber::to_u64).collect()
}

fn typed_changes(changes: &[TimelineChange]) -> Option<Vec<TypedChange>> {
    changes
        .iter()
        .map(|change| {
            Some(TypedChange {
                bar: i64::try_from(change.bar.to_u64()?).ok()?,
                tempo: typed_tempo(&change.tempo)?,
                meter: typed_meter(&change.meter)?,
                beat_grouping: numbers(&change.beat_grouping)?,
            })
        })
        .collect()
}

fn typed_fraction(fraction: &FractionInput) -> Option<TypedFraction> {
    Some(TypedFraction {
        numerator: fraction.numerator.as_str().parse().ok()?,
        denominator: fraction.denominator.as_str().parse().ok()?,
    })
}

fn typed_signed_fraction(fraction: &SignedFractionInput) -> Option<TypedSignedFraction> {
    Some(TypedSignedFraction {
        numerator: fraction.numerator.to_string().parse().ok()?,
        denominator: fraction.denominator.as_str().parse().ok()?,
    })
}

fn typed_coordinate(coordinate: &CoordinateInput) -> Option<TypedCoordinate> {
    Some(TypedCoordinate {
        bar: i64::try_from(coordinate.bar.to_i128()?).ok()?,
        span: coordinate.span.to_u64()?,
        fraction: typed_fraction(&coordinate.fraction)?,
    })
}

fn typed_instant(instant: &InstantInput) -> Option<TypedInstant> {
    Some(match instant {
        InstantInput::Coordinate(coordinate) => {
            TypedInstant::Coordinate(typed_coordinate(coordinate)?)
        }
        InstantInput::Frame { frame, remainder } => TypedInstant::Frame {
            frame: frame.to_string().parse().ok()?,
            remainder: match remainder {
                Some(fraction) => Some(typed_fraction(fraction)?),
                None => None,
            },
        },
        InstantInput::Seconds(seconds) => TypedInstant::Seconds(typed_signed_fraction(seconds)?),
    })
}

fn typed_instants(instants: &[InstantInput]) -> Option<Vec<TypedInstant>> {
    instants.iter().map(typed_instant).collect()
}

/// The default anchor: the origin, bar 1, beat 1.
fn typed_anchor(anchor: Option<&InstantInput>) -> Option<TypedInstant> {
    match anchor {
        Some(instant) => typed_instant(instant),
        None => Some(TypedInstant::Coordinate(TypedCoordinate {
            bar: 1,
            span: 1,
            fraction: TypedFraction {
                numerator: 0,
                denominator: 1,
            },
        })),
    }
}

fn typed_cycle(cycle: &CycleLengthInput) -> Option<TypedCycleLength> {
    Some(TypedCycleLength {
        amount: typed_fraction(&cycle.amount)?,
        unit: DurationUnit::from_name(&cycle.unit)?,
    })
}

fn typed_rounding(word: Option<&str>) -> Option<FrameRounding> {
    match word {
        None => Some(FrameRounding::Off),
        Some("nearest") => Some(FrameRounding::Nearest),
        Some(_) => None,
    }
}

fn typed_assign(word: Option<&str>) -> Option<Assign> {
    match word {
        None => Some(Assign::Time),
        Some(word) => Assign::from_name(word),
    }
}

fn typed_window(first: &str, end: &str) -> Option<TypedWindow> {
    Some(TypedWindow {
        first_frame: first.parse().ok()?,
        end_frame_exclusive: end.parse().ok()?,
    })
}

/// Whether the text decodes to a request of one of the five 0.4 operations (the
/// only ones this module converts).
pub fn is_0_4_operation_request(text: &str) -> bool {
    matches!(
        decode_any_request(text.as_bytes()),
        Ok(AnyRequest::Window(_)
            | AnyRequest::Count(_)
            | AnyRequest::Phase(_)
            | AnyRequest::Unphase(_)
            | AnyRequest::Coincidence(_))
    )
}

/// The request decoded, converted to the typed request of its operation and
/// answered by that operation's typed entry. `None` when the text does not
/// decode to a 0.4 operation (see [`is_0_4_operation_request`]) or a value does
/// not fit the typed request's bounded integers.
pub fn answer_through_the_typed_entry(request: &str) -> Option<Result<Answer, ContractError>> {
    let decoded = decode_any_request(request.as_bytes()).ok()?;
    Some(match &decoded {
        AnyRequest::Window(window) => answer_window_typed(&TypedWindowRequest {
            version: window.version.as_str().to_owned(),
            changes: typed_changes(&window.changes)?,
            tempo: typed_tempo(&window.tempo)?,
            meter: typed_meter(&window.meter)?,
            beat_grouping: numbers(&window.beat_grouping)?,
            sample_rate: window.sample_rate.to_u64()?,
            window: typed_window(
                &window.window.first_frame.to_string(),
                &window.window.end_frame_exclusive.to_string(),
            )?,
            divisions: numbers(&window.divisions)?,
            assign: typed_assign(window.assign.as_deref())?,
            frame_rounding: typed_rounding(window.frame_rounding.as_deref())?,
        })
        .map(Answer::Window),
        AnyRequest::Count(count) => answer_count_typed(&TypedCountRequest {
            version: count.version.as_str().to_owned(),
            changes: typed_changes(&count.changes)?,
            tempo: typed_tempo(&count.tempo)?,
            meter: typed_meter(&count.meter)?,
            beat_grouping: numbers(&count.beat_grouping)?,
            sample_rate: count.sample_rate.to_u64()?,
            window: typed_window(
                &count.window.first_frame.to_string(),
                &count.window.end_frame_exclusive.to_string(),
            )?,
            divisions: numbers(&count.divisions)?,
            assign: typed_assign(count.assign.as_deref())?,
        })
        .map(Answer::Count),
        AnyRequest::Phase(phase) => answer_phase_typed(&TypedPhaseRequest {
            version: phase.version.as_str().to_owned(),
            changes: typed_changes(&phase.changes)?,
            tempo: typed_tempo(&phase.tempo)?,
            meter: typed_meter(&phase.meter)?,
            beat_grouping: numbers(&phase.beat_grouping)?,
            sample_rate: phase.sample_rate.to_u64()?,
            cycle_length: typed_cycle(&phase.cycle_length)?,
            anchor: typed_anchor(phase.anchor.as_ref())?,
            points: typed_instants(&phase.points)?,
        })
        .map(Answer::Phase),
        AnyRequest::Unphase(unphase) => {
            let items: Option<Vec<TypedUnphaseItem>> = unphase
                .items
                .iter()
                .map(|item| {
                    Some(TypedUnphaseItem {
                        cycle: item.cycle.to_string().parse().ok()?,
                        phase: typed_fraction(&item.phase)?,
                    })
                })
                .collect();
            answer_unphase_typed(&TypedUnphaseRequest {
                version: unphase.version.as_str().to_owned(),
                changes: typed_changes(&unphase.changes)?,
                tempo: typed_tempo(&unphase.tempo)?,
                meter: typed_meter(&unphase.meter)?,
                beat_grouping: numbers(&unphase.beat_grouping)?,
                sample_rate: unphase.sample_rate.to_u64()?,
                cycle_length: typed_cycle(&unphase.cycle_length)?,
                anchor: typed_anchor(unphase.anchor.as_ref())?,
                items: items?,
                divisions: numbers(&unphase.divisions)?,
                frame_rounding: typed_rounding(unphase.frame_rounding.as_deref())?,
            })
            .map(Answer::Unphase)
        }
        AnyRequest::Coincidence(coincidence) => {
            let cycle_lengths: Option<Vec<TypedCycleLength>> =
                coincidence.cycle_lengths.iter().map(typed_cycle).collect();
            answer_coincidence_typed(&TypedCoincidenceRequest {
                version: coincidence.version.as_str().to_owned(),
                changes: typed_changes(&coincidence.changes)?,
                tempo: typed_tempo(&coincidence.tempo)?,
                meter: typed_meter(&coincidence.meter)?,
                beat_grouping: numbers(&coincidence.beat_grouping)?,
                sample_rate: coincidence.sample_rate.to_u64()?,
                cycle_lengths: cycle_lengths?,
                anchor: typed_anchor(coincidence.anchor.as_ref())?,
                count: match &coincidence.count {
                    Some(count) => count.to_u64()?,
                    None => 3,
                },
                divisions: numbers(&coincidence.divisions)?,
                frame_rounding: typed_rounding(coincidence.frame_rounding.as_deref())?,
            })
            .map(Answer::Coincidence)
        }
        _ => return None,
    })
}
