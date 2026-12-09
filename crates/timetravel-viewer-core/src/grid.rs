//! `DisplayedGrid` and the fixed `Row` set (BR7.5).
//!
//! A displayed grid is the last successful result with the request that
//! produced it. It reads the engine's exact decimal text once into exact
//! [`Ratio`] values (positions, ruler, range length, first-beat length) and
//! lists, for each of the five fixed rows, the ticks that reach it. The viewer
//! does no musical arithmetic: nothing here computes a tick, only reads one.

use std::collections::HashMap;
use std::fmt;

use timetravel_contract::{Fraction, GridRequest, GridResult, Position};

use crate::ratio::Ratio;

/// The divisions of the five fixed rows, in order (U1 has no Add or Remove).
pub const ROW_DIVISIONS: [u64; 5] = [2, 3, 4, 5, 6];

/// One row of the timeline: a division labelled as a fraction of a beat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The division the row shows.
    pub division: u64,
    /// The label, for example `1/5 beat`.
    pub label: String,
}

/// The five fixed rows, top to bottom.
#[must_use]
pub fn rows() -> Vec<Row> {
    ROW_DIVISIONS
        .iter()
        .map(|&division| Row {
            division,
            label: format!("1/{division} beat"),
        })
        .collect()
}

/// The result could not be read into the viewer's exact values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridReadError(pub String);

impl fmt::Display for GridReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A tick's identity: its musical coordinate (bar, beat span, fraction of the
/// span), which is unique within a result.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PositionKey {
    bar: u64,
    span: u64,
    fraction: Ratio,
}

impl PositionKey {
    /// A coordinate from the engine's own bar, beat span and fraction of the
    /// span (U5 tiles and tests name ticks by it; the viewer never converts a
    /// coordinate to a position).
    #[must_use]
    pub const fn new(bar: u64, span: u64, fraction: Ratio) -> Self {
        Self {
            bar,
            span,
            fraction,
        }
    }

    /// The bar number.
    #[must_use]
    pub const fn bar(&self) -> u64 {
        self.bar
    }

    /// The beat-span number within the bar.
    #[must_use]
    pub const fn span(&self) -> u64 {
        self.span
    }

    /// The exact fraction of the span.
    #[must_use]
    pub const fn fraction(&self) -> &Ratio {
        &self.fraction
    }
}

/// One tick, held once however many rows reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tick {
    position: Position,
    key: PositionKey,
    time: Ratio,
    elapsed_seconds: Ratio,
}

impl Tick {
    /// The tick's identity.
    #[must_use]
    pub const fn key(&self) -> &PositionKey {
        &self.key
    }

    /// The engine's position record, exactly as returned.
    #[must_use]
    pub const fn position(&self) -> &Position {
        &self.position
    }

    /// The exact point on the timeline in frames, `frame + remainder`.
    #[must_use]
    pub const fn time(&self) -> &Ratio {
        &self.time
    }

    /// The exact elapsed seconds from the origin.
    #[must_use]
    pub const fn elapsed_seconds(&self) -> &Ratio {
        &self.elapsed_seconds
    }

    /// Every displayed division that reaches the tick, ascending.
    #[must_use]
    pub fn divisions(&self) -> &[u64] {
        &self.position.divisions
    }

    /// Whether the given division reaches the tick.
    #[must_use]
    pub fn reaches(&self, division: u64) -> bool {
        self.position.divisions.contains(&division)
    }
}

/// One beat in the ruler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulerBeat {
    /// The beat-span number within the bar.
    pub span: u64,
    /// Where the beat starts.
    pub start: Ratio,
}

/// One bar in the ruler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulerBar {
    /// The bar number.
    pub bar: u64,
    /// Where the bar starts.
    pub start: Ratio,
    /// Where the bar ends.
    pub end: Ratio,
    /// The bar's beats.
    pub beats: Vec<RulerBeat>,
}

/// The last successful result, with the request that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayedGrid {
    request: GridRequest,
    origin: Ratio,
    range_length: Ratio,
    first_beat_length: Ratio,
    ruler: Vec<RulerBar>,
    ticks: Vec<Tick>,
    row_ticks: Vec<Vec<usize>>,
    by_key: HashMap<PositionKey, usize>,
}

fn read(numerator: &str, denominator: &str, what: &str) -> Result<Ratio, GridReadError> {
    Ratio::parse(numerator, denominator)
        .ok_or_else(|| GridReadError(format!("The result's {what} cannot be read.")))
}

/// A bar number of a result. The viewer sends 0.1 requests, whose bars start at
/// 1, so a bar before bar 1 is a result it cannot show.
fn read_bar(bar: i64) -> Result<u64, GridReadError> {
    u64::try_from(bar)
        .ok()
        .filter(|bar| *bar >= 1)
        .ok_or_else(|| GridReadError("The result names a bar before bar 1.".to_owned()))
}

