//! # `textannot` — authoring the annotations that carry words
//!
//! The sticky note, the text box and the stamp: the markup kinds whose gesture
//! ends in a dialog the operator types into, rather than on a mouse release.
//! It composes rather than routes: it signs and dates the note, builds the
//! options, decides whether the text is empty, pre-turns the mark for a
//! rotated page and traces what it wrote.
//!
//! Editing a note on an annotation that already exists is `note`'s.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/textannot.md`.

use pdfcer_core::edit::EditSession;
use pdfcer_forms::annot_author::{Color, StampLabelFit, TextAnnotSpec};
use pdfcer_gui_base::wordmarkup::{self as wm, TextAnnotKind};
use pdfcer_gui_prefs::prefs::Prefs;
use pdfcer_model::page_tree::Rect;
use pdfcer_vector::markup_options::MarkupOptions;

use crate::AnnotDoc;
use crate::host::{EditResult, vector_edit};
// The stamp-fit sentences, shared verbatim with the properties panel's
// restyle route, so the two surfaces cannot drift apart.
use pdfcer_gui_properties::text::panels::textannotstyle as ts;

/// **What the operator placed**: the values that come off the action.
pub struct Placement {
    /// The page it goes on.
    pub page: usize,
    /// Sticky note, text box or stamp.
    pub kind: TextAnnotKind,
    /// Where, in PDF user space.
    pub rect: Rect,
    /// Which stamp face, for the stamp kind.
    pub stamp: pdfcer_forms::annot_author::StampName,
    /// How big the stamp's label is drawn, for the stamp kind. Unconditional:
    /// the chooser's "let the box decide" is a value, not an absence.
    pub stamp_size: wm::StampSize,
    /// Which icon (`/Name`, §12.5.6.4 Table 172), for the sticky kind.
    pub icon: pdfcer_forms::annot_author::StickyIcon,
    /// A text box's callout target; `rect` is then the box the words sit in.
    pub callout: Option<(f64, f64)>,
}

/// **What the placing act tells the operator afterwards** — the owed half of
/// R8b rule 4, read off `pdfcer_vector::annot_outcome::TextAnnotOutcome`.
fn disclosures(unencodable_chars: usize, fit: Option<&StampLabelFit>) -> Vec<String> {
    let mut said = Vec::new();
    if let Some(line) = crate::text::textannot::placed_unencodable(unencodable_chars) {
        said.push(line);
    }
    // `is_inference()` first, which is the engine's question rather than a
    // re-derivation of it, and then the match narrows to the two outcomes a
    // screenshot cannot show. Written as a guard plus a match rather than as
    // one match with three silent arms, so that a new variant added upstream
    // falls into `_` *inside* the inference branch and is spoken about,
    // instead of being swallowed by an `AsRequested`-shaped catch-all.
    if let Some(fit) = fit
        && fit.is_inference()
    {
        match fit {
            StampLabelFit::LabelShrunk { size, requested } => {
                said.push(ts::stamp_label_shrunk(*size, *requested));
            }
            StampLabelFit::LabelClipped { hidden_chars, .. } => {
                said.push(ts::stamp_label_clipped(*hidden_chars));
            }
            // Silent, and argued in this function's header: visible as itself,
            // and forewarned in the dialog before the drag was committed.
            StampLabelFit::BoxGrown { .. } => {}
            _ => said.push(ts::stamp_label_fit_unknown().to_owned()),
        }
    }
    said
}

