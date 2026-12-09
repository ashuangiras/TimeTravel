//! The TimeTravel quickstart: one typed request through the Rust library.
//!
//! It asks for one bar of 4/4 at 120 quarter-note BPM and 48 kHz with every
//! beat split into fifths and sixths, prints the frame range and the first 1/6
//! and 1/5 ticks, then sends the tempo `abc` and prints the structured error.
//! It exits with a failure status if a value differs from the documented one.

use std::process::ExitCode;

use timetravel_contract::{ErrorCode, GridResult, Position};
use timetravel_engine::api::{TypedGridRequest, TypedMeter, TypedTempo, answer_typed};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

/// One bar of 4/4 (four one-beat groups) at `tempo` quarter-note BPM and
/// 48 kHz, from bar 1, with divisions 5 and 6. Every field must be given: the
/// request type has no default.
fn one_bar(tempo: &str) -> TypedGridRequest {
    TypedGridRequest {
        version: "0.1".to_owned(),
        tempo: TypedTempo {
            value: tempo.to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        changes: Vec::new(),
        start_bar: 1,
        bar_count: 1,
        divisions: vec![5, 6],
        frame_rounding: FrameRounding::Off,
    }
}

/// The first tick that `division` reaches after the start of a beat span.
/// Positions come in ascending order, and a span starts at the fraction 0/1.
fn first_tick(result: &GridResult, division: u64) -> Option<&Position> {
    result.positions.iter().find(|position| {
        position.divisions.contains(&division) && position.coordinate.fraction.numerator != "0"
    })
}

/// Reports a value that differs from the documented one on standard error.
fn check(what: &str, value: &str, documented: &str) -> bool {
    if value == documented {
        return true;
    }
    eprintln!("MISMATCH {what}: {value}, documented {documented}");
    false
}

fn main() -> ExitCode {
    let mut all_match = true;

    // A valid request: one result holding the range, the ruler and every tick.
    match answer_typed(&one_bar("120")) {
        Ok(result) => {
            let range = &result.range;
            println!(
                "range: frames {} to {} (end exclusive), {} frames",
                range.first_frame, range.end_frame_exclusive, range.frame_count
            );
            all_match &= check("first frame", &range.first_frame, "0");
            all_match &= check("end frame", &range.end_frame_exclusive, "96000");
            all_match &= check("frame count", &range.frame_count, "96000");
            for (division, documented_frame) in [(6, "4000"), (5, "4800")] {
                let Some(tick) = first_tick(&result, division) else {
                    eprintln!("MISMATCH: no tick of division {division}");
                    all_match = false;
                    continue;
                };
                let (time, seconds) = (&tick.time, &tick.elapsed_seconds);
                println!(
                    "first 1/{division} tick: frame {} + {}/{}, {}/{} s, divisions {:?}",
                    time.frame,
                    time.remainder.numerator,
                    time.remainder.denominator,
                    seconds.numerator,
                    seconds.denominator,
                    tick.divisions
                );
                all_match &= check("tick frame", &time.frame, documented_frame);
            }
        }
        Err(error) => {
            eprintln!("MISMATCH: refused with {}", error.code.as_str());
            all_match = false;
        }
    }

    // An invalid tempo: one structured error, a value to match on.
    match answer_typed(&one_bar("abc")) {
        Ok(_) => {
            eprintln!("MISMATCH: the tempo abc was accepted");
            all_match = false;
        }
        Err(error) => match error.code {
            ErrorCode::InvalidField => {
                let field = error.field.as_deref().unwrap_or("none");
                let rule = error.rule.as_deref().unwrap_or("none");
                println!(
                    "tempo abc refused: {}, field {field}, rule {rule}",
                    error.code.as_str()
                );
                println!("message: {}", error.message);
                all_match &= check("error field", field, "tempo.value");
                all_match &= check("error rule", rule, "tempo-text");
            }
            other => {
                eprintln!("MISMATCH: the tempo abc gave {}", other.as_str());
                all_match = false;
            }
        },
    }

    if all_match {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
