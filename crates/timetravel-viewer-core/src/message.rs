//! `Message`: the one line the viewer shows in the status area (BR6.1).
//!
//! The message comes first and the stable code second. The text is plain text:
//! nothing here escapes, parses or builds markup, and the interface only ever
//! puts it into a text node or draws it as text (NFR10.9).

use timetravel_contract::ContractError;

use crate::estimate::OverBudgetKind;
use crate::membership::{UncheckedReason, UncheckedRow};
use crate::ratio::Ratio;
use crate::rows::AddRefusal;
use crate::settings::SettingsProblem;

/// What U6 supplies to `Messages` when the selection is gone or unverified (FD
/// M2, S3, S4). U5 only shows it; it never decides it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SelectionNotice {
    /// Nothing happened that needs a note.
    #[default]
    None,
    /// The selection was cleared because the row it belonged to was removed.
    RowRemoved,
    /// The selection was cleared because the settings changed.
    SettingsChanged,
    /// The selection is kept but no shown row is known to reach it; these rows
    /// are unchecked, each with its reason.
    Unverified {
        /// The unchecked rows, ascending by division.
        rows: Vec<UncheckedRow>,
    },
}

impl SelectionNotice {
    /// The inspector's empty text (M2): with `None` or `SettingsChanged`
    /// "Nothing selected yet. Select a tick on the timeline, or move focus to the
    /// timeline and press Enter."; with `RowRemoved` "Nothing selected yet. The
    /// row for the selected tick was removed." An unverified selection is not
    /// empty; the text is then the plain empty text, never shown.
    #[must_use]
    pub fn inspector_empty_text(&self) -> String {
        match self {
            Self::RowRemoved => {
                "Nothing selected yet. The row for the selected tick was removed.".to_owned()
            }
            Self::None | Self::SettingsChanged | Self::Unverified { .. } => {
                NOTHING_SELECTED.to_owned()
            }
        }
    }

    /// The inspector's unverified lines (FD I3): the first line, then one
    /// sentence for each reason that has rows, each row in one sentence only.
    /// Empty for every notice but `Unverified`.
    #[must_use]
    pub fn unverified_lines(&self) -> Vec<String> {
        let Self::Unverified { rows } = self else {
            return Vec::new();
        };
        let mut lines = vec![texts::unverified_first_line()];
        let (pending, too_big, failed, missed) = rows_by_reason(rows);
        if !pending.is_empty() {
            lines.push(texts::unverified_not_checked_yet(&pending));
        }
        if !too_big.is_empty() {
            lines.push(texts::unverified_cannot_be_checked(&too_big));
        }
        if !failed.is_empty() {
            lines.push(texts::unverified_check_failed(&failed));
        }
        #[cfg(feature = "recorded")]
        if !missed.is_empty() {
            lines.push(recorded_texts::unverified_check_missed(&missed));
        }
        #[cfg(not(feature = "recorded"))]
        let _ = missed;
        lines
    }
}

