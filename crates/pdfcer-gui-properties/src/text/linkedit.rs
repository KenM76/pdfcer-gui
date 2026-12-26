//! # `text::linkedit` — this crate's `linkedit` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/linkedit.md`.

pub use pdfcer_gui_base::text::linkedit::*;

/// The Properties button that writes the destination.
#[must_use]
pub fn apply_target() -> &'static str {
    "Apply destination"
}

/// The Properties button that writes the border.
#[must_use]
pub fn apply_border() -> &'static str {
    "Apply border"
}

/// A link whose action this shell does not author, said before the
/// operator replaces it.
#[must_use]
pub fn other_action(kind: &str) -> String {
    if kind.is_empty() {
        "This link runs an action pdfcer does not edit. Applying a destination \
         below replaces it."
            .to_owned()
    } else {
        format!(
            "This link runs a {kind} action, which pdfcer does not edit. Applying \
             a destination below replaces it."
        )
    }
}

/// The Properties section's heading.
#[must_use]
pub fn section_heading() -> &'static str {
    "Link"
}
