//! # `text::linkedit` — this crate's `linkedit` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/linkedit.md`.

pub use pdfcer_gui_properties::text::linkedit::*;

/// Which page the new link sits on.
#[must_use]
pub fn sits_on(page_number: usize) -> String {
    format!("On page {page_number}.")
}

/// The disclosure when re-pointing removed an action.
#[must_use]
pub fn replaced_action(kind: &str) -> String {
    format!("Its previous {kind} action was removed.")
}

/// `EditError::NamedDestinationNotFound`, worded.
#[must_use]
pub fn name_not_found(name: &str) -> String {
    format!("This document defines no destination named “{name}”.")
}

/// `EditError::LinkUriInvalid`, worded around the engine's reason.
#[must_use]
pub fn uri_invalid(reason: &str) -> String {
    format!("That web address cannot be used: {reason}.")
}

/// `EditError::LinkBorderWidthInvalid`, worded.
#[must_use]
pub fn width_invalid() -> &'static str {
    "A visible border needs a width above zero."
}
