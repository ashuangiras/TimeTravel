//! The drawing plan: a pure list of shapes for a view (FD T1, T2, T7 to T11,
//! M1 to M4; PD5, PD7, PD8; LC34).
//!
//! The plan is a function of the exact state only. The page replays it onto the
//! canvas and decides nothing. Every `x` is in CSS pixels inside the track (the
//! page adds the label column). The cost is O(visible ticks), never O(loaded
//! ticks). Every row state is distinct in shape **and** in text (NFR6.2), and
//! all text is plain text.

use std::collections::BTreeSet;

use crate::estimate::OverBudgetKind;
use crate::grid::RulerBar;
use crate::layout::Layout;
use crate::message::texts;
use crate::planner::{Plan, RowSegment, RowState, is_eligible};
use crate::ratio::Ratio;
use crate::tiles::{TickRef, TileStore};
use crate::viewport::Viewport;

/// What keyboard focus rests on, as the drawing reads it (FD F1, F4): a tick, an
/// unavailable span of one bar, or a row's status. U6's `Navigation` supplies
/// it; it is a plain value both sides use, so neither imports the other.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FocusMark {
    /// A tick.
    Tick(TickRef),
    /// The unavailable span of a row in one bar's beat group.
    Span {
        /// The row's division.
        division: u64,
        /// The bar.
        bar: u64,
        /// The beat group, as the engine numbers it.
        group: u64,
    },
    /// A row's status (the row has no tick or span to focus at this zoom).
    Status {
        /// The row's division.
        division: u64,
    },
}

/// One shape of the plan.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// A bar mark on the ruler, labelled `Bar 2`.
    RulerBar {
        /// The pixel in the track.
        x: f64,
        /// The label.
        label: String,
    },
    /// A beat mark on the ruler; the label is a frame label only when 16 bars
    /// or fewer are in view.
    RulerBeat {
        /// The pixel in the track.
        x: f64,
        /// The label.
        label: String,
    },
    /// A frame label on the ruler: the exact frame of a bar or beat start,
    /// drawn only when 16 bars or fewer are in view and the label fits before
    /// the next mark (A6).
    RulerFrame {
        /// The pixel in the track (the mark it belongs to).
        x: f64,
        /// Whether it belongs to a beat mark (else a bar mark).
        beat: bool,
        /// The exact frame, grouped digits, with the exact remainder when the
        /// start is not a whole frame (`82,687 + 1/2`).
        label: String,
    },
    /// The note that beat labels are hidden (the beats are closer than 4 px).
    BeatLabelsHidden {
        /// The text.
        text: String,
    },
    /// The canvas part of a row's label (`1/5 beat`).
    RowLabel {
        /// The row's division.
        division: u64,
        /// The text.
        text: String,
    },
    /// One tick of a row.
    Tick {
        /// The row's division.
        division: u64,
        /// The pixel in the track.
        x: f64,
        /// The selected tick is drawn taller.
        tall: bool,
    },
    /// A density band: the row is not eligible ("zoom in to see ticks").
    DensityBand {
        /// The row's division.
        division: u64,
        /// The text.
        text: String,
    },
    /// A hatched, explained unavailable span of an eligible row, clipped to the
    /// track.
    Hatched {
        /// The row's division.
        division: u64,
        /// The beat group.
        group: u64,
        /// The left pixel.
        x0: f64,
        /// The right pixel.
        x1: f64,
        /// The explanation.
        text: String,
    },
    /// A dotted baseline with "Loading ticks ..." over bars not yet answered.
    Waiting {
        /// The row's division.
        division: u64,
        /// The left pixel.
        x0: f64,
        /// The right pixel.
        x1: f64,
        /// The text.
        text: String,
    },
    /// A dotted baseline with the load-failed text over the bars a failed
    /// request would have covered.
    LoadFailed {
        /// The row's division.
        division: u64,
        /// The left pixel.
        x0: f64,
        /// The right pixel.
        x1: f64,
        /// The text.
        text: String,
    },
    /// A baseline with a solid marker and the over-budget text.
    OverBudget {
        /// The row's division.
        division: u64,
        /// Which kind.
        kind: OverBudgetKind,
        /// The left pixel.
        x0: f64,
        /// The right pixel.
        x1: f64,
        /// The text.
        text: String,
    },
    /// The solid border drawn while the grid is a previous result.
    PreviousBorder,
    /// The "Previous result" label, at full strength.
    PreviousLabel {
        /// The text.
        text: String,
    },
    /// The strength the grid is drawn at: 75 for a previous result, else 100.
    GridStrength {
        /// Percent.
        percent: u8,
    },
    /// The scrollbar thumb under the rows.
    ScrollbarThumb {
        /// Where it starts.
        x: f64,
        /// How wide it is (at least 24 px).
        width: f64,
    },
    /// The focus bracket around the focused tick (supplied by U6).
    FocusBracket {
        /// The row's division.
        division: u64,
        /// The pixel in the track.
        x: f64,
    },
    /// The dashed focus bracket around the hatched area of the focused span:
    /// from `x0` to `x1`, clipped to the track.
    FocusSpanBracket {
        /// The row's division.
        division: u64,
        /// The left pixel.
        x0: f64,
        /// The right pixel.
        x1: f64,
    },
    /// The dashed focus bracket around a row's label cell, for a focused
    /// status: the status text is spoken and shown outside the canvas.
    FocusStatusBracket {
        /// The row's division.
        division: u64,
    },
    /// The selection marker; `[X]` when the tick is also focused.
    SelectionMarker {
        /// The row's division.
        division: u64,
        /// The pixel in the track.
        x: f64,
        /// Whether the selected tick is also focused.
        also_focused: bool,
    },
    /// The vertical guide line through the selected tick.
    GuideLine {
        /// The pixel in the track.
        x: f64,
    },
    /// The heading of the single-frame inset ("Single-frame zoom").
    InsetHeading {
        /// The text.
        text: String,
    },
    /// One mark per frame in view at the floor.
    FrameMark {
        /// The pixel in the track.
        x: f64,
        /// The whole frame.
        frame: i128,
        /// The label (grouped digits) when it is drawn.
        label: Option<String>,
        /// Whether a tick lies on this frame (always labelled).
        has_tick: bool,
    },
}

