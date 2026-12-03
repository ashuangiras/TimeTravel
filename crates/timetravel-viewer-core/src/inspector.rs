//! The inspector readout (BR7.10): the selected tick described in plain text,
//! without hover, and the keyboard focus stated in text.
//!
//! Every figure comes from the engine's result. The only work done here is to
//! group digits, to join words and to write the elapsed time's decimal in
//! milliseconds from the engine's exact fraction of a second.

use crate::drawing_plan::FocusMark;
use crate::grid::{PositionKey, Tick};
use crate::hit::Hit;
use crate::message::{SelectionNotice, texts};
use crate::navigation::{Evidence, Navigation};
use crate::ratio::Ratio;
use crate::session::ReadModel;

/// The selected tick, one line each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickReadout {
    /// The bar, the beat and the fraction of the beat.
    pub bar_beat: String,
    /// The exact position, from the origin, in frames.
    pub exact_position: String,
    /// The elapsed time as an exact fraction of a second with its decimal in
    /// milliseconds.
    pub elapsed: String,
    /// The frame, or the two frames a position between frames lies between.
    pub frame: String,
    /// The rows (divisions) that reach the position.
    pub shared_by: String,
}

/// What the inspector shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readout {
    /// The selected tick; `None` shows the empty text of the notice.
    pub selected: Option<TickReadout>,
    /// The unverified lines (FD I3), under the tick's lines: empty unless the
    /// selection is unverified. Built from the read model each time, so a
    /// failed check changes "Not checked yet" to "The check failed" at once.
    pub unverified: Vec<String>,
    /// The keyboard-focus line, always in text.
    pub focus_line: String,
    /// Recorded mode only (U7, FS I1): `Source: recorded response <name>`, the
    /// first body line under the "Selected tick" heading; `None` when no source
    /// was captured for the selection.
    #[cfg(feature = "recorded")]
    pub source_line: Option<String>,
}

