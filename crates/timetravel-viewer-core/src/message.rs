//! `Message`: the one line the viewer shows in the status area (BR6.1).
//!
//! The message comes first and the stable code second. The text is plain text:
//! nothing here escapes, parses or builds markup, and the interface only ever
//! puts it into a text node or draws it as text (NFR10.9).

use timetravel_contract::ContractError;

use crate::estimate::OverBudgetKind;
use crate::ratio::Ratio;
use crate::rows::AddRefusal;
use crate::settings::SettingsProblem;

/// What U6 supplies to `Messages` when the selection is gone (FD M2). U5 only
/// shows it; it never decides it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectionNotice {
    /// Nothing happened that needs a note.
    #[default]
    None,
    /// The selection was cleared because the row it belonged to was removed.
    RowRemoved,
    /// The selection was cleared because the settings changed.
    SettingsChanged,
}

impl SelectionNotice {
    /// The inspector's empty text (M2): with `None` or `SettingsChanged`
    /// "Nothing selected yet. Select a tick on the timeline, or move focus to the
    /// timeline and press Enter."; with `RowRemoved` "Nothing selected yet. The
    /// row for the selected tick was removed."
    #[must_use]
    pub fn inspector_empty_text(self) -> String {
        match self {
            Self::RowRemoved => {
                "Nothing selected yet. The row for the selected tick was removed.".to_owned()
            }
            Self::None | Self::SettingsChanged => NOTHING_SELECTED.to_owned(),
        }
    }
}

/// The state texts of a row and the timeline (FD T1, T2, W3, W7, M4, R1). Each
/// is plain text, computed from the actual numbers; none repeats anything a
/// person typed.
pub mod texts {
    use super::{OverBudgetKind, Ratio};

    /// R1: not a whole number of 1 or more.
    pub const ADD_NOT_A_NUMBER: &str = "That row was not added. Enter a whole number of 1 or more.";

    /// R1: more than 1,000,000.
    pub const ADD_TOO_LARGE: &str = "That row was not added. The largest division is 1,000,000.";

    /// R1: the list already holds 12 rows.
    pub const ADD_FULL: &str =
        "That row was not added. At most 12 rows can be shown. Remove one first.";

    /// R1: "Row 1/7 beat is already shown."
    #[must_use]
    pub fn row_already_shown(division: u64) -> String {
        format!("Row 1/{division} beat is already shown.")
    }

    /// A count written with a comma every three digits (`10,044`).
    #[must_use]
    pub fn with_commas(value: u64) -> String {
        let digits = value.to_string();
        let mut written = String::with_capacity(digits.len() + digits.len() / 3);
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                written.push(',');
            }
            written.push(digit);
        }
        written
    }

    /// The words in a row's description for a row whose membership of the
    /// selected tick has not been checked (R4, R4a).
    #[must_use]
    pub fn row_unverified() -> String {
        "Not yet checked whether this row reaches the selected tick.".to_owned()
    }

    /// "zoom in to see ticks": a density band.
    #[must_use]
    pub fn dense() -> String {
        "zoom in to see ticks".to_owned()
    }

    /// "Loading ticks ...": a waiting row.
    #[must_use]
    pub fn waiting() -> String {
        "Loading ticks ...".to_owned()
    }

    /// "Ticks could not be loaded for these bars.": a load-failed row.
    #[must_use]
    pub fn load_failed() -> String {
        "Ticks could not be loaded for these bars.".to_owned()
    }

    /// W3 (a): "Not shown: one bar of 1/{d} beat has up to {n} ticks, more than
    /// the 10,000 this viewer requests at once. Zooming cannot show them,
    /// because the engine returns whole bars. Remove the row or use a coarser
    /// division." `ticks` is the estimate, written with a comma every three
    /// digits.
    #[must_use]
    pub fn too_big_on_its_own(division: u64, ticks: u64) -> String {
        format!(
            "Not shown: one bar of 1/{division} beat has up to {} ticks, more than the 10,000 this viewer requests at once. Zooming cannot show them, because the engine returns whole bars. Remove the row or use a coarser division.",
            with_commas(ticks)
        )
    }

    /// W3 (b): "Left out for now: the rows shown together would have about {n}
    /// ticks a bar, more than the 10,000 this viewer requests at once. This row
    /// would load on its own. Remove rows or use coarser divisions."
    #[must_use]
    pub fn left_out_for_now(ticks: u64) -> String {
        format!(
            "Left out for now: the rows shown together would have about {} ticks a bar, more than the 10,000 this viewer requests at once. This row would load on its own. Remove rows or use coarser divisions.",
            with_commas(ticks)
        )
    }

    /// W7: "Not loaded: too much is open at this zoom. Zoom in or out."
    #[must_use]
    pub fn too_much_open() -> String {
        "Not loaded: too much is open at this zoom. Zoom in or out.".to_owned()
    }

    /// The text of an over-budget row of a kind (`ticks` is the estimate the W3
    /// texts name; ignored for `TooMuchOpen`).
    #[must_use]
    pub fn over_budget(kind: OverBudgetKind, division: u64, ticks: u64) -> String {
        match kind {
            OverBudgetKind::TooBigOnItsOwn => too_big_on_its_own(division, ticks),
            OverBudgetKind::LeftOutForNow => left_out_for_now(ticks),
            OverBudgetKind::TooMuchOpen => too_much_open(),
        }
    }

    /// The note on the ruler that beat labels are hidden (T2); it says
    /// "hidden".
    #[must_use]
    pub fn beat_labels_hidden() -> String {
        "Beat labels are hidden at this zoom: bar numbers only.".to_owned()
    }

    /// "Previous result": the label shown while the grid is a previous result
    /// (T10).
    #[must_use]
    pub fn previous_result() -> String {
        "Previous result".to_owned()
    }

    /// "Updating ...": the text of Update grid while an update is pending (U1).
    #[must_use]
    pub fn updating_button() -> String {
        "Updating ...".to_owned()
    }

    /// The explanation of an unavailable span (T1): it names the division and
    /// says one step is shorter than one frame, with the engine's exact
    /// `framesPerStep`.
    #[must_use]
    pub fn unavailable(division: u64, frames_per_step: &Ratio) -> String {
        format!(
            "1/{division} beat is unavailable in this beat group: one step is shorter than one frame ({frames_per_step} frames a step)."
        )
    }
}