/// **Author `text` as `placed`**, in `ink` at `opacity`, as one undo step.
///
/// The note's text and a `/FreeText`'s painted text are one PDF key, so both
/// come from `wordmarkup::painted_text` (a mismatch is
/// `EditError::FreeTextNoteConflictsWithText`). The note is passed at all
/// because `/T` and `/M` are only reachable through it; an empty author
/// writes no `/T`, and a clock before 1970 writes no `/M`. No dash: a dashed
/// box around a comment reads as provisional (R8b).
pub fn commit(
    doc: &mut AnnotDoc<'_>,
    prefs: &Prefs,
    placed: &Placement,
    text: &str,
    ink: Color,
    opacity: Option<f64>,
) {
    let Placement {
        page, kind, rect, ..
    } = *placed;
    // Shadowed, so the raw string cannot be reached by accident below.
    let text = wm::painted_text(text);
    let options = MarkupOptions {
        note: Some(crate::signed_note(text, Some(&prefs.author_name))),
        dash: None,
        opacity,
        ..Default::default()
    };
    let Some(spec) = spec_of(placed, text, ink) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("text-annot-declined kind={kind:?} reason=no-text")
        });
        return;
    };
    // `/T` and `/M` are invisible on the page, so the driven check reads them
    // here rather than parsing the saved file.
    let signed = !prefs.author_name.trim().is_empty();
    let dated = crate::clock::pdf_date_utc().is_some();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "text-annot-note chars={} signed={signed} dated={dated}",
            text.chars().count()
        )
    });
    let upright_turn = upright_turn(doc, page, kind);
    let Some((options, receipt)) = doc.onto_draw_layer("add-text-annot", options) else {
        return;
    };
    let clips = doc.clips();
    vector_edit(doc, "add-text-annot", page, 1, |session| {
        let mut notes = author(session, (page, rect), &spec, &options, upright_turn)?;
        if clips(&spec) {
            notes.push(crate::text::textannot::text_box_clips().to_owned());
        }
        notes.extend(receipt);
        Ok(notes)
    });
}

/// The engine spec for `placed`, with its callout; `None` for empty text.
fn spec_of(placed: &Placement, text: &str, ink: Color) -> Option<TextAnnotSpec> {
    let Placement {
        kind,
        rect,
        stamp,
        stamp_size,
        ref icon,
        callout,
        ..
    } = *placed;
    wm::spec(kind, rect, text, stamp, icon, stamp_size, ink).map(|s| match callout {
        Some(target) => pdfcer_gui_base::callout::attach(s, target),
        None => s,
    })
}

/// **The turn that brings a mark upright on a rotated page.** `/Rotate` is a
/// display rotation (Table 30): content is authored in unrotated user space
/// and the reader turns the sheet clockwise, so a mark authored upright reads
/// sideways. Acrobat pre-rotates its stamps and text boxes by the page's
/// rotation; so does this. A sticky is excluded: §12.5.6.4 makes it
/// `NoRotate`, so turning its appearance is the one way to make it sideways.
fn upright_turn(doc: &AnnotDoc<'_>, page: usize, kind: TextAnnotKind) -> Option<f64> {
    let rotate = doc.pages.get(page).map(|p| p.rotate).unwrap_or(0);
    let turn = (rotate != 0 && kind != TextAnnotKind::Sticky).then_some(f64::from(rotate));
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!("text-annot-page-rotate page={page} rotate={rotate} turn={turn:?}")
    });
    turn
}

/// Author `spec` and turn it by `upright_turn` about its centre, returning the
/// disclosures. `_reporting`, not `_with`: only it hands back the
/// `TextAnnotOutcome` whose fit and unencodable count R8b rule 4 owes.
fn author(
    session: &mut EditSession,
    (page, rect): (usize, Rect),
    spec: &TextAnnotSpec,
    options: &MarkupOptions,
    upright_turn: Option<f64>,
) -> EditResult {
    let out = session
        .annotations_mut()
        .add_text_annotation_reporting(page, spec, options)?;
    let id = out.annot_id;
    if let Some(deg) = upright_turn {
        let pivot = ((rect.llx + rect.urx) / 2.0, (rect.lly + rect.ury) / 2.0);
        let turned = session
            .annotations_mut()
            .set_annotation_rotation(id, pivot, deg)?;
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "text-annot-uprighted id={} deg={deg} applied={}",
                id.num, turned.degrees
            )
        });
    }
    Ok(disclosures(
        out.unencodable_chars,
        out.stamp_label_fit.as_ref(),
    ))
}

