//! # `text::clipboard` — why the active mode refused a clipboard verb
//!
//! Every other clipboard sentence is `pdfcer_gui_clipboard::text::clipboard`'s;
//! this one stays here because [`crate::declined::Declined`] carries it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/clipboard.md`.

/// **Which clipboard verb the active mode refused, and what it was about.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeRefusal {
    /// `edit.paste` with **page content** on the clipboard, in a mode that does
    /// not author page content.
    PasteContent,
    /// `edit.paste` with a **comment or markup** on the clipboard — or with
    /// nothing on it — in a mode that authors no markup.
    ///
    /// The empty clipboard lands here on purpose: in Read, *"nothing has been
    /// copied"* would be true and useless, because copying something would not
    /// help. `pdfcer_gui_clipverbs::clipboard`'s paste gate says the same thing in the
    /// same words at the point it makes the choice.
    PasteMarkup,
    /// `edit.paste` with a **form field** on the clipboard, in a mode that does
    /// not author page content. A field is part of the document rather than a
    /// comment on it.
    PasteField,
    /// `edit.paste` with **another program's picture** on the clipboard, in a
    /// mode that does not author page content.
    PastePicture,
    /// `edit.paste` with **another program's text** on the clipboard, in a mode
    /// that adds nothing to the page.
    PasteText,
    /// `edit.paste` with **a drawing copied from a PDF** on the clipboard, in a
    /// mode that authors no markup.
    PasteDrawing,
    /// A picture **dropped** on the page, in a mode that adds neither content
    /// nor comments.
    DropPicture,
    /// `edit.cut` over **page content**, in a mode that does not change it.
    CutContent,
    /// `edit.cut` over a **comment or markup**, in a mode that authors none.
    CutMarkup,
    /// `edit.cut` over a **form field**, in a mode that does not change page
    /// content.
    CutField,
    /// `edit.duplicate` over a **comment or markup**, in a mode that authors
    /// none. 2026-09-06.
    ///
    /// # Why this is a seventh variant and not [`Self::PasteMarkup`] reused
    ///
    /// Because that sentence says *"Switch to Review to **paste** this"*, and
    /// nothing was pasted. The operator pressed `Ctrl+D` over a comment they
    /// can see, with a clipboard that may hold something else entirely — a
    /// sentence about pasting sends them to inspect a clipboard that has
    /// nothing to do with what they just did, which is the *"describing a
    /// different world than the one on screen"* shape `DEFECTS.md` D4a names.
    ///
    /// The remedy is identical to [`Self::PasteMarkup`]'s and the sentence
    /// still has to be its own, which is this enum's founding argument turned
    /// round: the variants are distinguished by **what the operator did**, not
    /// by which mode fixes it. Two acts that share a remedy still owe two
    /// sentences, because the first half of each sentence is what tells the
    /// operator pdfcer understood the gesture.
    DuplicateMarkup,
    /// `edit.duplicate` over a **form field**, in a mode that does not change
    /// page content.
    DuplicateField,
    /// `edit.duplicate` over **page content or a part of a placed drawing**,
    /// in a mode that does not change what is on the page.
    DuplicateContent,
}

