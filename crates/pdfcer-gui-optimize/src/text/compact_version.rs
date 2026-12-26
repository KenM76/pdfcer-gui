//! # `text::compact_version` — this crate's share of the `compact_version` wording, over the shared catalog.

pub use pdfcer_gui_base::text::compact_version::*;
use pdfcer_model::PdfVersion;

/// A catalog version was removed with the header change.
#[must_use]
pub const fn catalog_removed() -> &'static str {
    "A second version mark inside the file was removed, so readers see only the new one."
}

/// The content needs more than the version chosen.
#[must_use]
pub fn below_floor(target: &PdfVersion, floor: &PdfVersion) -> String {
    format!(
        "Not marked PDF {target}: the copy uses things that arrived in PDF {floor}, so it is \
         saved at its own version."
    )
}

/// The version chosen is not older than the copy's.
#[must_use]
pub fn not_lower(target: &PdfVersion, declared: &PdfVersion) -> String {
    format!(
        "The copy is already PDF {declared}, which is not newer than PDF {target}; it is saved as it is."
    )
}

/// The fold listing the features the copy uses.
#[must_use]
pub fn features_heading(count: usize, above: usize) -> String {
    if above == 0 {
        format!("What the copy uses ({count}), none newer than the version chosen")
    } else {
        format!("What the copy uses ({count}), {above} newer than the version chosen")
    }
}

/// Hover on the fold.
#[must_use]
pub const fn features_tooltip() -> &'static str {
    "Each feature of the PDF format the copy uses that an older version does not have, with \
     the version it arrived in, how many parts use it and the first of them. A feature newer \
     than the version chosen is why the copy cannot be lowered, or why a step was left out."
}
