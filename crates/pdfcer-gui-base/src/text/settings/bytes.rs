//! # `text::settings::bytes` — what changing it makes pdfcer WRITE
//!
//!
//! ## The split is by BLAST RADIUS, which is the window's own taxonomy
//!
//! Not by dialog group, and not alphabetically. Every setting in this window
//! carries a `*_radius` line stating *which way costs what*, and that line is
//! one of exactly three things:
//!
//! | module | radius | settings |
//! |---|---|---|
//! | [`super::look`] | changes what you SEE; the file is untouched | theme, CMYK intent, CMYK JPEG polarity, mask resampling, minification |
//! | [`super::extract`] | changes what you GET OUT — copy, search, redaction-by-pattern, new dimensions | word gap, unmappable codes, replacement text, parallel tolerance |
//! | [`super::bytes`] | changes what pdfcer WRITES | separations, missing appearance state, index line endings, trailing newline |
//!
//! That taxonomy is load-bearing rather than a filing convenience: it is the
//! distinction the window exists to make legible, and a test in
//! [`super`] asserts that exactly the byte-changing settings say they change
//! the file — in both directions, so a preview setting cannot quietly claim a
//! consequence it does not have.
//!
//! One setting is filed by its radius rather than by its group and it is worth
//! naming: **CMYK JPEG polarity** appears above under *look*, and its radius
//! line also says *"and the saved file if pdfcer re-compresses the image"*. It
//! is the only setting whose radius spans two of the three. It sits with the
//! others in its dialog group, where an operator looks for it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/settings/bytes.md`.

// ===========================================================================
// Pages and printing — separations
// ===========================================================================

/// Separations: what it is.
#[must_use]
pub const fn separations_title() -> &'static str {
    "When pages are printing separations"
}

// ===========================================================================
// Pages and printing — missing appearance state
// ===========================================================================

// ===========================================================================
// Saving files — cross-reference entry line endings
// ===========================================================================

// ===========================================================================
// Saving files — trailing end-of-line
// ===========================================================================

// ===========================================================================
// Saving files — edited-stream compression
// ===========================================================================

// ===========================================================================
// Saving files — /QuadPoints corner order
//
// The register's own WORST CASE, and the one setting in this window whose
// effect nobody can ever see in pdfcer.
//
// The other two settings in this group say "changes the bytes pdfcer writes,
// nothing visible" and mean it about a viewer's rendering. This one is
// stronger than that: pdfcer bakes a full appearance stream for every markup
// annotation (R44), so pdfcer's OWN rendering never consults /QuadPoints at
// all. The order matters only to a third-party consumer that re-derives
// geometry from it — and a wrong order there draws a bow-tie rather than a
// rectangle.
//
// Which makes the disclosure the whole point of the control. An operator can
// mark up a document, look at it, save it, reopen it, and be perfectly happy
// while the file is producing bow-ties in a colleague's checker. There is no
// symptom on this side of the handover.
// ===========================================================================

// ===========================================================================
// Fonts — faking bold and italic
// ===========================================================================
