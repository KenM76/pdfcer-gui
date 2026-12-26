//! # `text::formlook` — this crate's `formlook` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/text/formlook.md`.

pub use pdfcer_gui_base::text::formlook::*;

/// Said when a new box joins an existing field, whose text style it must share.
#[must_use]
pub fn joins_field_style(name: &str) -> String {
    format!(
        "{name} is an existing field, so the new box joins it and draws in that field's text style; change it in Properties."
    )
}
