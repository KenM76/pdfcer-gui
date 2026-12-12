//! The words the waiting row shows.

/// The row shown while the system's picker has not answered.
#[must_use]
pub const fn waiting() -> &'static str {
    "Waiting for the file picker…"
}

/// The button that abandons the pick.
#[must_use]
pub const fn cancel() -> &'static str {
    "Cancel"
}

/// Its hover.
#[must_use]
pub const fn cancel_hover() -> &'static str {
    "Stop waiting for this file. Anything chosen afterwards is ignored."
}
