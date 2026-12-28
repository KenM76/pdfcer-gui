//! # `text::settings::shell` — the settings that change pdfcer's own window
//!
//! The fourth row of the blast-radius taxonomy in [`super::look`]'s header.
//! Every setting here stops at what the operator sees or does: none of them
//! writes a byte, none of them changes a page, and each one's `_radius` line
//! says so, because an operator changing how Tab behaves or how big the
//! buttons are drawn has every reason to wonder whether they are also changing
//! the document.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/settings/mod.md`.

// ===========================================================================
// Appearance — theme
// ===========================================================================

// ===========================================================================
// Appearance — how big pdfcer's own controls are drawn
// ===========================================================================
//
// The theme's twin: the second of the two settings in this window that change
// the PROGRAM's appearance and nothing about the document, and the second of
// the two that take effect before Save.

// ===========================================================================
// Display — how pdfcer draws (the SHELL's own preferences)
// ===========================================================================
//
// These two are not spec ambiguities and their `_silence` lines say so
// rather than inventing a clause. That distinction is the window's whole
// framing — its opening paragraph promises that everything below exists
// because the standard declines to have an opinion — so a group that does not
// fit it has to say why it is here, not pretend it fits.

/// One quality's name.
#[must_use]
pub const fn quality_label(quality: pdfcer_gui_prefs::prefs::RenderQuality) -> &'static str {
    use pdfcer_gui_prefs::prefs::RenderQuality as Q;
    match quality {
        Q::Faster => "Faster",
        Q::Normal => "Normal (pdfcer's default)",
        Q::Sharper => "Sharper",
    }
}

// ===========================================================================
// Display — what you see when a document FIRST OPENS
// ===========================================================================
//
// Two settings, both `look` radius, and both saying the same thing in their
// radius line: **they apply to the next document, not to this one.**
//
// That sentence is not padding and it is not a limitation being apologised
// for. It is the answer to the question an operator asks the moment they
// change either of these with a document already on screen — *why did nothing
// happen?* — and it is a deliberate design decision rather than a shortcoming:
// applying them live would resize the page the operator is looking at and
// switch off overlays they turned on by hand, because of a preference about
// documents in general. `app::prefs::Prefs::opening_fit` carries the argument.

// ===========================================================================
// Drawing the page — how much is remembered
// ===========================================================================

/// Title for the mesh patch-padding setting.
pub const fn mesh_padding_title() -> &'static str {
    "A gradient fill that comes out scrambled"
}

/// The presets row's own heading.
pub const fn preset_title() -> &'static str {
    "Start from a known set of answers"
}

/// What the presets row is for.
pub const fn preset_silence() -> &'static str {
    "Sets everything below in one go. You can still change any of them afterwards, and nothing is applied until you press Save."
}

/// Label for pdfcer's own recommended answers.
pub const fn preset_pdfcer_label() -> &'static str {
    "pdfcer recommended"
}

/// Note for the same.
pub const fn preset_pdfcer_note() -> &'static str {
    "What pdfcer ships with, including the two answers you chose personally: neutral black for line art, and smoothing pictures that are shrunk to fit. Use this to get back after experimenting."
}

/// **This standard's render answers are the same as N others'.**
#[must_use]
pub fn preset_same_as_others(others: usize) -> String {
    format!(
        "The same render answers as {others} other preset(s) here. These standards differ in \
         what they require of the FILE — embedded fonts, an output intent, whether transparency \
         is allowed — which is a preflight question. What they ask of a renderer is the same, so \
         switching between them changes nothing on screen."
    )
}

/// What a standard does NOT specify, listed by name.
#[must_use]
pub fn preset_leaves_alone(keys: &str) -> String {
    format!("This standard says nothing about: {keys}. Those keep whatever you have set.")
}

/// How much weight a standard's answers can bear.
#[must_use]
pub fn preset_weight(sourced: usize, inferred: usize, chosen: usize) -> String {
    // A standard that specifies NOTHING gets a sentence, not three zeroes.
    //
    // PDF/UA is the case: nine rendering terms across all 197 of its rules,
    // zero hits, and it hands colour contrast explicitly to WCAG. "Of its
    // answers: 0 stated, 0 inferred, 0 chosen" is arithmetically true and reads
    // as a control that failed to load.
    //
    // The engine asked for exactly this and gave the reason: *"a variant that
    // answers 'nothing, and here is the measurement' cannot be mistaken for an
    // unfinished one. Please surface it that way rather than hiding the
    // entry."* An empty tally would have hidden it in plain sight.
    if sourced == 0 && inferred == 0 && chosen == 0 {
        return "This standard does not say how a page should be rendered — it sets nothing here, and that is its answer rather than a gap."
            .to_owned();
    }
    format!(
        "Of its answers: {sourced} stated by the standard, {inferred} inferred from it, {chosen} chosen by pdfcer where it is silent."
    )
}

// ===========================================================================
// Forms — the order Tab visits a page in
// ===========================================================================
//
// Two settings whose blast radius is a keystroke. Neither writes a byte, and
// both say so, because an operator changing how Tab behaves has every reason
// to wonder whether they are also changing the document.
//
// They are here rather than in a module of their own for the reason the four
// *Drawing the page* strings are here: this file holds every setting whose
// radius stops at what the operator sees or does.
