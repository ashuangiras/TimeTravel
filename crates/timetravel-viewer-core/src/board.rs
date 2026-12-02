//! `MessageBoard`: what the two live regions show, taken from the one message
//! list (FD M1).
//!
//! Every message of the session is one entry of one list. The board looks at the
//! entries that were added since it last looked (one **batch**, the messages one
//! action or one answer produced) and shows them: the last status of the batch
//! in the polite region, every alert of the batch in the alert region. A batch
//! with no entry changes nothing. A new batch replaces what was shown, so a
//! message is shown, and so announced, once: a line stays on screen until the
//! next action says something, and is not said again.
//!
//! The board holds copies of the messages; it decides nothing about their text.

use crate::message::Message;

/// What the status and alert regions show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageBoard {
    /// How many entries of the list have been looked at.
    seen: usize,
    /// How many batches have been shown; a changed number means new elements.
    generation: u64,
    status: Option<Message>,
    alerts: Vec<Message>,
}

impl MessageBoard {
    /// Takes in the entries added to `log` since the last call. Returns whether
    /// anything new is shown.
    pub fn refresh(&mut self, log: &[Message]) -> bool {
        if log.len() <= self.seen {
            return false;
        }
        let batch = &log[self.seen..];
        self.seen = log.len();
        self.generation += 1;
        self.status = batch
            .iter()
            .rev()
            .find(|message| !message.is_alert())
            .filter(|message| !message.is_clearing())
            .cloned();
        self.alerts = batch
            .iter()
            .filter(|message| message.is_alert())
            .cloned()
            .collect();
        true
    }

    /// The number of the batch shown. Each batch has its own number, so a page
    /// can tell a new line from an old one even when the text is the same.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// The status (polite) line of the batch shown, if it had one.
    #[must_use]
    pub const fn status(&self) -> Option<&Message> {
        self.status.as_ref()
    }

    /// The alert lines of the batch shown, in order.
    #[must_use]
    pub fn alerts(&self) -> &[Message] {
        &self.alerts
    }

    /// Takes the alert lines off the screen: the person has started a new
    /// action, so an earlier refusal ("That row was not added.") would no longer
    /// be true of what they see. Removing a line announces nothing, and the
    /// status line is not touched.
    pub fn dismiss_alerts(&mut self) {
        self.alerts.clear();
    }
}