/// The timeline's empty state before the first successful Update grid (BR7.1).
pub const NO_GRID_YET: &str = "No grid yet";

/// The inspector's empty state (BR7.10).
pub const NOTHING_SELECTED: &str = "Nothing selected yet. Select a tick on the timeline, or move focus to the timeline and press Enter.";

/// The wording shown for a bridge that trapped, proposed in the NFR Design
/// because a latched failure is cleared only by reloading the page. It stays a
/// proposal until the owner confirms it at the checkpoint.
pub const LATCHED_ENGINE_FAILURE: &str = "The engine failed. Reload the page to try again.";

const INTERNAL_FAILURE: &str = "internal-failure";

/// What kind of line this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    /// An error answer: message first, code second.
    EngineError,
    /// A whole-number field that cannot be read.
    SettingsProblem,
    /// An Add that was refused (R1): an alert.
    Refusal,
    /// An alert that is not an engine answer or a field problem, such as "Row
    /// change failed." (M1: kind *alert*).
    Alert,
    /// A short status such as "Grid updated.".
    Status,
}

/// One line of text for the status area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    kind: MessageKind,
    text: String,
    code: Option<String>,
}

impl Message {
    fn status(text: &str) -> Self {
        Self {
            kind: MessageKind::Status,
            text: text.to_owned(),
            code: None,
        }
    }

    fn alert(text: String) -> Self {
        Self {
            kind: MessageKind::Alert,
            text,
            code: None,
        }
    }

    // ---- U5 messages ---------------------------------------------------------

    /// "Updating grid." or, with a grid shown, "Updating grid. The previous
    /// result stays shown." (W-B).
    #[must_use]
    pub fn updating_grid(has_previous: bool) -> Self {
        Self::status(if has_previous {
            "Updating grid. The previous result stays shown."
        } else {
            "Updating grid."
        })
    }

    /// "Grid not computed": the first Update failed with no grid yet (U4).
    #[must_use]
    pub fn grid_not_computed() -> Self {
        Self::status("Grid not computed")
    }

    /// "Please wait. The grid is still updating." (R6).
    #[must_use]
    pub fn please_wait() -> Self {
        Self::status("Please wait. The grid is still updating.")
    }

    /// "Updating rows. The previous rows stay shown." (R2).
    #[must_use]
    pub fn rows_updating() -> Self {
        Self::status("Updating rows. The previous rows stay shown.")
    }

    /// "Row change cancelled by Update grid." (U2b).
    #[must_use]
    pub fn row_change_cancelled() -> Self {
        Self::status("Row change cancelled by Update grid.")
    }

    /// "Row change failed. The previous rows are still shown." (R2), an alert.
    #[must_use]
    pub fn row_change_failed() -> Self {
        Self::alert("Row change failed. The previous rows are still shown.".to_owned())
    }

