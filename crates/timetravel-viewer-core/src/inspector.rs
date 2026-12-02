//! The inspector readout (BR7.10): the selected tick described in plain text,
//! without hover, and the keyboard focus stated in text.
//!
//! Every figure comes from the engine's result. The only work done here is to
//! group digits, to join words and to write the elapsed time's decimal in
//! milliseconds from the engine's exact fraction of a second.

use crate::grid::Tick;
use crate::navigation::Navigation;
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
    /// The selected tick; `None` shows the "Nothing selected yet" text.
    pub selected: Option<TickReadout>,
    /// The keyboard-focus line, always in text.
    pub focus_line: String,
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

fn frame_phrase(tick: &Tick) -> String {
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

fn focus_line(model: &dyn ReadModel, navigation: &Navigation) -> String {
    let focused = navigation.focus().and_then(|focus| {
        let division = *model.rows().get(focus.row)?;
        let tick = model.tick(&focus.key)?;
        Some((division, tick, focus))
    });
    let Some((division, tick, focus)) = focused else {
        return "Keyboard focus: none".to_owned();
    };
    let selected = navigation
        .selection()
        .is_some_and(|selection| selection.key == focus.key);
    let hint = if selected {
        "selected, shown as [X]"
    } else {
        "press Enter to select it"
    };
    format!(
        "Keyboard focus: 1/{division} beat tick, {} ({hint})",
        frame_phrase(tick)
    )
}

/// Describes the selection and the keyboard focus. With no grid the focus line
/// still reads "none".
#[must_use]
pub fn readout(model: Option<&dyn ReadModel>, navigation: &Navigation) -> Readout {
    let Some(model) = model else {
        return Readout {
            selected: None,
            focus_line: "Keyboard focus: none".to_owned(),
        };
    };
    let selected = navigation
        .selection()
        .and_then(|selection| model.tick(&selection.key))
        .map(|tick| tick_readout(tick, &model.membership(tick.key())));
    Readout {
        selected,
        focus_line: focus_line(model, navigation),
    }
}
