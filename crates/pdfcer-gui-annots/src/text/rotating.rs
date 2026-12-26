//! # `text::rotating` — this crate's `rotating` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/text/rotating.md`.

pub use pdfcer_gui_base::text::rotating::*;

/// **Disclosure: a dimension that was locked to horizontal or vertical is no
/// longer locked.**
#[must_use]
pub fn axis_lock_relaxed() -> String {
    "This dimension was locked to run straight across or straight up, and turning it means it no \
     longer can — it now follows the two points you picked. What it measures has not changed."
        .to_owned()
}