/// **What the placing act says, and — the harder half — what it does
/// not.**
#[cfg(test)]
mod placing_disclosures {
    use super::disclosures;
    use pdfcer_forms::annot_author::StampLabelFit;

    /// The ordinary case says nothing at all.
    #[test]
    fn a_stamp_that_fitted_as_asked_is_not_talked_about() {
        let said = disclosures(0, Some(&StampLabelFit::AsRequested { size: 18.0 }));
        assert!(
            said.is_empty(),
            "reporting a label that fitted at the size the operator chose is reporting their \
             own instruction back at them, and it teaches them to stop reading the line: \
             {said:?}"
        );
    }

    /// **The argued silence, asserted rather than left to a comment.**
    #[test]
    fn a_grown_box_is_silent_because_it_is_visible_and_was_forewarned() {
        let grown = StampLabelFit::BoxGrown {
            size: 24.0,
            width: 180.0,
        };
        assert!(
            grown.is_inference(),
            "the engine calls a grown box an inference, and this test's whole point is that \
             this shell stays silent about one anyway — if that stops being true the silence \
             below is no longer a decision, it is an accident"
        );
        let said = disclosures(0, Some(&grown));
        assert!(
            said.is_empty(),
            "a stamp the operator can SEE is wider than the box they dragged, having been \
             told in the dialog that it would be, does not also get a sentence afterwards: \
             {said:?}"
        );
    }

    /// The two a screenshot cannot show do get a sentence.
    #[test]
    fn a_shrunk_or_clipped_label_is_always_disclosed() {
        let shrunk = disclosures(
            0,
            Some(&StampLabelFit::LabelShrunk {
                size: 9.0,
                requested: 24.0,
            }),
        );
        assert_eq!(shrunk.len(), 1, "one sentence, not none and not two");
        assert!(
            shrunk[0].contains('9') && shrunk[0].contains("24"),
            "the sentence has to carry BOTH numbers — the size drawn and the size asked for \
             — because the operator cannot tell them apart by looking: {shrunk:?}"
        );

        let clipped = disclosures(
            0,
            Some(&StampLabelFit::LabelClipped {
                size: 24.0,
                hidden_chars: 3,
                overflow: 40.0,
            }),
        );
        assert_eq!(clipped.len(), 1);
        assert!(
            clipped[0].contains('3'),
            "the count is the whole value of the sentence: {clipped:?}"
        );
    }

    /// **A substituted character is named on the placing route too.**
    /// Calling the entry point that returns an id and drops the outcome
    /// is how this goes silent, and it goes silent in exactly the way a
    /// form field carrying the same character does not.
    #[test]
    fn an_unencodable_character_is_named_even_though_the_question_mark_is_visible() {
        let said = disclosures(2, None);
        assert_eq!(
            said.len(),
            1,
            "a `?` pdfcer substituted looks exactly like a `?` the operator typed, and only \
             one of those is worth investigating: {said:?}"
        );
        assert!(
            said[0].contains('2'),
            "the count says how much of the mark to check: {said:?}"
        );
        assert!(
            disclosures(0, None).is_empty(),
            "and nothing is said when nothing was substituted"
        );
    }

    /// Two facts, two sentences — not one summary.
    #[test]
    fn the_two_kinds_of_disclosure_are_independent() {
        let said = disclosures(
            1,
            Some(&StampLabelFit::LabelShrunk {
                size: 8.0,
                requested: 36.0,
            }),
        );
        assert_eq!(
            said.len(),
            2,
            "a substitution and a shrink are two separate facts about one mark, and a shell \
             that reported only the first would leave the operator believing the size they \
             typed is the size on the page: {said:?}"
        );
    }
}
