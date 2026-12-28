//! # `text::textannot` — every word the text-annotation dialog shows
//!
//! Copy for the three markup kinds that carry words: text box, sticky note and
//! stamp.
//!
//! ## The one distinction every string here has to preserve
//!
//! **A text box is painted on the page. A sticky note is not.**
//!
//! That is the difference between a callout somebody reading a printed drawing
//! will see and a note only a PDF reader shows, and an operator who gets it
//! backwards has either published a private remark or hidden a public one.
//! Neither is recoverable by noticing later — the file is what it is.
//!
//! So the two kinds do not share a sentence anywhere below, even where the
//! control is identical. A shared string would be one an author could reword
//! for one kind and silently change for the other.
//!
//! ## It is no longer only the dialog's copy, and that is deliberate
//!
//! Everything above `cancel` is the authoring dialog. Everything below it is
//! about **editing a note on a text box that is already placed** — a surface
//! this module did not originally serve.
//!
//! They live together because they are the same claim. *Painted on the page*
//! is what the dialog promises when the box is placed, and it is exactly why
//! the words cannot be corrected afterwards; splitting the two apart would put
//! the promise in one file and its consequence in another, where an author
//! could soften either without touching the other. The section banner below
//! carries the measurement.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/textannot.md`.

use crate::wordmarkup::TextAnnotKind;

/// Said when a callout is dragged on a rotated page.
#[must_use]
pub const fn callout_on_turned_page() -> &'static str {
    "A callout can't be placed on a rotated page. Use Text box on this page instead."
}

/// The window's title.
#[must_use]
pub const fn title(kind: TextAnnotKind) -> &'static str {
    match kind {
        TextAnnotKind::TextBox | TextAnnotKind::Callout => "Text box",
        TextAnnotKind::Sticky => "Sticky note",
        TextAnnotKind::Stamp => "Stamp",
        TextAnnotKind::Attachment => "Attach a file",
        TextAnnotKind::Caret => "Insert text",
        TextAnnotKind::Sound => "Attach a sound",
        TextAnnotKind::Screen => "Place a media clip",
    }
}

/// The sentence under the title.
#[must_use]
pub const fn intro(kind: TextAnnotKind) -> &'static str {
    match kind {
        TextAnnotKind::TextBox | TextAnnotKind::Callout => {
            "This is written onto the page, inside the box you drew, and it \
             prints. It wraps to fit the box."
        }
        TextAnnotKind::Sticky => {
            "This is a note attached to the page, not written on it. A marker \
             shows where it is and the words open when someone clicks it — so \
             it does NOT print."
        }
        TextAnnotKind::Stamp => {
            "A standard stamp, drawn into the box you dragged. It is written \
             onto the page and it prints."
        }
        TextAnnotKind::Attachment => {
            "The file is stored inside this PDF and a marker shows where. \
             Anyone with the PDF can open or save the file from the marker. \
             The marker prints; the file does not."
        }
        TextAnnotKind::Caret => {
            "A caret marks where the words should go. They are a proposal in a \
             comment: the page's own text does not change."
        }
        TextAnnotKind::Sound => {
            "The recording is stored inside this PDF and an icon shows where; \
             clicking the icon plays it. PDF 2.0 deprecates sound comments, so \
             some readers may not play them. The icon prints; the sound does not."
        }
        TextAnnotKind::Screen => {
            "The clip is stored inside this PDF and plays in the region you \
             drew. A frame with a play symbol shows there and prints; the clip \
             does not. Many readers, including most browsers, do not play clips."
        }
    }
}