/// What the drawing reads.
#[derive(Debug, Clone, Copy)]
pub struct DrawingInput<'a> {
    /// The view.
    pub view: &'a Viewport,
    /// The loaded tiles.
    pub tiles: &'a TileStore,
    /// The planner's row states for the committed rows.
    pub plan: &'a Plan,
    /// The canvas geometry.
    pub layout: &'a Layout,
    /// Whether the displayed grid is a "Previous result".
    pub previous: bool,
    /// The focus supplied by U6 (never written here).
    pub focus: Option<&'a FocusMark>,
    /// The selected tick supplied by U6 (never written here).
    pub selection: Option<&'a TickRef>,
}

/// The plan for the state: shapes in drawing order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DrawingPlan {
    /// The shapes.
    pub shapes: Vec<Shape>,
}

/// Builds the drawing plan. A supplied tick that is out of the view or not
/// loaded draws nothing and changes no text (T9).
#[must_use]
pub fn drawing_plan(input: &DrawingInput<'_>) -> DrawingPlan {
    let mut shapes = vec![Shape::GridStrength {
        percent: if input.previous { 75 } else { 100 },
    }];
    if input.previous {
        shapes.push(Shape::PreviousBorder);
        shapes.push(Shape::PreviousLabel {
            text: texts::previous_result(),
        });
    }
    let scene = Scene::new(input);
    scene.ruler(&mut shapes);
    let mut frames_with_ticks = BTreeSet::new();
    for row in &input.plan.rows {
        shapes.push(Shape::RowLabel {
            division: row.division,
            text: format!("1/{} beat", row.division),
        });
        for segment in &row.segments {
            scene.segment(row.division, segment, &mut shapes, &mut frames_with_ticks);
        }
    }
    let bar = input.view.scrollbar();
    shapes.push(Shape::ScrollbarThumb {
        x: bar.thumb_start,
        width: bar.thumb_width,
    });
    scene.inset(&frames_with_ticks, &mut shapes);
    scene.supplied(&mut shapes);
    DrawingPlan { shapes }
}

/// The drawing's working values: the input and its derived view bounds.
struct Scene<'a> {
    input: &'a DrawingInput<'a>,
    /// The exact end of the visible span (`None` if it cannot be held).
    far: Option<Ratio>,
}

