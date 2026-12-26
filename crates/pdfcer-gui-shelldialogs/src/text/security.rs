//! # `text::security` — this crate's share of the `security` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-shelldialogs/text/security.md`.

pub use pdfcer_gui_base::text::security::*;

/// The password window's title.
#[must_use]
pub const fn password_title() -> &'static str {
    "This document needs a password"
}

/// The button that tries it.
#[must_use]
pub const fn password_open() -> &'static str {
    "Open"
}

/// The button that gives up.
#[must_use]
pub const fn password_cancel() -> &'static str {
    "Cancel"
}

/// What an operator is told after a password that did not work.
#[must_use]
pub fn password_rejected(attempt: u32) -> String {
    format!(
        "That password did not open the document (attempt {attempt}). Try again — either the user password or the owner password will do."
    )
}

/// The **different** failure: pdfcer cannot normalise a non-ASCII password.
#[must_use]
pub const fn password_needs_normalisation() -> &'static str {
    "That password contains characters outside plain ASCII, and pdfcer cannot process those the way this document's encryption requires — so it cannot open the file even if the password is correct. This is a limit in pdfcer, not a wrong password. A document whose password is plain ASCII will open normally."
}

/// The refusal for an empty box.
///
/// Refused here rather than sent on, and the reason is in
/// [`pdfcer_gui_base::secret::Secret::is_empty`]: pdfcer has *already* tried the empty
/// password before it prompted — every conforming reader does — so sending it
/// again would ask the engine a question it has answered and return an
/// identical rejection, which reads as "my password was wrong" about a password
/// that was never supplied.
#[must_use]
pub const fn password_empty() -> &'static str {
    "Type the password first. pdfcer already tried opening this document without one."
}