/// The text field's placeholder.
#[must_use]
pub const fn hint(kind: TextAnnotKind) -> &'static str {
    match kind {
        TextAnnotKind::TextBox | TextAnnotKind::Callout => "What should it say?",
        TextAnnotKind::Sticky => "What is the note?",
        // Unreachable — a stamp draws the gallery instead of a field — and
        // answered rather than left to a `todo!()`, because a panic in a
        // dialog is a worse outcome than a placeholder nobody sees.
        TextAnnotKind::Stamp => "",
        TextAnnotKind::Attachment => "Description (optional)",
        TextAnnotKind::Caret => "Words to insert",
        TextAnnotKind::Sound | TextAnnotKind::Screen => "Description (optional)",
    }
}

/// What the operator should know about the field, under it.
#[must_use]
pub const fn bound(kind: TextAnnotKind) -> &'static str {
    match kind {
        TextAnnotKind::TextBox | TextAnnotKind::Callout => {
            "Wraps to the box, in a standard Latin font — other alphabets come \
             out as question marks. Drag a wider box if it does not fit."
        }
        TextAnnotKind::Sticky => {
            "Shown in a standard Latin font when the note is opened; other \
             alphabets come out as question marks."
        }
        TextAnnotKind::Stamp => "",
        TextAnnotKind::Attachment => {
            "Stored with the file, and shown by PDF readers as the attachment's \
             description."
        }
        TextAnnotKind::Caret => {
            "Shown when the comment is opened, in a standard Latin font; other \
             alphabets come out as question marks."
        }
        TextAnnotKind::Sound => {
            "Shown when the comment is opened, in a standard Latin font; other \
             alphabets come out as question marks."
        }
        TextAnnotKind::Screen => {
            "Stored as the region's description; readers that list a page's \
             media show it."
        }
    }
}

/// **What the icon actually changes** — said under every chooser that
/// offers one, on both surfaces.
#[must_use]
pub const fn sticky_icon_bound() -> &'static str {
    "The icon is recorded in the file and other PDF readers draw it. pdfcer \
     draws its own note marker for all of them, so this will not change how \
     the note looks here."
}

/// The commit control.
#[must_use]
pub const fn accept() -> &'static str {
    "Add"
}

/// Why Add is greyed.
#[must_use]
pub const fn accept_disabled(kind: TextAnnotKind) -> &'static str {
    match kind {
        TextAnnotKind::TextBox | TextAnnotKind::Callout => "Type what the box should say first.",
        TextAnnotKind::Sticky => "Type the note first.",
        // Unreachable: a stamp is always ready. Answered rather than panicking,
        // as `hint` is.
        TextAnnotKind::Stamp => "",
        // Unreachable: the file is picked before the dialog opens.
        TextAnnotKind::Attachment | TextAnnotKind::Sound | TextAnnotKind::Screen => "",
        TextAnnotKind::Caret => "Type the words to insert, or tick New paragraph.",
    }
}

/// The abandon control.
#[must_use]
pub const fn cancel() -> &'static str {
    "Cancel"
}