impl<'a> Scene<'a> {
    fn new(input: &'a DrawingInput<'a>) -> Self {
        Self {
            input,
            far: input.view.origin().checked_add(input.view.visible_span()),
        }
    }

    /// A time as a pixel of the track: the exact offset from the origin, then
    /// the one conversion (T8).
    fn px(&self, time: &Ratio) -> f64 {
        self.input.view.x(time, self.input.layout.track_width)
    }

    /// A pixel clipped into the track.
    fn clip(&self, x: f64) -> f64 {
        if x.is_nan() {
            return 0.0;
        }
        x.clamp(0.0, self.input.layout.track_width)
    }

    /// Whether a time is inside the view (half open).
    fn visible(&self, time: &Ratio) -> bool {
        self.input.view.contains(time)
    }

    /// The ruler: bar marks, and beat marks unless the beats are closer than 4
    /// px, when the ruler says the beat labels are hidden (T2).
    fn ruler(&self, shapes: &mut Vec<Shape>) {
        let (Some(far), view) = (&self.far, self.input.view) else {
            return;
        };
        let bars = self.input.tiles.ruler_bars(view.origin(), far);
        let beats_close = self.input.tiles.shortest_beat_span().is_some_and(|beat| {
            !is_eligible(
                self.input.layout.track_width as u32,
                &beat,
                1,
                view.visible_span(),
            )
        });
        if beats_close && !bars.is_empty() {
            shapes.push(Shape::BeatLabelsHidden {
                text: texts::beat_labels_hidden(),
            });
        }
        let frames_wanted = self.input.plan.ruler_wanted;
        let marks: Vec<&RulerBar> = bars;
        for (index, bar) in marks.iter().enumerate() {
            let next_bar = marks.get(index + 1).map_or(&bar.end, |next| &next.start);
            if self.visible(&bar.start) {
                let label = format!("Bar {}", bar.bar);
                let x = self.px(&bar.start);
                shapes.push(Shape::RulerBar {
                    x,
                    label: label.clone(),
                });
                self.frame_label(
                    &label,
                    &bar.start,
                    next_bar,
                    (x, false),
                    (frames_wanted, shapes),
                );
            }
            if beats_close {
                continue;
            }
            for (at, beat) in bar.beats.iter().enumerate() {
                if !self.visible(&beat.start) {
                    continue;
                }
                let label = beat.span.to_string();
                let x = self.px(&beat.start);
                shapes.push(Shape::RulerBeat {
                    x,
                    label: label.clone(),
                });
                let next = bar.beats.get(at + 1).map_or(next_bar, |next| &next.start);
                self.frame_label(
                    &label,
                    &beat.start,
                    next,
                    (x, true),
                    (frames_wanted, shapes),
                );
            }
        }
    }

    /// The exact frame label of a ruler mark when frames are wanted (16 bars or
    /// fewer in view) and the label fits before the next mark (A6).
    fn frame_label(
        &self,
        mark_label: &str,
        start: &Ratio,
        next: &Ratio,
        at: (f64, bool),
        out: (bool, &mut Vec<Shape>),
    ) {
        let (wanted, shapes) = out;
        if !wanted {
            return;
        }
        let label = exact_frame_label(start);
        let room = self.clip(self.px(next)) - at.0;
        let needed = (mark_label.chars().count() + label.chars().count()) as f64 * RULER_CHAR_PX
            + RULER_GAP_PX;
        if room >= needed {
            shapes.push(Shape::RulerFrame {
                x: at.0,
                beat: at.1,
                label,
            });
        }
    }

    /// The pixels `[x0, x1]` of a span of bars, clipped to the track. Without a
    /// loaded bar to measure from, the span is the whole track.
    fn bar_pixels(&self, first_bar: u64, last_bar: u64) -> (f64, f64) {
        let tiles = self.input.tiles;
        let bounds = tiles
            .bar_start(first_bar)
            .zip(tiles.bar_start(last_bar.saturating_add(1)));
        match bounds {
            Some((start, end)) => (self.clip(self.px(&start)), self.clip(self.px(&end))),
            None => (0.0, self.input.layout.track_width),
        }
    }

