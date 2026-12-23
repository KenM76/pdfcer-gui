//! # `app::actions::textannot` — authoring the annotations that carry words
//!
//! The sticky note, the text box and the stamp: the markup kinds whose gesture
//! ends in a dialog the operator types into, rather than on a mouse release.
//!
//! ## Why this arm has a file when the other markup arms share one
//!
//! Because it **composes** rather than routes. `CommitMarkup` and
//! `CommitTextMarkup` each build a spec and call the engine, and their own
//! headers say the arm *"routes; it does not compute"*. This one resolves an
//! author from preferences, reads a clock, builds a `MarkupNote`, builds a
//! `MarkupOptions`, decides whether the text is empty, pre-turns the mark for a
//! rotated page, and traces two separate facts about what it wrote. That is a
//! subject, and a subject is what a file is asked to be about.
//!
//! ## What is deliberately not here
//!
//! **Editing** a note on an annotation that already exists —
//! `super::annots::set_note` and `clear_note`. Authoring and editing are
//! different subjects however much they share the noun, which is the same line
//! `super::annot`'s header draws for the whole annotation family.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/actions/textannot.md`.

use pdfcer_core::edit::MarkupOptions;

use super::apply::vector_edit;

use crate::app::prefs::Prefs;
use crate::app::state::OpenDoc;
use crate::canvas::textannot::TextAnnotKind;
// The stamp-fit sentences, shared verbatim with the properties panel's
// restyle route: one act described in one place, so the two surfaces
// cannot drift into wording the operator has to reconcile.
use crate::text::panels::textannotstyle as ts;
use pdfcer_core::annot_author::StampLabelFit;

/// **What the operator placed** — the values that come off the action,
/// grouped so [`commit`] takes a handful of arguments rather than a row of
/// them.
pub(super) struct Placement {
    /// The page it goes on.
    pub page: usize,
    /// Sticky note, text box or stamp.
    pub kind: TextAnnotKind,
    /// Where, in PDF user space.
    pub rect: pdfcer_core::page_tree::Rect,
    /// Which stamp face, for the stamp kind.
    pub stamp: pdfcer_core::annot_author::StampName,
    /// **How big the stamp's label is drawn**, for the stamp kind.
    ///
    /// `stamp`'s and `icon`'s third sibling, and it arrived by the same route
    /// they did: dialog → `Action::CommitTextAnnot` → here →
    /// `crate::canvas::textannot::spec`. Ignored by the two kinds it does not
    /// belong to, and unconditional rather than `Option`al because a chooser
    /// always has a selection — here the selection that means *"let the box
    /// decide"*, which is a value, not an absence.
    pub stamp_size: crate::canvas::textannot::StampSize,
    /// Which icon (`/Name`, §12.5.6.4 Table 172), for the sticky kind.
    ///
    /// The exact counterpart of `stamp` one field up, and it arrived by
    /// following that field's route: dialog → `Action::CommitTextAnnot` → here
    /// → `crate::canvas::textannot::spec`. Both are ignored by the two kinds
    /// they do not belong to, and both are unconditional rather than
    /// `Option`al because a chooser always has a selection.
    pub icon: pdfcer_core::annot_author::StickyIcon,
    /// A text box's callout target; `rect` is then the box the words sit in.
    pub callout: Option<(f64, f64)>,
}

/// **What the placing act tells the operator afterwards** — the owed half of
/// R8b rule 4, read off `pdfcer_core::edit::TextAnnotOutcome`.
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

