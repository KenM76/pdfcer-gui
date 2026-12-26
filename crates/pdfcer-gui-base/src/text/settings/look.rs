//! # `text::settings::look` — what changing it makes you see in the DOCUMENT
//!
//! ## The split is by BLAST RADIUS, which is the window's own taxonomy
//!
//! Not by dialog group, and not alphabetically. Every setting in this window
//! carries a `*_radius` line stating *which way costs what*, and that line is
//! one of exactly four things:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/settings/look.md`.

// ===========================================================================
// Colour — CMYK intent
// ===========================================================================

/// CMYK intent: what it is.
#[must_use]
pub const fn cmyk_intent_title() -> &'static str {
    "How CMYK colour is shown on screen"
}

//
// **The naive option** was offered for one stated purpose — *"only useful for
// comparing against something pdfcer produced earlier"* — which was true while
// pdfcer had recently produced such files. ⇒ A control whose entire
// justification **expires with time** is one nothing will ever prompt anybody
// to remove: no test fails, no gate fires, and the copy still reads sensibly.
// The operator asked for it and that is what it took.
//
// **The divergence note** said pdfcer's default deliberately differed from
// Acrobat, and existed so a future session would not investigate a
// render-parity difference as a defect. The default now matches, so the
// sentence is not redundant but **backwards**. ⇒ A note explaining a divergence
// must die with the divergence; keeping it "for context" is how a window comes
// to describe a program that no longer exists.

// ===========================================================================
// Colour — CMYK JPEG polarity
// ===========================================================================

// ===========================================================================
// Colour — where a page's blending space comes from
// ===========================================================================

/// Shown beside a free-text setting whose typed form and canonical form differ.
#[must_use]
pub fn parsed_as(canonical: &str) -> String {
    format!("= {canonical}")
}

/// Shown beside a free-text setting whose contents do not parse.
#[must_use]
pub const fn unparsed_value_note() -> &'static str {
    "Not a size pdfcer recognises yet — the saved value is unchanged. Try `default`, `512mib`, `1.5gb`, or a plain number of bytes."
}

/// Where a page's blending colour space comes from: the setting's name.
///
#[must_use]
pub const fn blend_space_title() -> &'static str {
    "Overprint in print-ready files"
}

/// One blend-space source's name.
#[must_use]
pub const fn blend_space_label(src: pdfcer_settings::PageBlendSpaceSource) -> &'static str {
    use pdfcer_settings::PageBlendSpaceSource as S;
    match src {
        S::DeviceNative => "What the standard literally says",
        S::OutputIntentIfSubtractive => {
            "Follow the file's print intent, when it has one (pdfcer's default)"
        }
        S::OutputIntentAlways => "Always follow the file's output intent",
        // `PageBlendSpaceSource` is `#[non_exhaustive]`, so the engine may
        // add a source without breaking this build. A new one must not render
        // as a blank radio label, and it must not be silently mapped onto a
        // neighbour either -- both would be a control lying about what it
        // selects. Naming it as unknown is the honest answer and it is
        // self-reporting: the operator can quote it.
        _ => "A newer pdfcer added this option; this build cannot describe it",
    }
}

// ===========================================================================
// Comments — who signs them
// ===========================================================================

// ===========================================================================
// Images and transparency — mask resampling
// ===========================================================================

/// Mask resampling: what it is.
#[must_use]
pub const fn mask_title() -> &'static str {
    "Smoothing a transparency mask that is a different size"
}

// ===========================================================================
// Images and transparency — minification
// ===========================================================================

/// Minification: what it is.
#[must_use]
pub const fn minify_title() -> &'static str {
    "Shrinking a large image to fit"
}