    /// "Row 1/4 beat removed." (R3).
    #[must_use]
    pub fn row_removed(division: u64) -> Self {
        Self::status(&format!("Row 1/{division} beat removed."))
    }

    /// "Row 1/5 beat removed. Selection cleared." (R4).
    #[must_use]
    pub fn row_removed_selection_cleared(division: u64) -> Self {
        Self::status(&format!(
            "Row 1/{division} beat removed. Selection cleared."
        ))
    }

    /// The selection was cleared because the engine's evidence, which arrived
    /// after a row was removed, says that no shown row reaches it (R4).
    #[must_use]
    pub fn selection_cleared() -> Self {
        Self::status("Selection cleared. No row shown reaches the selected tick.")
    }

    /// "Selection kept. Not yet checked whether 1/2490 beat reaches the
    /// selected tick." (R4, R4a): the selection is retained as unverified.
    #[must_use]
    pub fn selection_unverified(rows: &[u64]) -> Self {
        let names: Vec<String> = rows
            .iter()
            .map(|&division| format!("1/{division} beat"))
            .collect();
        Self::status(&format!(
            "Selection kept. Not yet checked whether {} reaches the selected tick.",
            names.join(", ")
        ))
    }

    /// The refusal of an Add (R1), an alert.
    #[must_use]
    pub fn add_refused(refusal: &AddRefusal) -> Self {
        Self {
            kind: MessageKind::Refusal,
            text: refusal.text(),
            code: None,
        }
    }

    /// "Loading ticks for bars {a} to {b} ..." (M4).
    #[must_use]
    pub fn loading_ticks(first_bar: u64, last_bar: u64) -> Self {
        Self::status(&format!(
            "Loading ticks for bars {first_bar} to {last_bar} ..."
        ))
    }

    /// The end of a loading line (M4): the window it named has arrived, so the
    /// status area is emptied. It has no text, so nothing is announced.
    #[must_use]
    pub fn loading_done() -> Self {
        Self::status("")
    }

    /// Whether this is the empty line that ends a status ([`Self::loading_done`]).
    #[must_use]
    pub fn is_clearing(&self) -> bool {
        self.kind == MessageKind::Status && self.text.is_empty()
    }

    /// "Ticks could not be loaded. The ticks already shown stay." (M4), an
    /// alert.
    #[must_use]
    pub fn ticks_not_loaded() -> Self {
        Self::alert("Ticks could not be loaded. The ticks already shown stay.".to_owned())
    }

    /// "Problem: {message}" for a failed row or window fetch (shown once).
    #[must_use]
    pub fn problem_line(error: &ContractError) -> Self {
        Self::alert(format!("Problem: {}", error.message))
    }

    /// "Code: {code}" for a failed row or window fetch (shown once).
    #[must_use]
    pub fn code_line(error: &ContractError) -> Self {
        Self::alert(format!("Code: {}", error.code.as_str()))
    }

    /// "Updating grid..." while a request is pending.
    #[must_use]
    pub fn updating() -> Self {
        Self::status("Updating grid...")
    }

    /// "Grid updated." after a successful answer.
    #[must_use]
    pub fn updated() -> Self {
        Self::status("Grid updated.")
    }

    /// A settings problem naming the field.
    #[must_use]
    pub fn settings_problem(problem: &SettingsProblem) -> Self {
        Self {
            kind: MessageKind::SettingsProblem,
            text: problem.text(),
            code: None,
        }
    }

    /// An engine error: its message, then its stable code.
    #[must_use]
    pub fn engine_error(error: &ContractError) -> Self {
        Self {
            kind: MessageKind::EngineError,
            text: error.message.clone(),
            code: Some(error.code.as_str().to_owned()),
        }
    }

    /// The latched bridge failure, with the proposed wording.
    #[must_use]
    pub fn latched_engine_failure() -> Self {
        Self {
            kind: MessageKind::EngineError,
            text: LATCHED_ENGINE_FAILURE.to_owned(),
            code: Some(INTERNAL_FAILURE.to_owned()),
        }
    }

    /// The kind of line.
    #[must_use]
    pub const fn kind(&self) -> MessageKind {
        self.kind
    }

    /// The message text alone.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The stable code of an engine error.
    #[must_use]
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// The whole line as shown: the message, then the code in brackets.
    #[must_use]
    pub fn line(&self) -> String {
        match &self.code {
            Some(code) => format!("{} ({code})", self.text),
            None => self.text.clone(),
        }
    }

    /// Whether the line is an error or a problem (announced as an alert)
    /// rather than a status (announced politely). Both are text, never colour
    /// alone.
    #[must_use]
    pub const fn is_alert(&self) -> bool {
        !matches!(self.kind, MessageKind::Status)
    }
}