    /// The shapes of one row over one span of bars (T1).
    fn segment(
        &self,
        division: u64,
        segment: &RowSegment,
        shapes: &mut Vec<Shape>,
        frames_with_ticks: &mut BTreeSet<i128>,
    ) {
        let (x0, x1) = self.bar_pixels(segment.first_bar, segment.last_bar);
        match &segment.state {
            RowState::Ticks => self.ticks(division, segment, shapes, frames_with_ticks),
            RowState::Dense => shapes.push(Shape::DensityBand {
                division,
                text: texts::dense(),
            }),
            RowState::Waiting => shapes.push(Shape::Waiting {
                division,
                x0,
                x1,
                text: texts::waiting(),
            }),
            RowState::LoadFailed => shapes.push(Shape::LoadFailed {
                division,
                x0,
                x1,
                text: texts::load_failed(),
            }),
            RowState::OverBudget { kind, text } => shapes.push(Shape::OverBudget {
                division,
                kind: *kind,
                x0,
                x1,
                text: text.clone(),
            }),
        }
    }

    /// The hatched spans and the ticks of a row that shows ticks, within the
    /// view and the segment's bars.
    fn ticks(
        &self,
        division: u64,
        segment: &RowSegment,
        shapes: &mut Vec<Shape>,
        frames_with_ticks: &mut BTreeSet<i128>,
    ) {
        let Some(far) = &self.far else {
            return;
        };
        let (view, tiles) = (self.input.view, self.input.tiles);
        let in_segment = |bar: u64| segment.first_bar <= bar && bar <= segment.last_bar;
        for span in tiles
            .unavailable_spans(division, view.origin(), far)
            .into_iter()
            .filter(|span| in_segment(span.bar))
        {
            shapes.push(Shape::Hatched {
                division,
                group: span.group,
                x0: self.clip(self.px(&span.start)),
                x1: self.clip(self.px(&span.end)),
                text: texts::unavailable(division, &span.frames_per_step),
            });
        }
        for tick in tiles
            .visible_ticks(division, view.origin(), far)
            .into_iter()
            .filter(|tick| in_segment(tick.key().bar()))
        {
            if tick.time().denom() == 1 {
                frames_with_ticks.insert(tick.time().numer());
            }
            shapes.push(Shape::Tick {
                division,
                x: self.px(tick.time()),
                tall: self.input.selection.is_some_and(|selected| {
                    u64::from(selected.division) == division && selected.coordinate == *tick.key()
                }),
            });
        }
    }

    /// The single-frame inset at the floor (T7): one mark for every whole frame
    /// in view, labelled on every mark when the label fits, otherwise on every
    /// second, fifth or tenth, and always on a frame that holds a tick.
    fn inset(&self, frames_with_ticks: &BTreeSet<i128>, shapes: &mut Vec<Shape>) {
        let view = self.input.view;
        let (Some(far), true) = (&self.far, view.at_floor()) else {
            return;
        };
        shapes.push(Shape::InsetHeading {
            text: INSET_HEADING.to_owned(),
        });
        // The first whole frame at or after the origin, and the first at or
        // after the far edge.
        let first = ceil(view.origin());
        let after = ceil(far);
        let per_frame = if view.visible_span().is_zero() {
            0.0
        } else {
            self.input.layout.track_width / view.visible_span().to_f64()
        };
        let mut frame = first;
        while frame < after {
            let has_tick = frames_with_ticks.contains(&frame);
            let label = group_digits(frame);
            let step = label_step(&label, per_frame);
            let labelled = has_tick || frame.rem_euclid(step) == 0;
            shapes.push(Shape::FrameMark {
                x: self.px(&Ratio::from_int(frame)),
                frame,
                label: labelled.then_some(label),
                has_tick,
            });
            frame += 1;
        }
    }

    /// The focus bracket, the selection marker and the guide line, as supplied
    /// by U6 (T9). A tick that is not loaded or not in view draws nothing.
    fn supplied(&self, shapes: &mut Vec<Shape>) {
        let placed = |tick: &TickRef| {
            let found = self.input.tiles.find(&tick.coordinate)?;
            self.visible(found.time()).then(|| self.px(found.time()))
        };
        let focus = self.input.focus.and_then(|mark| match mark {
            FocusMark::Tick(tick) => Some((tick, placed(tick)?)),
            FocusMark::Span { .. } | FocusMark::Status { .. } => None,
        });
        let selection = self
            .input
            .selection
            .and_then(|tick| Some((tick, placed(tick)?)));
        if let Some((tick, x)) = selection {
            shapes.push(Shape::GuideLine { x });
            shapes.push(Shape::SelectionMarker {
                division: u64::from(tick.division),
                x,
                also_focused: self.input.focus == Some(&FocusMark::Tick(tick.clone())),
            });
        }
        if let Some((tick, x)) = focus {
            shapes.push(Shape::FocusBracket {
                division: u64::from(tick.division),
                x,
            });
        }
        if let Some(mark) = self.input.focus {
            self.other_focus_brackets(mark, shapes);
        }
    }