// ===========================================================================
// EDITING a note that already exists — the other end of the same distinction
// ===========================================================================
//
// **A `/FreeText`'s `/Contents` and the words painted in it are kept in
// step BY THE ENGINE, in the same command and the same undo entry.**
//
// `annot_author::free_text` writes the operator's words TWICE — into the `/AP`
// `/N` appearance stream, which is what the page actually shows, and into
// `/Contents` — and R43 is the engine's own rule that *"pdfcer paints from
// `/AP` or not at all."* A verb that rewrote only the dictionary would leave
// the page showing the words the box was made with, and the divergence would
// have no visible first moment, because at authoring time the two strings are
// the same.
//
// `EditSession::set_markup_note` closes that itself, opt-out-free. On a
// `/FreeText` whose appearance pdfcer would have drawn, the command carries
// **two** `ObjectWrite`s — the dictionary and the `/AP` stream — and
// [`pdfcer_forms::verbs::markup_author::MarkupNoteChange::appearance_rebaked`] reports whether
// the second happened. `rebake_free_text_appearance` is what reads the
// ORIGINAL dictionary back into a spec, re-bakes and commits, so the two
// halves share one undo entry and can never be undone apart.
//
// ⇒ There is therefore **no hint before the write**, and no useful one is
// available: whether an appearance is foreign is measured *inside* the verb,
// by baking and comparing bytes, so no editor drawn before the call can know
// it. The disclosure is off-canvas and after the fact, and it keys on the
// engine's own answer rather than on a subtype this shell classified.
//
// # Which `appearance_rebaked == false` owes a sentence, and why the
// subtype test is not enough
//
// [`pdfcer_forms::verbs::markup_author::MarkupNoteChange::appearance_rebaked`] is `false` on
// three quite different occasions and **only one of them owes an operator a
// sentence**:
//
// | `/Subtype` | `appearance_rebaked` | what it means | what is said |
// |---|---|---|---|
// | `Text` (sticky) | `false` | a sticky paints no words — a reader's popup shows them — so `/Contents` is the whole of the content | nothing |
// | `Stamp` | `false` | `/Contents` is a comment *about* the stamp; `annot_author::stamp` never writes the key at all | nothing |
// | `FreeText`, appearance pdfcer's own | **`true`** | the words on the page moved with the note, in one undo entry | nothing — the page itself shows it |
// | `FreeText`, appearance FOREIGN | `false` | a designer's box with a shadow, a gradient or an image in it keeps it, rather than being replaced by pdfcer's plainer rendering. **The note still commits** | **this row, and only this row** |
//
// ⇒ The guard is therefore `paints_its_note(subtype) && !appearance_rebaked`,
// and both halves are load-bearing in opposite directions:
//
// - Drop the **subtype** half and the sentence fires on every sticky note in
//   the document — the failure the engine names itself, *a disclosure that
//   fires on the overwhelmingly common path is one an operator learns to
//   skip*, and skipping it costs the case that is real.
// - Drop the **`appearance_rebaked`** half and the deleted lie is back: every
//   text-box note edit told the page did not move, on a build where it did.

/// The status-line disclosure after a text box is placed whose words do not
/// all fit inside it.
#[must_use]
pub const fn text_box_clips() -> &'static str {
    "Some of these words are wider than the text box and are cut off at its edge. Make the box \
     wider to show them."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The two kinds' intros disagree about printing, out loud.**
    #[test]
    fn the_printing_distinction_is_stated_in_both_directions() {
        let boxed = intro(TextAnnotKind::TextBox);
        let sticky = intro(TextAnnotKind::Sticky);
        assert!(
            boxed.contains("prints"),
            "the text box does not say it prints: {boxed:?}"
        );
        assert!(
            sticky.contains("does NOT print"),
            "the sticky does not say it stays off the page: {sticky:?}"
        );
        assert_ne!(boxed, sticky, "the two kinds share a sentence");
    }

    /// Every kind that takes typing has a hint and a bound, and every kind whose
    /// typing is required has a greyed reason. An attachment's description is
    /// optional, so its Add is never greyed.
    ///
    /// And the stamp has none of the three, which is the assertion that stops
    /// a field being added to it later without anyone deciding to.
    #[test]
    fn only_the_typing_kinds_carry_field_copy() {
        for kind in TextAnnotKind::ALL {
            let typed = !kind.uses_gallery();
            assert_eq!(
                !hint(*kind).is_empty(),
                typed,
                "{kind:?}'s hint disagrees with whether it takes typing"
            );
            assert_eq!(!bound(*kind).is_empty(), typed, "{kind:?}'s bound");
            let required = typed
                && !matches!(
                    kind,
                    TextAnnotKind::Attachment | TextAnnotKind::Sound | TextAnnotKind::Screen
                );
            assert_eq!(
                !accept_disabled(*kind).is_empty(),
                required,
                "{kind:?}'s disabled reason"
            );
            assert!(!title(*kind).is_empty());
            assert!(!intro(*kind).is_empty());
        }
    }
}