/// The unchecked rows grouped by reason: not yet checked, too big to ask, check
/// failed and, in recorded mode only, missed (no recorded response). Each row is
/// in one group only (a row has one reason).
fn rows_by_reason(rows: &[UncheckedRow]) -> (Vec<u64>, Vec<u64>, Vec<u64>, Vec<u64>) {
    let of = |wanted: UncheckedReason| -> Vec<u64> {
        let mut found: Vec<u64> = rows
            .iter()
            .filter(|row| row.reason == wanted)
            .map(|row| row.division)
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    };
    #[cfg(feature = "recorded")]
    let missed = of(UncheckedReason::NoRecording);
    #[cfg(not(feature = "recorded"))]
    let missed = Vec::new();
    (
        of(UncheckedReason::NotYetChecked),
        of(UncheckedReason::TooBigToAsk),
        of(UncheckedReason::CheckFailed),
        missed,
    )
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

    // ---- U6 texts (FD F1, I3). -----------------------------------------------------

    /// FD F1, I3: the status text of a loaded row with no tick or span in view.
    #[must_use]
    pub fn no_tick_in_view() -> String {
        "No tick of this row is in view. Press Left or Right to move along the row.".to_owned()
    }

    /// FD I3: "1/2 beat" for one row, "1/2 beat, 1/3 beat" for several,
    /// ascending, joined with ", ".
    #[must_use]
    pub fn row_names(rows: &[u64]) -> String {
        let mut ascending = rows.to_vec();
        ascending.sort_unstable();
        ascending.dedup();
        ascending
            .iter()
            .map(|division| format!("1/{division} beat"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// FD I3: the first line of the unverified status.
    #[must_use]
    pub fn unverified_first_line() -> String {
        "Unverified selection: no shown row is known to reach this position.".to_owned()
    }

    /// FD I3: "Not checked yet: {rows}."
    #[must_use]
    pub fn unverified_not_checked_yet(rows: &[u64]) -> String {
        format!("Not checked yet: {}.", row_names(rows))
    }

    /// FD I3: "Cannot be checked here: {rows}. One bar of such a row has too
    /// many ticks ...". It promises no answer.
    #[must_use]
    pub fn unverified_cannot_be_checked(rows: &[u64]) -> String {
        format!(
            "Cannot be checked here: {}. One bar of such a row has too many ticks for the viewer to ask the engine about it on its own (the viewer's limit is 10,000 positions in one request).",
            row_names(rows)
        )
    }

    /// FD I3: "The check failed for: {rows}."
    #[must_use]
    pub fn unverified_check_failed(rows: &[u64]) -> String {
        format!("The check failed for: {}.", row_names(rows))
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

/// The canvas's accessible description (`aria-describedby`): what the keys do.
/// It lives here, not in the page, so one native test can pin it (FD "Work
/// outside the code"). It lists the arrow keys and Enter, that unavailable
/// spans are stops too, the zoom, fit, pan and range-edge keys, and the mouse.
pub const TIMELINE_INSTRUCTIONS: &str = "Rows of ticks, in the order of the row labels. Press Left, Right, Up or Down to move between ticks and unavailable spans, which are stops too, and Enter to select the focused tick. Press plus or minus to zoom in or out around the focused tick, 0 to fit the whole range, Shift with Left or Right to pan, and Home or End to go to the start or end of the range. With a mouse, drag to pan, scroll to zoom at the pointer, and use the bar under the rows to move.";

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
    /// selected tick." when only `NotYetChecked` rows remain; otherwise
    /// "Selection kept as unverified. {the reason sentences, rows named}." (FD
    /// S4, I3).
    #[must_use]
    pub fn selection_unverified(rows: &[UncheckedRow]) -> Self {
        let (pending, too_big, failed, missed) = rows_by_reason(rows);
        if too_big.is_empty() && failed.is_empty() && missed.is_empty() {
            return Self::status(&format!(
                "Selection kept. Not yet checked whether {} reaches the selected tick.",
                texts::row_names(&pending)
            ));
        }
        let mut sentences: Vec<String> = Vec::new();
        if !pending.is_empty() {
            sentences.push(texts::unverified_not_checked_yet(&pending));
        }
        if !too_big.is_empty() {
            sentences.push(format!(
                "Cannot be checked here: {}.",
                texts::row_names(&too_big)
            ));
        }
        if !failed.is_empty() {
            sentences.push(texts::unverified_check_failed(&failed));
        }
        #[cfg(feature = "recorded")]
        if !missed.is_empty() {
            sentences.push(recorded_texts::unverified_check_missed(&missed));
        }
        Self::status(&format!(
            "Selection kept as unverified. {}",
            sentences.join(" ")
        ))
    }

    /// A blocked intentional arrow move says why, once (FD N7): "1/{d} beat
    /// row. {text}", with `text` U5's own words for the row's state.
    #[must_use]
    pub fn blocked_move(division: u64, text: &str) -> Self {
        Self::status(&format!("1/{division} beat row. {text}"))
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

/// The recorded-mode messages (U7, FS X1 to X4 and M5): alerts, plain text.
#[cfg(feature = "recorded")]
impl Message {
    /// X1: an Update grid with no recorded response.
    #[must_use]
    pub fn recorded_update_miss() -> Self {
        Self::alert(recorded_texts::update_miss())
    }

    /// X2: a window with no recorded response, bars `first_bar` to `last_bar`.
    #[must_use]
    pub fn recorded_window_miss(first_bar: u64, last_bar: u64) -> Self {
        Self::alert(recorded_texts::window_miss(first_bar, last_bar))
    }

    /// X3: a row change with no recorded response.
    #[must_use]
    pub fn recorded_row_miss() -> Self {
        Self::alert(recorded_texts::row_miss())
    }

    /// X4: a pinned tile or membership check with no recorded response.
    #[must_use]
    pub fn recorded_check_miss() -> Self {
        Self::alert(recorded_texts::check_miss())
    }

    /// M5: the recorded set could not be built.
    #[must_use]
    pub fn recorded_startup_failure(
        kind: timetravel_contract::RecordedSetErrorKind,
        names: &[String],
    ) -> Self {
        Self::alert(recorded_texts::startup_failure(kind, names))
    }
}

/// The recorded-mode text builders (U7, FS B1 to B3, I1, X1 to X5, M5, D3): pure
/// functions that take `&str` and return `String` with the text interpolated
/// unchanged, so a fixture name or a request text is never taken as markup
/// (security design S1). The fixed texts are the owner's wording (X5): a test
/// compares each character, and they may not be reworded without the owner.
#[cfg(feature = "recorded")]
pub mod recorded_texts {
    use timetravel_contract::RecordedSetErrorKind;

    /// How many names after the initial fixture the banner shows (B3).
    const ALSO_FROM_SHOWN: usize = 3;

    /// X1, as shown: the pinned sentence pair and the mockup's hint.
    #[must_use]
    pub fn update_miss() -> String {
        "No recorded response matches these settings. Recorded mode is still on; nothing was computed live. Choose settings that match a recording, or ask a developer.".to_owned()
    }

    /// X1, as announced: the first sentence only.
    #[must_use]
    pub fn update_miss_announced() -> String {
        "No recorded response matches these settings.".to_owned()
    }

    /// X2: the alert for a window of bars `first_bar` to `last_bar`.
    #[must_use]
    pub fn window_miss(first_bar: u64, last_bar: u64) -> String {
        format!(
            "No recorded response covers bars {first_bar} to {last_bar}. The ticks already shown stay. Recorded mode is still on; nothing was computed live."
        )
    }

    /// X2: the load-failed row text in recorded mode.
    #[must_use]
    pub fn window_load_failed() -> String {
        "No recorded response for these bars.".to_owned()
    }

    /// X3: the alert for a row change.
    #[must_use]
    pub fn row_miss() -> String {
        "No recorded response covers this row change. The previous rows are still shown. Recorded mode is still on; nothing was computed live.".to_owned()
    }

    /// X4: the alert for a pinned tile or a membership check.
    #[must_use]
    pub fn check_miss() -> String {
        "No recorded response covers this check. Recorded mode is still on; nothing was computed live.".to_owned()
    }

    /// X4: the inspector's unverified line for rows whose membership query
    /// missed, in place of "The check failed for: {rows}."
    #[must_use]
    pub fn unverified_check_missed(rows: &[u64]) -> String {
        format!(
            "No recorded response covered the check for: {}.",
            super::texts::row_names(rows)
        )
    }

    /// M5: the reason in words for a failure kind of `RecordedSet::new`.
    #[must_use]
    pub const fn startup_reason(kind: RecordedSetErrorKind) -> &'static str {
        match kind {
            RecordedSetErrorKind::UnreadableExample => "a file is not a grid fixture",
            RecordedSetErrorKind::UnkeyableRequest => "a request cannot be looked up",
            RecordedSetErrorKind::DuplicateName => "two examples share a name",
            RecordedSetErrorKind::DuplicateKey => "two examples share a request",
        }
    }

    /// M5: the start-up alert and console text.
    #[must_use]
    pub fn startup_failure(kind: RecordedSetErrorKind, names: &[String]) -> String {
        format!(
            "Recorded responses could not be loaded: {} ({}). Recorded mode is still on; nothing was computed live.",
            startup_reason(kind),
            names.join(", ")
        )
    }

    /// B1 to B3: the banner's lines for the used fixtures of the grid, the first
    /// being the initial fixture. One line, or two when other fixtures were
    /// used (at most three names, then "and {n} more").
    #[must_use]
    pub fn banner_lines(used: &[String]) -> Vec<String> {
        let Some((initial, others)) = used.split_first() else {
            return vec![
                "RECORDED RESPONSE MODE: no response shown yet (nothing is computed live; developer setting is on)"
                    .to_owned(),
            ];
        };
        let mut lines = vec![format!(
            "RECORDED RESPONSE: {initial} (not computed live; developer setting is on)"
        )];
        if !others.is_empty() {
            let shown: Vec<&str> = others
                .iter()
                .take(ALSO_FROM_SHOWN)
                .map(String::as_str)
                .collect();
            let mut line = format!("Also from: {}", shown.join(", "));
            let more = others.len().saturating_sub(ALSO_FROM_SHOWN);
            if more > 0 {
                line.push_str(&format!(", and {more} more"));
            }
            lines.push(line);
        }
        lines
    }

    /// I1: the inspector's source line for a fixture name.
    #[must_use]
    pub fn source_line(name: &str) -> String {
        format!("Source: recorded response {name}")
    }

    /// D3: the console line for an applied miss, with the exact request text.
    #[must_use]
    pub fn console_line(request_text: &str) -> String {
        format!(
            "TimeTravel recorded mode: no recorded response matches this request: {request_text}"
        )
    }
}