pub(crate) fn read_fraction(fraction: &Fraction, what: &str) -> Result<Ratio, GridReadError> {
    read(&fraction.numerator, &fraction.denominator, what)
}

/// `frame + remainder` as one exact value.
fn read_point(frame: &str, remainder: &Fraction, what: &str) -> Result<Ratio, GridReadError> {
    read(frame, "1", what).and_then(|whole| {
        whole
            .checked_add(&read_fraction(remainder, what)?)
            .ok_or_else(|| GridReadError(format!("The result's {what} is too large.")))
    })
}

pub(crate) fn read_ruler(result: &GridResult) -> Result<Vec<RulerBar>, GridReadError> {
    result
        .bars
        .iter()
        .map(|bar| {
            let beats = bar
                .beat_spans
                .iter()
                .map(|beat| {
                    Ok(RulerBeat {
                        span: beat.span,
                        start: read_point(&beat.start.frame, &beat.start.remainder, "beat start")?,
                    })
                })
                .collect::<Result<Vec<_>, GridReadError>>()?;
            Ok(RulerBar {
                bar: read_bar(bar.bar)?,
                start: read_point(&bar.start.frame, &bar.start.remainder, "bar start")?,
                end: read_point(&bar.end.frame, &bar.end.remainder, "bar end")?,
                beats,
            })
        })
        .collect()
}

pub(crate) fn read_tick(position: &Position) -> Result<Tick, GridReadError> {
    let coordinate = &position.coordinate;
    Ok(Tick {
        key: PositionKey {
            bar: read_bar(coordinate.bar)?,
            span: coordinate.span,
            fraction: read_fraction(&coordinate.fraction, "tick fraction")?,
        },
        time: read_point(&position.time.frame, &position.time.remainder, "tick time")?,
        elapsed_seconds: read_fraction(&position.elapsed_seconds, "elapsed time")?,
        position: position.clone(),
    })
}

impl DisplayedGrid {
    /// Reads a result and the request that produced it.
    ///
    /// # Errors
    /// A [`GridReadError`] if any exact value in the result cannot be read, or
    /// the result has no first beat.
    pub fn new(result: GridResult, request: GridRequest) -> Result<Self, GridReadError> {
        let ruler = read_ruler(&result)?;
        let first_beat_length = result
            .bars
            .first()
            .and_then(|bar| bar.beat_spans.first())
            .ok_or_else(|| GridReadError("The result has no first beat.".to_owned()))
            .and_then(|beat| {
                let start = read_point(&beat.start.frame, &beat.start.remainder, "beat start")?;
                let end = read_point(&beat.end.frame, &beat.end.remainder, "beat end")?;
                end.checked_sub(&start)
                    .ok_or_else(|| GridReadError("The first beat is too large.".to_owned()))
            })?;
        let ticks = result
            .positions
            .iter()
            .map(read_tick)
            .collect::<Result<Vec<_>, _>>()?;
        let row_ticks = ROW_DIVISIONS
            .iter()
            .map(|&division| {
                ticks
                    .iter()
                    .enumerate()
                    .filter(|(_, tick)| tick.reaches(division))
                    .map(|(index, _)| index)
                    .collect()
            })
            .collect();
        let by_key = ticks
            .iter()
            .enumerate()
            .map(|(index, tick)| (tick.key.clone(), index))
            .collect();
        Ok(Self {
            request,
            origin: read(&result.range.first_frame, "1", "first frame")?,
            range_length: read(&result.range.frame_count, "1", "frame count")?,
            first_beat_length,
            ruler,
            ticks,
            row_ticks,
            by_key,
        })
    }

    /// The request that produced the grid.
    #[must_use]
    pub const fn request(&self) -> &GridRequest {
        &self.request
    }

    /// The range's first frame: the viewport's origin (BR7.6).
    #[must_use]
    pub const fn origin(&self) -> &Ratio {
        &self.origin
    }

    /// The whole range's length in frames.
    #[must_use]
    pub const fn range_length(&self) -> &Ratio {
        &self.range_length
    }

    /// The first beat's length in frames: the closest zoom.
    #[must_use]
    pub const fn first_beat_length(&self) -> &Ratio {
        &self.first_beat_length
    }

    /// The ruler's bars and beats.
    #[must_use]
    pub fn ruler(&self) -> &[RulerBar] {
        &self.ruler
    }

    /// Every tick, ascending.
    #[must_use]
    pub fn ticks(&self) -> &[Tick] {
        &self.ticks
    }

    /// The indexes (into [`Self::ticks`]) of the ticks a row reaches, ascending.
    /// `row` is the position in [`ROW_DIVISIONS`]; out of range gives none.
    #[must_use]
    pub fn row_ticks(&self, row: usize) -> &[usize] {
        self.row_ticks.get(row).map_or(&[], Vec::as_slice)
    }

    /// The index of the tick with the given identity.
    #[must_use]
    pub fn find(&self, key: &PositionKey) -> Option<usize> {
        self.by_key.get(key).copied()
    }
}
