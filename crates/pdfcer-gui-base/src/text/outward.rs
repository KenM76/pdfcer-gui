//! # `text::outward` — every word said when a document reaches outside itself
//!
//! The Security Warning a web link raises, the status lines that follow an
//! answer, and the words of Security ▸ Trust. The prompt's sentences are
//! Acrobat's own, so an operator who knows that prompt knows this one.

/// Status line for a link whose `/URI` could not be read.
#[must_use]
pub const fn web_unreadable() -> &'static str {
    "This link is meant to open a web address, but the address in the file cannot be read."
}

/// Why an address was not handed to Windows at all.
#[must_use]
pub const fn not_handable() -> &'static str {
    "The address contains a quote mark or a control character, so it was not handed to Windows."
}

/// Said off Windows, where there is nothing to hand an address to.
#[must_use]
pub const fn no_launcher() -> &'static str {
    "Opening addresses outside pdfcer is available on Windows only."
}

/// Said when the phone has no app for the address, or it is not one it may open.
#[must_use]
pub const fn no_app_for_it() -> &'static str {
    "No app on this device opens that address."
}

/// Status line when the linked PDF opened but the place it names is not in it.
#[must_use]
pub fn file_place_missing(file: &str, place: &str) -> String {
    format!("Opened {file}, which has no {place}; showing its first page.")
}

/// A page number, 1-based, for [`file_place_missing`]'s hole.
#[must_use]
pub fn place_page(page: usize) -> String {
    format!("page {page}")
}

/// The 3D prompt's window title.
#[must_use]
pub const fn model_title() -> &'static str {
    "3D Content"
}

/// The 3D prompt's message: Acrobat's document message bar.
#[must_use]
pub const fn model_disabled() -> &'static str {
    "3D content has been disabled. Enable this feature if you trust this document."
}

/// The 3D prompt's default button.
#[must_use]
pub const fn model_trust_once() -> &'static str {
    "Trust this document one time only"
}

/// Hover on [`model_trust_once`].
#[must_use]
pub const fn model_trust_once_hover() -> &'static str {
    "Shows this document's 3D models until the document is closed."
}

/// The 3D prompt's lasting button.
#[must_use]
pub const fn model_trust_always() -> &'static str {
    "Trust this document always"
}

/// Hover on [`model_trust_always`].
#[must_use]
pub const fn model_trust_always_hover() -> &'static str {
    "Shows this document's 3D models whenever it is open, while Play 3D content is off."
}

/// The 3D prompt's refusing button.
#[must_use]
pub const fn model_refuse() -> &'static str {
    "Cancel"
}