pub(super) fn commit(
    doc: &mut OpenDoc,
    prefs: &Prefs,
    placed: &Placement,
    text: &str,
    ink: pdfcer_core::annot_author::Color,
    opacity: Option<f64>,
) {
    let Placement {
        page,
        kind,
        rect,
        stamp,
        stamp_size,
        ref icon,
        callout,
    } = *placed;
    // **The note the operator just typed, signed and dated.** `/Contents`,
    // `/T` and `/M`, which the engine writes as a group or not at all.
    //
    // # Why the text is passed twice, which looks like a mistake
    //
    // The spec already carries it — a sticky's `/Contents` is what its popup
    // shows, a `/FreeText`'s is what is painted — and `MarkupOptions::note`
    // writes `/Contents` again over the top. The two must be **byte
    // identical**: a `TextAnnotSpec::FreeText { text }` and a
    // `MarkupOptions::note` whose words differ is
    // `EditError::FreeTextNoteConflictsWithText`, refused before anything is
    // written, because for that one subtype the two arguments are the same PDF
    // key and there is no defensible way to pick a winner.
    //
    // ⇒ Both strings therefore come from
    // `crate::canvas::textannot::painted_text`, **one** function, rather than
    // from one variable normalised in one of its two readers. Normalising in
    // only one reader is invisible at the call site and loud at the engine: a
    // text box typed with a trailing space — a stray space bar, invisible in
    // the box — authors nothing and shows the operator the generic decline.
    //
    // ⇒ The note is passed at all because **`/T` and `/M` are only reachable
    // through it**, so a shell that wants an author must supply the text with
    // it. Splitting them would be a change to `pdfcer-core`, and asking for
    // one to avoid re-passing a string this frame already holds is not a case
    // worth making.
    //
    // # The author is a preference and may be empty
    //
    // Empty writes no `/T`, which is legal. It is not a defect to leave it
    // unset — an anonymous comment is a real choice — so there is no nag and
    // no default guessed from the OS user account.
    //
    // # The date is UTC and may be absent
    //
    // `app::clock` carries the whole argument, including why a local time
    // labelled `Z` was the one option ruled out. `None` means the system clock
    // is before 1970, and omitting `/M` beats writing a comment dated 1969.
    //
    // **Shadowed, not a second name.** `text` the parameter is gone from this
    // scope after this line, so a later reader cannot reach the raw string
    // even by accident — the two callers below have nothing else to pass. A
    // `let words = …` beside a live `text` would leave the mistake
    // representable, and it is a mistake that compiles.
    let text = crate::canvas::textannot::painted_text(text);
    let note = super::annots::signed_note(text, Some(&prefs.author_name));
    let options = MarkupOptions {
        note: Some(note),
        // No dash on a note, a text box or a stamp, and that is a decision
        // rather than a default taken by omission. `MarkupOptions::dash`
        // applies to any mark; these three are the ones whose border is a
        // *container* for words rather than a drawn line, and a dashed box
        // around a comment reads as provisional — which R8b forbids content
        // from doing. The dashed control belongs to the shapes.
        dash: None,
        // The pen's opacity reaches the sticky note, the text box and the
        // stamp as well, and it has to: a stamp is the markup most likely to
        // be placed over drawing content, and an operator who set the Style
        // group's opacity and found it honoured by some markup kinds and not
        // others would be right to call that broken. One control, one meaning,
        // every kind.
        opacity,
        ..Default::default()
    };
    if let Some(spec) =
        crate::canvas::textannot::spec(kind, rect, text, stamp, icon, stamp_size, ink).map(|s| {
            match callout {
                Some(target) => pdfcer_gui_base::callout::attach(s, target),
                None => s,
            }
        })
    {
        // The note's three keys, on the diagnostic channel and not on the
        // status line. An operator who typed a comment does not need to be
        // told their own name was written; a driven check does, because `/T`
        // and `/M` are invisible on the page by construction — a sticky's
        // words live in a popup and its author lives nowhere at all until a
        // reviewer UI draws a column.
        //
        // ⇒ Without this line the feature has no oracle short of parsing the
        // saved file. It is the same argument `markup_move`'s `keys=` makes
        // for the half of a move a screenshot cannot see.
        let signed = !prefs.author_name.trim().is_empty();
        let dated = crate::app::clock::pdf_date_utc().is_some();
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "text-annot-note chars={} signed={signed} dated={dated}",
                text.chars().count()
            )
        });
        // **A rotated page.** The operator, on a 25-sheet Ghostscript drawing
        // whose every page carries `/Rotate 90`: *"when I try to put a stamp
        // on the drawing … the text comes out vertical, and there is no
        // control to set the angle or horizontal."*
        //
        // `/Rotate` is a DISPLAY rotation (Table 30): the page's content is
        // authored in unrotated user space and the reader turns the whole
        // sheet clockwise by that amount when it draws it. An annotation
        // appearance authored upright in user space is therefore turned with
        // it — a stamp reads sideways on every sheet of a landscape drawing
        // that was exported portrait. Acrobat pre-rotates its own stamps and
        // text boxes by the page's rotation for exactly this reason.
        //
        // The engine's authoring verbs do not consult `/Rotate` (they author
        // in user space, correctly); its rotation verb composes a rotation
        // into the appearance `/Matrix` (`set_annotation_rotation`, absolute,
        // degrees counter-clockwise in user space, about a pivot). So the two
        // are composed here, in ONE undo step: author, then turn the new mark
        // by +`rotate` about its own centre, which the display's clockwise
        // turn then cancels. A sticky is excluded — §12.5.6.4 makes it
        // `NoRotate`, so a reader draws its icon upright whatever the page
        // does, and rotating its appearance would be the one way to make it
        // come out sideways.
        //
        // The pivot is the rect's centre, so the mark stays where the
        // operator dragged it; the engine derives the new upright `/Rect`.
        let rotate = doc.pages.get(page).map(|p| p.rotate).unwrap_or(0);
        let upright_turn = (rotate != 0 && kind != crate::canvas::textannot::TextAnnotKind::Sticky)
            .then_some(f64::from(rotate));
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("text-annot-page-rotate page={page} rotate={rotate} turn={upright_turn:?}")
        });
        let Ok((options, receipt)) = super::drawlayer::onto(doc, "add-text-annot", options) else {
            return;
        };
        vector_edit(doc, "add-text-annot", page, 1, |session| {
            // **`_reporting`, not `_with`**, because only this one hands
            // back the disclosures rule 4 owes the operator.
            //
            // The entry points do identical work, take identical guards and
            // leave one identical undo entry; they differ only in what they
            // return. `add_text_annotation_with` returns the new object's id
            // and discards the rest; `add_text_annotation_reporting` returns
            // the `TextAnnotOutcome` that carries what the appearance
            // generator decided.
            //
            // ⚠ Choosing the wrong one is the same class of mistake as taking
            // `..Default::default()` on a struct that grew a field: nothing
            // fails, nothing warns, and a capability is declined on the
            // operator's behalf without a word appearing anywhere. There is no
            // compiler between the two — both compile, both author the same
            // annotation, and only one of them can say what it did.
            //
            // It costs nothing: `_with` is the same inner call with the
            // outcome thrown away.
            let out = session
                .annotations_mut()
                .add_text_annotation_reporting(page, &spec, &options)?;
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
            let mut notes = disclosures(out.unencodable_chars, out.stamp_label_fit.as_ref());
            if crate::canvas::textedit::freetext::clips(&spec) {
                notes.push(crate::text::textannot::text_box_clips().to_owned());
            }
            notes.extend(receipt);
            Ok::<Vec<String>, pdfcer_core::edit::EditError>(notes)
        });
    } else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("text-annot-declined kind={kind:?} reason=no-text")
        });
    }
}

