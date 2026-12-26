//! # `text::settings::nav` — the words of the Settings window's page list
//!
//! The section labels over the page list, the one page whose heading is not
//! a group's own, and the search box.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/settings/nav.md`.

/// Placeholder in the search box.
#[must_use]
pub fn search_hint() -> &'static str {
    "Search options"
}

/// The label beside the Settings window's text-size slider.
#[must_use]
pub fn text_size_label() -> &'static str {
    "Text size"
}
