//! # `text::buttonaction` — this crate's `buttonaction` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/text/buttonaction.md`.

pub use pdfcer_gui_base::text::buttonaction::*;

use pdfcer_gui_base::pushbutton::ButtonDoesKind;

/// **What an EXISTING button currently does**, one sentence per state.
#[must_use]
pub fn current_none() -> String {
    "Does nothing when pressed.".to_owned()
}

/// A modelled action, named in the operator's terms.
#[must_use]
pub fn current_known(kind: ButtonDoesKind) -> String {
    format!("Pressing it: {}.", does_choice(kind).to_lowercase())
}

/// A subtype pdfcer writes but did not decode **this instance** of.
#[must_use]
pub fn current_unmodelled(subtype: &str) -> String {
    let named = if subtype.is_empty() {
        "an action".to_owned()
    } else {
        format!("a {subtype} action")
    };
    format!(
        "This button carries {named}. pdfcer cannot show you its settings yet, so you can replace it — which discards what is there now — but not edit it."
    )
}

/// A subtype pdfcer recognises and will not author.
#[must_use]
pub fn current_foreign(subtype: &str) -> String {
    let named = if subtype.is_empty() {
        "an action".to_owned()
    } else {
        format!("a {subtype} action")
    };
    format!(
        "This button carries {named}, which pdfcer will not write. It is left exactly as it is, and saving the document keeps it."
    )
}

/// Said when the reader itself refused — the field is not a push button, or is
/// not there.
///
/// The refusals match the WRITER's, deliberately: a shell must not learn
/// through the reader about a field it would be refused permission to change.
#[must_use]
pub fn current_unreadable(why: &str) -> String {
    format!("pdfcer could not read what this button does: {why}")
}

/// The control that opens the chooser on an existing button.
#[must_use]
pub fn change_button() -> String {
    "Change…".to_owned()
}

/// The status line after a button is placed with an action.
#[must_use]
pub fn placed_with_action(name: &str, kind: ButtonDoesKind) -> String {
    if matches!(kind, ButtonDoesKind::Nothing) {
        format!("Placed {name}. It does nothing when pressed.")
    } else {
        format!(
            "Placed {name}. Pressing it: {}.",
            does_choice(kind).to_lowercase()
        )
    }
}

/// Said when the button and its action could not be folded into one undo
/// entry.
#[must_use]
pub fn two_undo_entries(name: &str) -> String {
    format!("Placed {name}. Undoing it takes two presses rather than one.")
}

/// Said when the action could not be written although the button was placed.
#[must_use]
pub fn action_refused(name: &str, why: &str) -> String {
    format!("{name} was placed, and could not be given anything to do: {why}")
}
