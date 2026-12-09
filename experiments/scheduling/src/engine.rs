//! The adapter to the shipped typed API (contract 0.7): build requests from the
//! caller's `Map`, call the entry points, convert the results.

use crate::model::{Event, Map};
use crate::oracle::Rat;
use timetravel_contract::{Assign, CountResult, Position, ResolveResult, WindowResult};
use timetravel_engine::api::{
    TypedChange, TypedCoordinate, TypedCountRequest, TypedFraction, TypedMeter,
    TypedResolveRequest, TypedTempo, TypedWindow, TypedWindowRequest, answer_count_typed,
    answer_resolve_typed, answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

pub const VERSION: &str = "0.7";

fn tempo(text: &str) -> TypedTempo {
    TypedTempo {
        value: text.to_string(),
        note: CountedNote::Quarter,
        dotted: false,
    }
}

fn meter(num: u64, den: u64) -> TypedMeter {
    TypedMeter {
        numerator: num,
        denominator: den,
    }
}

/// The changes are part of every request: the engine keeps no timeline between
/// calls.
fn changes(map: &Map) -> Vec<TypedChange> {
    map.changes
        .iter()
        .map(|(bar, def)| TypedChange {
            bar: *bar,
            tempo: tempo(&def.tempo),
            meter: meter(def.num, def.den),
            beat_grouping: def.grouping.clone(),
        })
        .collect()
}

pub fn window_request(
    map: &Map,
    first: i128,
    end: i128,
    divisions: &[u64],
    assign: Assign,
) -> TypedWindowRequest {
    TypedWindowRequest {
        version: VERSION.to_string(),
        tempo: tempo(&map.top.tempo),
        meter: meter(map.top.num, map.top.den),
        beat_grouping: map.top.grouping.clone(),
        sample_rate: map.sample_rate,
        changes: changes(map),
        window: TypedWindow {
            first_frame: first,
            end_frame_exclusive: end,
        },
        divisions: divisions.to_vec(),
        assign,
        frame_rounding: FrameRounding::Off,
    }
}

pub fn count_request(
    map: &Map,
    first: i128,
    end: i128,
    divisions: &[u64],
    assign: Assign,
) -> TypedCountRequest {
    let w = window_request(map, first, end, divisions, assign);
    TypedCountRequest {
        version: w.version,
        tempo: w.tempo,
        meter: w.meter,
        beat_grouping: w.beat_grouping,
        sample_rate: w.sample_rate,
        changes: w.changes,
        window: w.window,
        divisions: w.divisions,
        assign: w.assign,
    }
}

pub fn window(
    map: &Map,
    first: i128,
    end: i128,
    divisions: &[u64],
    assign: Assign,
) -> Result<WindowResult, String> {
    answer_window_typed(&window_request(map, first, end, divisions, assign))
        .map_err(|e| format!("window [{first}, {end}) refused: {e:?}"))
}

pub fn count(
    map: &Map,
    first: i128,
    end: i128,
    divisions: &[u64],
    assign: Assign,
) -> Result<u128, String> {
    let result: CountResult =
        answer_count_typed(&count_request(map, first, end, divisions, assign))
            .map_err(|e| format!("count [{first}, {end}) refused: {e:?}"))?;
    result
        .count
        .parse()
        .map_err(|_| format!("count text {:?} is not a number", result.count))
}

/// The start of each listed bar (span 1, fraction 0), one `resolve` call.
pub fn resolve_bar_starts(map: &Map, bars: &[i64]) -> Result<ResolveResult, String> {
    let w = window_request(map, 0, 0, &[], Assign::Time);
    let request = TypedResolveRequest {
        version: w.version,
        tempo: w.tempo,
        meter: w.meter,
        beat_grouping: w.beat_grouping,
        sample_rate: w.sample_rate,
        changes: w.changes,
        points: bars
            .iter()
            .map(|bar| TypedCoordinate {
                bar: *bar,
                span: 1,
                fraction: TypedFraction {
                    numerator: 0,
                    denominator: 1,
                },
            })
            .collect(),
        divisions: Vec::new(),
        frame_rounding: FrameRounding::Off,
    };
    answer_resolve_typed(&request).map_err(|e| format!("resolve refused: {e:?}"))
}

/// One `resolve` call for arbitrary coordinates `(bar, span, fraction n/d)`.
pub fn resolve(map: &Map, points: &[(i64, u64, u128, u128)]) -> Result<Vec<Position>, String> {
    let w = window_request(map, 0, 0, &[], Assign::Time);
    let request = TypedResolveRequest {
        version: w.version,
        tempo: w.tempo,
        meter: w.meter,
        beat_grouping: w.beat_grouping,
        sample_rate: w.sample_rate,
        changes: w.changes,
        points: points
            .iter()
            .map(|(bar, span, n, d)| TypedCoordinate {
                bar: *bar,
                span: *span,
                fraction: TypedFraction {
                    numerator: *n,
                    denominator: *d,
                },
            })
            .collect(),
        divisions: Vec::new(),
        frame_rounding: FrameRounding::Off,
    };
    answer_resolve_typed(&request)
        .map(|r| r.points)
        .map_err(|e| format!("resolve refused: {e:?}"))
}

fn number(text: &str) -> Result<i128, String> {
    text.parse()
        .map_err(|_| format!("{text:?} is not a whole number"))
}

/// A result position as a plain tick, for comparison with the oracle. A position
/// whose coordinate fraction is not 0 is an error (the experiment asks only for
/// span starts).
pub fn event(position: &Position) -> Result<Event, String> {
    let c = &position.coordinate;
    if number(&c.fraction.numerator)? != 0 {
        return Err(format!(
            "unexpected non-zero coordinate fraction at bar {}",
            c.bar
        ));
    }
    Ok(Event {
        bar: c.bar,
        span: c.span,
        frame: number(&position.time.frame)?,
        rem: Rat::new(
            number(&position.time.remainder.numerator)?,
            number(&position.time.remainder.denominator)?,
        ),
    })
}

/// The whole frame of each position (the floor), for coordinates with a fraction.
pub fn frames(positions: &[Position]) -> Result<Vec<i128>, String> {
    positions.iter().map(|p| number(&p.time.frame)).collect()
}

pub fn events(positions: &[Position]) -> Result<Vec<Event>, String> {
    positions.iter().map(event).collect()
}
