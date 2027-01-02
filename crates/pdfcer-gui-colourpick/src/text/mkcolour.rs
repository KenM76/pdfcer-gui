//! # `text::mkcolour` — what a `/MK` swatch reads when it has no colour to draw
//!
//! Design and rationale: `docs/modules/pdfcer-gui-colourpick/text/mkcolour.md`.

/// The button face when the file states nothing about this colour.
#[must_use]
pub const fn colour_mark_unstated() -> &'static str {
    pdfcer_gui_base::text::panels::properties::text_value_absent()
}

/// The button face when the file states Table 189's empty array.
#[must_use]
pub const fn colour_mark_no_colour() -> &'static str {
    "None"
}