/// Writes a decimal digit string with a comma every three digits.
fn group_digits(digits: &str) -> String {
    let (sign, body) = digits
        .strip_prefix('-')
        .map_or(("", digits), |rest| ("-", rest));
    let mut grouped = String::new();
    for (position, digit) in body.chars().enumerate() {
        if position > 0 && (body.len() - position) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{sign}{grouped}")
}

fn frame_text(tick: &Tick) -> String {
    match tick.position().frames.as_slice() {
        [only] => group_digits(only),
        [before, after] => format!(
            "Between frames {} and {}",
            group_digits(before),
            group_digits(after)
        ),
        many => many
            .iter()
            .map(|frame| group_digits(frame))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// The frame of a tick in a sentence: `frame 4,800`, or `between frames 3,428
/// and 3,429` (never a rounded frame). Used by the focus line and the hover
/// preview.
pub(crate) fn frame_phrase(tick: &Tick) -> String {
    match tick.position().frames.as_slice() {
        [only] => format!("frame {}", group_digits(only)),
        _ => frame_text(tick).to_lowercase(),
    }
}

fn exact_position(tick: &Tick) -> String {
    let time = &tick.position().time;
    let frame = group_digits(&time.frame);
    if time.remainder.numerator == "0" {
        format!("{frame} frames from the origin")
    } else {
        format!(
            "{frame} + {}/{} frames from the origin",
            time.remainder.numerator, time.remainder.denominator
        )
    }
}

fn elapsed_text(seconds: &Ratio) -> String {
    let Some(millis) = seconds.decimal(3, 1000) else {
        return format!("{seconds} s");
    };
    // The decimal is exact when 1000 times the seconds, to three places, has
    // no fraction left.
    let exact = seconds
        .checked_mul(&Ratio::from_int(1_000_000))
        .is_some_and(|scaled| scaled.denom() == 1);
    let about = if exact { "" } else { "about " };
    format!("{seconds} s ({about}{millis} ms)")
}

fn bar_beat(tick: &Tick) -> String {
    let coordinate = &tick.position().coordinate;
    let fraction = &coordinate.fraction;
    let part = if fraction.numerator == "0" {
        "on the beat".to_owned()
    } else {
        format!("{}/{} of a beat", fraction.numerator, fraction.denominator)
    };
    format!("Bar {}, beat {}, {part}", coordinate.bar, coordinate.span)
}

fn division_labels(divisions: &[u64]) -> String {
    divisions
        .iter()
        .map(|division| format!("1/{division} beat"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn tick_readout(tick: &Tick, reaching: &[u64]) -> TickReadout {
    TickReadout {
        bar_beat: bar_beat(tick),
        exact_position: exact_position(tick),
        elapsed: elapsed_text(tick.elapsed_seconds()),
        frame: frame_text(tick),
        shared_by: division_labels(reaching),
    }
}

/// The selected tick's lines, from the engine's own tick (FD I1); `None` when
/// the tick is not loaded.
pub(crate) fn selected_readout(
    model: &dyn ReadModel,
    position: &PositionKey,
) -> Option<TickReadout> {
    let tick = model.tick(position)?;
    Some(tick_readout(tick, &model.membership(tick.key())))
}

/// The keyboard-focus line (FD I2): a pure function of the focus snapshot and
/// of whether the focused tick is the selected one, so a load, an eviction or a
/// view change never alters it. `Keyboard focus: none` with no focus.
#[must_use]
fn focus_line(navigation: &Navigation) -> String {
    let Some(focus) = navigation.focus() else {
        return "Keyboard focus: none".to_owned();
    };
    let selected = match &focus.stop {
        FocusMark::Tick(tick) => navigation
            .selection()
            .is_some_and(|selection| selection.position == tick.coordinate),
        FocusMark::Span { .. } | FocusMark::Status { .. } => false,
    };
    match &focus.stop {
        FocusMark::Tick(_) => {
            let hint = if selected {
                "selected, shown as [X]"
            } else {
                "press Enter to select it"
            };
            format!("Keyboard focus: {} ({hint})", focus.snapshot.text)
        }
        FocusMark::Span { .. } | FocusMark::Status { .. } => {
            format!("Keyboard focus: {}", focus.snapshot.text)
        }
    }
}

/// The unverified lines (FD I3), built from the read model each time: from the
/// rows the engine's evidence leaves unchecked now, so a failed check changes
/// "Not checked yet" to "The check failed" as soon as it is applied. With no
/// evidence (no loaded tile holds the position) the rows of the last decision.
fn unverified_lines(model: &dyn ReadModel, navigation: &Navigation) -> Vec<String> {
    if !navigation
        .selection()
        .is_some_and(|selection| selection.unverified)
    {
        return Vec::new();
    }
    match navigation.evidence(model) {
        Some(Evidence::Unchecked(rows)) => SelectionNotice::Unverified { rows }.unverified_lines(),
        Some(Evidence::Reaches | Evidence::NoneReach) => Vec::new(),
        None => navigation.notice().unverified_lines(),
    }
}

/// Describes the selection and the keyboard focus (FD I1 to I3). With no grid
/// the focus line still reads "none". The focus line is a pure function of the
/// focus snapshot and of whether the focused tick is the selected one.
#[must_use]
pub fn readout(model: Option<&dyn ReadModel>, navigation: &Navigation) -> Readout {
    let Some(model) = model else {
        return Readout {
            selected: None,
            unverified: Vec::new(),
            focus_line: "Keyboard focus: none".to_owned(),
            #[cfg(feature = "recorded")]
            source_line: None,
        };
    };
    let selected = navigation
        .selection()
        .and_then(|selection| selected_readout(model, &selection.position));
    #[cfg(feature = "recorded")]
    let selected_present = selected.is_some();
    Readout {
        selected,
        unverified: unverified_lines(model, navigation),
        focus_line: focus_line(navigation),
        #[cfg(feature = "recorded")]
        source_line: source_line(navigation, selected_present),
    }
}

/// I1: the source line, when a tick is selected and its source was captured when
/// it was chosen (never the pinned tile's, S3); none otherwise.
#[cfg(feature = "recorded")]
fn source_line(navigation: &Navigation, tick_shown: bool) -> Option<String> {
    if !tick_shown {
        return None;
    }
    navigation
        .selection()
        .and_then(|selection| selection.source.as_deref())
        .map(crate::message::recorded_texts::source_line)
}

/// The hover preview's text (FD I4): for a tick `1/5 beat tick: Bar 1, beat 1,
/// 1/5 of a beat, frame 4,800`; for a span `Bar {bar}, beat group {n}.` and then
/// the explanation of the span. `None` for every other hit.
#[must_use]
pub fn hover_text(model: &dyn ReadModel, hit: &Hit) -> Option<String> {
    match hit {
        Hit::Tick { division, tick } => {
            let found = model.tick(&tick.coordinate)?;
            Some(format!(
                "1/{division} beat tick: {}, {}",
                bar_beat(found),
                frame_phrase(found)
            ))
        }
        Hit::Span {
            division,
            bar,
            group,
        } => {
            let step = model
                .spans(*division)
                .into_iter()
                .find(|known| known.group == *group)?
                .frames_per_step;
            Some(format!(
                "Bar {bar}, beat group {group}. {}",
                texts::unavailable(*division, &step)
            ))
        }
        Hit::RowLabel { .. } | Hit::None => None,
    }
}