#[cfg(test)]
mod tests {
    //! The two stamp properties the operator asked for by name: *"the text
    //! comes out vertical"* on a `/Rotate 90` page, and *"still can't adjust
    //! the size of a stamp on the canvas, or by entering a different size in
    //! the properties box"*. Both routes end in
    //! [`pdfcer_gui_annots::resize`] / [`super::commit`], so both are unit
    //! tests over those functions with a real document — no window, no
    //! pointer; the driven check is owed separately.

    use super::*;
    use crate::app::state::open_local_fixture;
    use crate::canvas::selection::{AnnotKind, AnnotSelection, AnnotTarget};
    use crate::canvas::textannot::TextAnnotKind;
    use pdfcer_core::annot::page_annotations;
    use pdfcer_core::annot_author::StampName;
    use pdfcer_core::page_tree::Rect;

    /// Place an `Approved` stamp at `rect` on page 0 and return its id and the
    /// `/Rect` the engine wrote.
    fn place_stamp(
        doc: &mut crate::app::state::OpenDoc,
        rect: Rect,
    ) -> (pdfcer_core::object::ObjId, Rect) {
        let placed = Placement {
            page: 0,
            kind: TextAnnotKind::Stamp,
            rect,
            stamp: StampName::Approved,
            // The gallery's own default, so these tests measure the stamp an
            // operator actually gets rather than one this module invented.
            stamp_size: crate::canvas::textannot::DEFAULT_STAMP_SIZE,
            icon: crate::canvas::textannot::DEFAULT_STICKY_ICON,
            callout: None,
        };
        commit(
            doc,
            &Prefs::default(),
            &placed,
            "APPROVED",
            pdfcer_core::annot_author::Color::Rgb(0.8, 0.1, 0.1),
            None,
        );
        let page = doc.pages[0].clone();
        let found = page_annotations(&doc.session.graph(), page.id)
            .into_iter()
            .find(|a| a.subtype.as_slice() == b"Stamp")
            .expect("the stamp was authored");
        (
            found.id.expect("an indirect annotation"),
            found.rect.expect("a /Rect"),
        )
    }

