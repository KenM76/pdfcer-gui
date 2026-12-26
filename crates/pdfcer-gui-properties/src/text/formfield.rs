//! # `text::formfield` — this crate's `formfield` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/formfield.md`.

pub use pdfcer_gui_base::text::formfield::*;

use pdfcer_forms::annot_author::CheckStyle;

/// The label of a check box's mark picker.
#[must_use]
pub fn mark_label() -> String {
    "Mark".to_owned()
}

/// One mark's name.
#[must_use]
pub fn check_style_label(style: CheckStyle) -> String {
    match style {
        CheckStyle::Cross => "Cross",
        CheckStyle::Star => "Star",
        CheckStyle::Circle => "Circle",
        CheckStyle::Square => "Square",
        CheckStyle::Diamond => "Diamond",
        // `Check`, and any mark a newer engine adds before this list does.
        _ => "Tick",
    }
    .to_owned()
}