impl ModeRefusal {
    /// The sentence for this refusal.
    #[must_use]
    pub fn line(self) -> &'static str {
        match self {
            Self::PasteContent => {
                "The clipboard holds page content — a line, a shape or a piece of text — and this mode does not change what is on the page. Switch to Edit to paste it."
            }
            Self::PasteMarkup => {
                "This mode does not add comments or markup to a document. Switch to Review to paste this, or to Edit."
            }
            Self::PasteField => {
                "The clipboard holds a form field, which is part of the document rather than a comment on it, and this mode does not change what is on the page. Switch to Edit to paste it."
            }
            Self::PastePicture => {
                "The clipboard holds a picture from another program, and this mode adds nothing to the page. Switch to Edit to paste it as page content, or to Review to paste it as a stamp."
            }
            Self::PasteText => {
                "The clipboard holds text from another program, and this mode adds nothing to the page. Switch to Edit to paste it as page text, or to Review to paste it as a comment."
            }
            Self::PasteDrawing => {
                "The clipboard holds a drawing copied from a PDF, and this mode adds nothing to the page. Switch to Review or Edit to paste it as a stamp."
            }
            Self::DropPicture => {
                "A dropped picture goes onto the page as content in Edit or as a stamp in Review, and this mode adds nothing to the page. Switch to Edit or Review and drop it again."
            }
            Self::CutContent => {
                "That is page content, and this mode does not change what is on the page. Nothing has been removed — switch to Edit to cut it."
            }
            Self::CutMarkup => {
                "This mode does not remove comments or markup. Nothing has been removed — switch to Review to cut this, or to Edit."
            }
            Self::CutField => {
                "That is a form field, which is part of the document rather than a comment on it, and this mode does not change what is on the page. Nothing has been removed — switch to Edit to cut it."
            }
            // *"Nothing has been added"*, on the three cut sentences' own
            // rule inverted. A duplicate that is refused after the operator has
            // watched a selected comment sit there is a case where they may
            // reasonably wonder whether a second one landed off-screen, and
            // rule 4 puts the disclosure where the doubt is.
            Self::DuplicateMarkup => {
                "This mode does not add comments or markup to a document. Nothing has been added — switch to Review to duplicate this, or to Edit."
            }
            Self::DuplicateField => {
                "That is a form field, which is part of the document rather than a comment on it, and this mode does not change what is on the page. Nothing has been added — switch to Edit to duplicate it."
            }
            Self::DuplicateContent => {
                "That is page content, and this mode does not change what is on the page. Nothing has been added — switch to Edit to duplicate it."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every mode refusal names a mode the selector actually offers.**
    #[test]
    fn every_mode_refusal_names_a_mode_the_selector_actually_offers() {
        use crate::text::ribbon;
        let edit = ribbon::mode_edit();
        let review = ribbon::mode_review();
        for (why, must_name) in [
            (ModeRefusal::PasteContent, edit),
            (ModeRefusal::PasteMarkup, review),
            (ModeRefusal::PasteField, edit),
            (ModeRefusal::PastePicture, edit),
            (ModeRefusal::PastePicture, review),
            (ModeRefusal::PasteText, edit),
            (ModeRefusal::PasteText, review),
            (ModeRefusal::PasteDrawing, edit),
            (ModeRefusal::PasteDrawing, review),
            (ModeRefusal::DropPicture, edit),
            (ModeRefusal::DropPicture, review),
            (ModeRefusal::CutContent, edit),
            (ModeRefusal::CutMarkup, review),
            (ModeRefusal::CutField, edit),
            (ModeRefusal::DuplicateMarkup, review),
            (ModeRefusal::DuplicateField, edit),
            (ModeRefusal::DuplicateContent, edit),
        ] {
            let line = why.line();
            assert!(
                line.contains(must_name),
                "{why:?} must send the operator to `{must_name}`: {line}"
            );
        }
    }

    /// **Every refusal is a distinct sentence**, and the three that
    /// follow a gesture over a visible operand say the document is unchanged.
    #[test]
    fn the_mode_refusals_are_distinct_sentences_and_the_gestures_reassure() {
        let all = [
            ModeRefusal::PasteContent,
            ModeRefusal::PasteMarkup,
            ModeRefusal::PasteField,
            ModeRefusal::PastePicture,
            ModeRefusal::PasteText,
            ModeRefusal::PasteDrawing,
            ModeRefusal::DropPicture,
            ModeRefusal::CutContent,
            ModeRefusal::CutMarkup,
            ModeRefusal::CutField,
            ModeRefusal::DuplicateMarkup,
            ModeRefusal::DuplicateField,
            ModeRefusal::DuplicateContent,
        ];
        let mut lines: Vec<&str> = all.iter().map(|w| w.line()).collect();
        lines.sort_unstable();
        let distinct = lines.len();
        lines.dedup();
        assert_eq!(distinct, lines.len(), "two refusals share a sentence");

        for why in [
            ModeRefusal::CutContent,
            ModeRefusal::CutMarkup,
            ModeRefusal::CutField,
        ] {
            assert!(
                why.line().contains("Nothing has been removed"),
                "a refused cut must say the document is unchanged: {}",
                why.line()
            );
        }

        assert!(
            ModeRefusal::DuplicateMarkup
                .line()
                .contains("Nothing has been added"),
            "a refused duplicate must say no second copy landed: {}",
            ModeRefusal::DuplicateMarkup.line()
        );
    }
}
