//! # `text::acrobat` — this crate's share of the `acrobat` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-outward/text/acrobat.md`.

pub use pdfcer_gui_base::text::acrobat::*;

/// The status line when the launch failed **after** the save succeeded.
#[must_use]
pub fn launch_failed(detail: &str) -> String {
    format!(
        "Your document was saved, and is still open here. Acrobat would not start: {detail}. The \
         path pdfcer is using is in Settings, under Acrobat."
    )
}
