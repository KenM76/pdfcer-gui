//! # `text::panels` — the Signatures panel's wording, over the shared panel catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-signdialog/text/panels/mod.md`.

pub use pdfcer_gui_base::text::panels::*;

// THERE IS NO "pdfcer cannot check whether these signatures are valid"
// SENTENCE HERE, AND ONE MUST NOT BE ADDED BACK.
//
// `signature::verify_all_with_trust` is wired into `pdfcer_gui_signdialog::signatures`
// (`pdfcer_gui_trust::examine`), so any such sentence is false. ⚠ **A denial of an
// engine capability is the most expensive shape of prose this project has: it
// is true when written, it has a shelf life measured in hours, and it sits
// inside surrounding prose that stays true — so nothing about the paragraph
// looks stale.**
//
// The panel's opening line describes the SHAPE of the three facts it reports
// rather than denying one of them, and it lives in
// `pdfcer_gui_trust::text::trust::panel_intro` beside the rest of the trust copy, because
// the four rules governing it are that module's. The opener test in
// `pdfcer_gui_base::text::panels` aims at that function, so "each structure panel leads with its own limitation" is
// measured against the sentence actually on screen.

/// No signature carries a byte range.
#[must_use]
pub fn signatures_none() -> &'static str {
    "This document has no signatures. (An empty signature field, waiting to be signed, is not one.)"
}

/// The file could not be measured.
#[must_use]
pub fn signatures_file_unreadable() -> &'static str {
    "pdfcer could not read this file's size from disk, so it cannot say what the signatures cover. Nothing here is a statement about the document."
}

/// A signature field with no name of its own.
#[must_use]
pub fn signature_unnamed() -> &'static str {
    "(unnamed signature)"
}

/// The good case.
#[must_use]
pub fn signature_covers_whole_file(covered: u64) -> String {
    format!("Covers the whole file — {covered} bytes, up to the last one.")
}

/// The case that matters: content exists beyond the signed range.
#[must_use]
pub fn signature_leaves_tail(covered: u64, tail: u64) -> String {
    format!(
        "Covers {covered} bytes, but {tail} bytes come after the signed range — content this signature does not protect. That is allowed by the standard, and it means the signature guarantees less than its presence suggests."
    )
}

/// Overlapping or backwards ranges.
#[must_use]
pub fn signature_range_malformed() -> &'static str {
    "This signature's byte range is malformed — its parts overlap or run backwards, which the standard does not permit. The numbers below are what the file claims; another reader may compute something different, or refuse it."
}

/// A single range, which cannot verify.
#[must_use]
pub fn signature_single_range() -> &'static str {
    "This signature declares one continuous range, so it includes its own signature value in what it signs. A signature in that shape cannot verify anywhere."
}

/// The line naming which state of the file the coverage numbers describe.
#[must_use]
pub fn signatures_measured_on_disk() -> &'static str {
    "Measured against the file as it is on disk right now. Any edits you have not saved are not part of these numbers."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two signature-coverage sentences state opposite facts and must
    /// not read alike.
    #[test]
    fn full_coverage_and_a_tail_read_as_different_answers() {
        let full = signature_covers_whole_file(4096);
        let tail = signature_leaves_tail(4096, 512);
        assert_ne!(full, tail);
        assert!(full.contains("4096"));
        assert!(tail.contains("4096") && tail.contains("512"));
        // The warning has to name the consequence, not just the numbers.
        assert!(tail.contains("does not protect"));
    }
}