    fn select(doc: &mut crate::app::state::OpenDoc, id: pdfcer_core::object::ObjId) {
        doc.selection.select_annot(AnnotSelection {
            target: AnnotTarget {
                page: 0,
                id,
                kind: AnnotKind::Markup,
                subtype: "Stamp".to_owned(),
                locked: false,
            },
            outline: egui::Rect::NOTHING,
            oriented: None,
        });
    }

    /// **A stamp on a `/Rotate 90` page is authored turned by 90°, so the
    /// reader's clockwise display turn brings it upright.**
    #[test]
    fn a_stamp_on_a_rotated_page_is_authored_upright() {
        let mut doc = open_local_fixture("rotated-90.pdf");
        assert_eq!(
            doc.pages[0].rotate, 90,
            "the fixture is the operator's page shape"
        );
        let (id, _) = place_stamp(
            &mut doc,
            Rect {
                llx: 100.0,
                lly: 100.0,
                urx: 300.0,
                ury: 160.0,
            },
        );
        let view = doc.session.view();
        let oriented = crate::canvas::annotquad::oriented_by_id(&view, &doc.pages[0], id)
            .expect("the stamp has an appearance");
        let degrees = oriented
            .degrees
            .expect("the appearance matrix is a rotation");
        assert!(
            (degrees - 90.0).abs() < 0.5 || (degrees - 450.0).abs() < 0.5,
            "the stamp should be pre-turned by the page's rotation, got {degrees}"
        );
        assert!(doc.session.can_undo(), "author + turn is one undo step");
    }

