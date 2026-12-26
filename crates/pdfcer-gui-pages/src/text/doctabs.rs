//! # `text::doctabs` — this crate's share of the `doctabs` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pages/text/doctabs.md`.

pub use pdfcer_gui_base::text::doctabs::*;

/// A move inserted its pages and could not remove them from the source.
#[must_use]
pub fn move_left_the_source_alone(source: &str) -> String {
    format!(
        "The sheets were placed here and could NOT be removed from {source}, so they are in \
         both documents now. Switch to {source} and delete them there if you meant to move them."
    )
}