    /// The bracket of a focused span (around its hatched area, clipped to the
    /// track) or of a focused status (around the row's label cell). Nothing is
    /// drawn for a span that is out of view or whose row is not showing ticks
    /// there, or for a row that is not in the plan (T9, F4).
    fn other_focus_brackets(&self, mark: &FocusMark, shapes: &mut Vec<Shape>) {
        match mark {
            FocusMark::Tick(_) => {}
            FocusMark::Span {
                division,
                bar,
                group,
            } => {
                let Some(far) = &self.far else {
                    return;
                };
                let shown = self
                    .input
                    .plan
                    .row(*division)
                    .and_then(|row| {
                        row.segments
                            .iter()
                            .find(|segment| segment.first_bar <= *bar && *bar <= segment.last_bar)
                    })
                    .is_some_and(|segment| segment.state == RowState::Ticks);
                if !shown {
                    return;
                }
                let span = self
                    .input
                    .tiles
                    .unavailable_spans(*division, self.input.view.origin(), far)
                    .into_iter()
                    .find(|span| span.bar == *bar && span.group == *group);
                if let Some(span) = span {
                    shapes.push(Shape::FocusSpanBracket {
                        division: *division,
                        x0: self.clip(self.px(&span.start)),
                        x1: self.clip(self.px(&span.end)),
                    });
                }
            }
            FocusMark::Status { division } => {
                if self.input.plan.row(*division).is_some() {
                    shapes.push(Shape::FocusStatusBracket {
                        division: *division,
                    });
                }
            }
        }
    }
}

/// The width of one ruler label character (the page draws them in a 14 px
/// monospace face) and the gap kept before the next mark, in CSS pixels.
const RULER_CHAR_PX: f64 = 8.4;
const RULER_GAP_PX: f64 = 16.0;

/// The exact frame of a bar or beat start: grouped digits of the whole frame,
/// then `+ n/d` when the start is between frames (never rounded).
fn exact_frame_label(time: &Ratio) -> String {
    let whole = time.floor();
    let rest = time
        .checked_sub(&Ratio::from_int(whole))
        .filter(|rest| !rest.is_zero());
    match rest {
        Some(rest) => format!(
            "{} + {}/{}",
            group_digits(whole),
            rest.numer(),
            rest.denom()
        ),
        None => group_digits(whole),
    }
}

/// The heading of the single-frame inset (h3).
const INSET_HEADING: &str = "Single-frame zoom";

/// The least whole frame at or after an exact time.
fn ceil(time: &Ratio) -> i128 {
    let floor = time.floor();
    if Ratio::from_int(floor) == *time {
        floor
    } else {
        floor.saturating_add(1)
    }
}

/// A whole frame written with a comma every three digits (`4,000`).
fn group_digits(frame: i128) -> String {
    let digits = frame.unsigned_abs().to_string();
    let mut written = String::new();
    if frame < 0 {
        written.push('-');
    }
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            written.push(',');
        }
        written.push(digit);
    }
    written
}

/// Every how many frames a label is drawn so the labels do not touch: 1, 2, 5
/// or 10, the least that fits the label at this many pixels a frame.
fn label_step(label: &str, pixels_per_frame: f64) -> i128 {
    let needed = label.chars().count() as f64 * LABEL_CHAR_PX + LABEL_GAP_PX;
    [1, 2, 5, 10]
        .into_iter()
        .find(|&step| step as f64 * pixels_per_frame >= needed)
        .unwrap_or(10)
}

/// The width of one label character and the gap between labels, in CSS pixels
/// (an estimate that keeps the labels from touching).
const LABEL_CHAR_PX: f64 = 7.0;
const LABEL_GAP_PX: f64 = 6.0;
