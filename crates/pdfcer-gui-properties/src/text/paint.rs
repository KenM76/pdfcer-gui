//! # `text::paint` — the words the object-colour control uses
//!
//! `OPERATOR_REQUESTS.md` O89's vector half. A few strings, and one of them is
//! the reason the section exists at all: the sentence drawn **instead of** a
//! swatch when pdfcer cannot decode the ink.
//!
//! ## The refusal is the important string here
//!
//! A colour control with no current value is a control that silently discards
//! what was there the moment it is touched. Over a `/Separation` stroke that
//! means one click converts a named spot ink to screen colour — permanently,
//! invisibly, and looking entirely normal while it happens. So the swatch is
//! **absent** and this sentence stands where it would have been.
//!
//! It names the ink where the file names it. *"This stroke is PANTONE 300"*
//! tells a drawing office what it needs; *"pdfcer cannot show this colour"* tells
//! them only that something is wrong.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/paint.md`.

/// The section heading.
#[must_use]
pub fn heading() -> String {
    "Colour".to_owned()
}

/// The fill channel.
#[must_use]
pub fn fill_label() -> String {
    "Fill".to_owned()
}

/// Drawn where a swatch cannot honestly go.
///
/// Two forms, because a named ink and an unnamed undecodable space are
/// different amounts of help. Neither offers to change anything.
#[must_use]
pub fn undecoded(ink: Option<String>) -> String {
    match ink {
        Some(name) => format!(
            "{name} — a named ink. pdfcer will not overwrite it with a screen colour, because that \
             would look right here and change what prints."
        ),
        None => "Set in a colour space pdfcer does not convert, so it is left exactly as it is."
            .to_owned(),
    }
}

/// The status line after a recolour that changed everything asked.
#[must_use]
pub fn recoloured(changed: usize) -> String {
    format!("Recoloured {changed} object(s).")
}

/// The status line when some objects were refused.
#[must_use]
pub fn recoloured_partly(changed: usize, refused: usize) -> String {
    format!(
        "Recoloured {changed} object(s). {refused} were left alone — they are painted in inks \
         pdfcer will not overwrite with a screen colour."
    )
}

//
// The three strings below exist because a multi-object colour control owes
// three disclosures a single-object one does not, and every one of them has to
// arrive BEFORE the press rather than in the status line after it. That is this
// project's standing ordering rule — *"a caveat below a list arrives after the
// operator has already drawn a conclusion"* — applied to a control instead of
// to a list.
// ===========================================================================

/// **What the two swatches are about to act on.**
#[must_use]
pub fn subject(paths: usize, not_paths: usize) -> String {
    if not_paths == 0 {
        format!("{paths} shape(s) selected.")
    } else {
        format!(
            "{paths} shape(s) selected. {not_paths} other object(s) are also selected and are not shapes with a fill or a line — text and pictures are left alone here."
        )
    }
}

/// Drawn at the top of the colour picker when the selected **shapes**
/// disagree.
#[must_use]
pub fn mixed_hint() -> String {
    "These shapes are not all one colour. Picking one sets all of them to it.".to_owned()
}
