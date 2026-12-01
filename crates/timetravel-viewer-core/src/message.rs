//! `Message`: the one line the viewer shows in the status area (BR6.1).
//!
//! The message comes first and the stable code second. The text is plain text:
//! nothing here escapes, parses or builds markup, and the interface only ever
//! puts it into a text node or draws it as text (NFR10.9).

use timetravel_contract::ContractError;

use crate::settings::SettingsProblem;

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