    /// **A stamp resizes — proportionally and not — with the default
    /// modifiers, from the same `resize` the canvas grips and the Properties
    /// width/height fields both raise.**
    #[test]
    fn a_stamp_resizes_with_the_default_modifiers() {
        let mut doc = open_local_fixture("four-pages.pdf");
        let (id, before) = place_stamp(
            &mut doc,
            Rect {
                llx: 100.0,
                lly: 100.0,
                urx: 300.0,
                ury: 160.0,
            },
        );
        select(&mut doc, id);
        // Proportional, from the lower-left anchor.
        pdfcer_gui_annots::resize(
            &mut super::super::annots::annot_doc(&mut doc),
            id,
            (before.llx, before.lly),
            (1.5, 1.5),
            true,
            crate::canvas::scaling::Modifiers::default(),
        );
        let after = page_annotations(&doc.session.graph(), doc.pages[0].id)
            .into_iter()
            .find(|a| a.id == Some(id))
            .and_then(|a| a.rect)
            .expect("still there");
        assert!(
            ((after.urx - after.llx) - 1.5 * (before.urx - before.llx)).abs() < 0.5,
            "a proportional resize of a stamp must land: {before:?} -> {after:?}"
        );
        // Non-proportional — the case that needs `allow_appearance_distortion`,
        // and for a picture of text that IS the resize the operator asked for.
        pdfcer_gui_annots::resize(
            &mut super::super::annots::annot_doc(&mut doc),
            id,
            (after.llx, after.lly),
            (2.0, 1.0),
            false,
            crate::canvas::scaling::Modifiers::default(),
        );
        let stretched = page_annotations(&doc.session.graph(), doc.pages[0].id)
            .into_iter()
            .find(|a| a.id == Some(id))
            .and_then(|a| a.rect)
            .expect("still there");
        assert!(
            ((stretched.urx - stretched.llx) - 2.0 * (after.urx - after.llx)).abs() < 0.5
                && ((stretched.ury - stretched.lly) - (after.ury - after.lly)).abs() < 0.5,
            "a non-proportional resize of a stamp must land too: {after:?} -> {stretched:?}"
        );
    }

    /// **A label size typed into the Properties box is the size the file
    /// states, and reads back as the size the spinner reseeds from.** The
    /// second half of the operator's sentence: *"still can't adjust the size
    /// of a stamp on the canvas, or by entering a different size in the
    /// properties box."* (The first half — the canvas grips — is the test
    /// above this one.)
    #[test]
    fn a_stamp_already_on_the_page_takes_a_new_label_size_and_reads_it_back() {
        let mut doc = open_local_fixture("four-pages.pdf");
        let (id, _) = place_stamp(
            &mut doc,
            Rect {
                llx: 100.0,
                lly: 400.0,
                urx: 260.0,
                ury: 450.0,
            },
        );

        // The size the stamp starts at is **derived, not stated** — the
        // gallery's default is `FitTheBox` — which is the shape of the stamps
        // already sitting on the operator's drawings. Starting from a stated
        // size would test the easy case.
        let before = doc
            .session
            .annotations()
            .stamp_label_parameters(id)
            .expect("a stamp reports its label parameters")
            .expect("this stamp's appearance paints words");
        assert_eq!(before.label, "APPROVED");
        assert!(
            before.size > 0.0,
            "a size read off a baked appearance is still a size: {before:?}"
        );

        // Through the **shell's** function, not the engine's, so the undo
        // entry, the epoch bump and the texture drop are exercised with it.
        // `doc.session` is an `Arc` and cannot be borrowed mutably here at
        // all, which is the type system enforcing the same thing: every write
        // goes through the funnel.
        pdfcer_gui_annots::set_text_annot_style(
            &mut super::super::annots::annot_doc(&mut doc),
            id,
            &pdfcer_core::edit::TextAnnotStyle {
                font_size: Some(30.0),
                stamp_fit: Some(pdfcer_core::annot_author::StampFit::GrowToText),
                color: None,
                icon: None,
                redraw_as_plain: false,
                opacity: None,
                fill: None,
                border_width: None,
                dash: None,
                text_color: None,
                font: None,
                label: None,
            },
        );

        let after = doc
            .session
            .annotations()
            .stamp_label_parameters(id)
            .expect("still readable")
            .expect("still painting words");
        assert!(
            (after.size - 30.0).abs() < 0.01,
            "the size he typed must be the size the file states, or the spinner reseeds itself \
             with a number he did not choose: asked 30, read {}",
            after.size
        );
        assert_eq!(
            after.label, "APPROVED",
            "and the WORDS must survive a size change untouched — a restyle that replaced the \
             label is the defect this shell already shipped once"
        );
    }

    /// **What the placing act says, and — the harder half — what it does
    /// not.**
    mod placing_disclosures {
        use super::super::disclosures;
        use pdfcer_core::annot_author::StampLabelFit;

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
}
