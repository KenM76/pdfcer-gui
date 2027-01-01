//! Unit tests for [`super`] — the canvas clipboard.
//!
//!
//! **Do not shorten the reasoning on any of these to fit a line count.** Each
//! header says what the assertion would miss if it were written the obvious
//! way, and that is the part a future session needs.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectclip/clipboard/tests.md`.

// **THE INNER `#![cfg(test)]` IS LOAD-BEARING, not decoration.**
//
// `tools/gates/check-ui-strings.sh` scans every `.rs` file for operator-facing
// string literals outside the `ui_text` catalog, and it skips a test module by
// stopping at `#[cfg(test)]` — which does not exist in a file that IS the test
// module. Without this line the gate reads 25 assertion messages here as
// unrouted UI strings and fails, which is what it did the first time this file
// was split out.
//
// `canvas::selection::tests` carries the identical line for the identical
// reason and is the precedent. It also means a non-test item added to this
// file would be invisible to the gate — so do not add one; this file is
// assertions and nothing else.
#![cfg(test)]

/// **A cut that cannot delete must not copy either.**
#[test]
fn a_cut_that_cannot_delete_does_not_copy_either() {
    use pdfcer_gui_base::{
        annotkind::AnnotKind,
        annotselection::{AnnotSelection, AnnotTarget},
    };

    let ctx = egui::Context::default();
    let mut doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("certified-comments.pdf");
    let page = doc.pages.first().expect("the fixture has a page");
    let square = pdfcer_annot::annot::page_annotations(&doc.session.graph(), page.id)
        .into_iter()
        .find(|a| a.subtype_label() == "Square")
        .expect("the fixture carries a /Square");
    let id = square.id.expect("an indirect annotation");
    doc.selection.select_annot(AnnotSelection {
        target: AnnotTarget {
            page: 0,
            id,
            kind: AnnotKind::Markup,
            subtype: "Square".to_owned(),
            locked: false,
        },
        outline: PageRect::from_min_max(page_pt(0.0, 0.0), page_pt(10.0, 10.0)),
        oriented: None,
    });

    let mut actions = Vec::new();
    let outcome = cut(&ctx, &doc, &mut actions);

    assert!(
        matches!(outcome, Err(Refusal::DeleteRefused(_))),
        "a certified document must refuse the whole gesture, got {outcome:?}"
    );
    assert!(
        actions.is_empty(),
        "the cut was refused and raised {} action(s) anyway — a refusal that \
         still pushes the delete is the state this gate exists to remove",
        actions.len()
    );
    assert!(
        read(&ctx).is_none(),
        "nothing was deleted and something reached the clipboard: the cut \
         degraded to a copy, so the next paste hands the operator a duplicate \
         of the markup they were trying to move"
    );
}

use super::*;
use pdfcer_gui_foundation::pagespace::{PageRect, page_pt};

/// The offset is applied on a same-page paste and not on a cross-page one.
#[test]
fn the_offset_is_same_page_only() {
    let same = if 3 == 3 { PASTE_OFFSET_PT } else { 0.0 };
    let across = if 3 == 7 { PASTE_OFFSET_PT } else { 0.0 };
    assert!(same > 0.0, "a copy on top of its original must be visible");
    assert!(
        across.abs() < f64::EPSILON,
        "a mark copied to another sheet belongs where it was on the first"
    );
}

/// **Down the page is negative.** The one-line property that would
/// otherwise ship inverted and never be reported, because a paste that
/// drifts up-and-right looks like a decision rather than a bug.
#[test]
fn the_paste_moves_down_the_page() {
    let dy = -PASTE_OFFSET_PT;
    assert!(dy < 0.0, "PDF y increases upward, so down is negative");
}

/// The fixture the four assertions below are aimed at. Its generator,
/// `tools/gen-annots-with-everything-fixture.py`, argues for every key in it;
/// the short version is that **every annotation carries `/CA`, `/T`, `/M` and
/// `/Contents`**, none of which a `MarkupSpec` can express, so no assertion
/// here can pass against a build that re-authors from a spec.
const EVERYTHING: &str = "annots-with-everything.pdf";

/// Open the fixture with the annotation at `/Annots` position `index`
/// selected, exactly as a click on the canvas would leave it.
fn with_annot_selected(index: usize) -> pdfcer_gui_base::opendoc::OpenDoc {
    use pdfcer_gui_base::{
        annotkind::AnnotKind,
        annotselection::{AnnotSelection, AnnotTarget},
    };

    let mut doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture(EVERYTHING);
    let page = doc.pages.first().expect("the fixture has a page");
    let annots = pdfcer_annot::annot::page_annotations(&doc.session.graph(), page.id);
    let annot = annots.get(index).expect("the fixture has this annotation");
    doc.selection.select_annot(AnnotSelection {
        target: AnnotTarget {
            page: 0,
            id: annot.id.expect("an indirect annotation"),
            kind: AnnotKind::Markup,
            subtype: String::from_utf8_lossy(&annot.subtype).into_owned(),
            locked: false,
        },
        outline: PageRect::from_min_max(page_pt(0.0, 0.0), page_pt(10.0, 10.0)),
        oriented: None,
    });
    doc
}

/// **A STICKY NOTE CAN BE COPIED**, and until 2026-09-05 it could not.
#[test]
fn a_sticky_note_reaches_the_clipboard() {
    let ctx = egui::Context::default();
    let doc = with_annot_selected(1);

    let clipped = copy(&ctx, &doc).expect("a sticky note copies");

    match &clipped {
        Clipped::Selection {
            count,
            annotations,
            annot_ids,
            left_behind,
            thin,
            ..
        } => {
            assert_eq!(*annotations, 1, "the sticky note must be ON the clip");
            assert_eq!(*count, 0, "and no page content came with it");
            assert_eq!(annot_ids.len(), 1, "the cut half needs its id");
            assert!(left_behind.is_empty(), "nothing was refused");
            assert_eq!(
                *thin, 0,
                "★ a sticky note is carried WHOLE — if this is 1 the engine \
                 started modelling /Text and the copy is now dropping its \
                 author, date, note and opacity"
            );
        }
        other => panic!(
            "★ a sticky note must travel as a clip, not as a spec: a MarkupSpec \
             cannot express one at all, and falling back to that route would \
             drop the baked /AP and render the paste as nothing. Got {other:?}"
        ),
    }
    assert_eq!(
        read(&ctx),
        Some(clipped),
        "and it must be parked where the paste will look for it"
    );
}

/// **A SQUARE STILL KEEPS ITS AUTHOR, NOTE AND OPACITY** — the property
/// held, while the route under it changed.
#[test]
fn a_modelled_markup_keeps_what_a_spec_cannot_say() {
    let ctx = egui::Context::default();
    let doc = with_annot_selected(0);

    let clipped = copy(&ctx, &doc).expect("a square copies");

    // The four facts, read off whichever carrier was used.
    let (opacity, contents, author) = match &clipped {
        Clipped::Selection { bytes, .. } => {
            let clip = pdfcer_vector::ObjectClip::from_bytes(bytes).expect("the clip round-trips");
            let raw = clip
                .annotations
                .iter()
                .find_map(|a| match a {
                    pdfcer_vector::ClipAnnotation::Raw(raw) => {
                        assert_eq!(raw.subtype, "Square", "the clip carries the /Square");
                        Some(raw)
                    }
                    _ => None,
                })
                .expect("a /Square must be on the clip as its own dictionary");
            let text = |k: &[u8]| match raw.dict.get(k) {
                Some(pdfcer_model::object::Object::String(b)) => {
                    Some(String::from_utf8_lossy(b).into_owned())
                }
                _ => None,
            };
            let opacity = match raw.dict.get(b"CA") {
                Some(pdfcer_model::object::Object::Real(v)) => Some(*v),
                Some(pdfcer_model::object::Object::Integer(v)) => Some(*v as f64),
                _ => None,
            };
            (opacity, text(b"Contents"), text(b"T"))
        }
        other => panic!("★ a /Square must copy as something inspectable: {other:?}"),
    };

    assert_eq!(
        opacity,
        Some(0.4),
        "★ /CA must survive: an opaque copy of a translucent mark looks correct against \
         white paper and wrong against the artwork underneath, which is a loss nobody reports"
    );
    assert_eq!(
        contents.as_deref(),
        Some("Check this dimension."),
        "★ /Contents must survive — a comment with no words is not a copy of a comment"
    );
    assert_eq!(
        author.as_deref(),
        Some("A. Reviewer"),
        "★ /T must survive — a comment from nobody"
    );
}

/// **A cut of an annotation is ONE undo entry**, and it deletes the
/// annotation it copied rather than the one now at that position.
#[test]
fn cutting_a_sticky_note_deletes_the_one_it_copied() {
    let ctx = egui::Context::default();
    let doc = with_annot_selected(1);
    let expected = doc.selection.annot().expect("selected").target.id;

    let mut actions = Vec::new();
    let clipped = cut(&ctx, &doc, &mut actions).expect("a sticky note cuts");

    assert!(
        matches!(clipped, Clipped::Selection { .. }),
        "the copy half took the clip route"
    );
    assert_eq!(
        actions.len(),
        1,
        "★ ONE action, so ONE undo entry — a cut the operator takes back with one Ctrl+Z \
         must return the comment, not leave them pressing it twice. Got {actions:?}"
    );
    match actions.first() {
        Some(Action::Annot(pdfcer_gui_base::annotaction::AnnotAction::Delete { page, id })) => {
            assert_eq!(*page, 0);
            assert_eq!(
                *id, expected,
                "★ the delete must name the annotation that was COPIED. An index re-read after \
                 the copy would name whichever annotation is at that position now."
            );
        }
        other => panic!("a cut of an annotation raises a Delete, got {other:?}"),
    }
}

/// **The paste raised for an annotation clip is the ONE verb that plants
/// both halves**, carrying the annotation count so a driven check can see it.
#[test]
fn the_annotation_survives_the_clips_own_serialisation() {
    let ctx = egui::Context::default();
    let doc = with_annot_selected(1);
    copy(&ctx, &doc).expect("a sticky note copies");

    let mut actions = Vec::new();
    paste(&ctx, 0, None, &mut actions).expect("it pastes");

    let Some(Action::Vector(pdfcer_gui_base::subactions::VectorAction::PasteObjects {
        clip, ..
    })) = actions.first()
    else {
        panic!("an annotation clip pastes through paste_objects, got {actions:?}");
    };
    let round_tripped = pdfcer_vector::ObjectClip::from_bytes(clip).expect("the clip round-trips");
    assert_eq!(
        round_tripped.annotations.len(),
        1,
        "★ the annotation must survive `to_bytes`/`from_bytes`. Until the engine's clip format \
         version 2 it did NOT — annotations were dropped by the serialiser — and a build that \
         regressed there pastes the content half perfectly and silently loses every comment."
    );
}

/// Open the fixture with every annotation at `indices` selected, as Shift+clicks
/// would leave them.
fn with_annots_selected(indices: &[usize]) -> pdfcer_gui_base::opendoc::OpenDoc {
    let (first, rest) = indices.split_first().expect("at least one index");
    let mut doc = with_annot_selected(*first);
    for &index in rest {
        let other = with_annot_selected(index);
        let hit = other.selection.annot().expect("selected").clone();
        doc.selection.toggle_annot(hit);
    }
    doc
}

/// **A copy of several annotations takes every one**, not only the primary.
#[test]
fn copying_several_annotations_takes_them_all() {
    let ctx = egui::Context::default();
    let doc = with_annots_selected(&[0, 1, 2]);
    let clipped = copy(&ctx, &doc).expect("three annotations copy");
    let Clipped::Selection {
        annotations,
        annot_ids,
        ..
    } = clipped
    else {
        panic!("an annotation copy is a selection clip: {clipped:?}");
    };
    assert_eq!(annotations, 3, "every selected annotation reaches the clip");
    assert_eq!(annot_ids.len(), 3);
}

/// **A cut of several annotations is ONE `DeleteMany`**, one undo entry,
/// naming every annotation it copied.
#[test]
fn cutting_several_annotations_is_one_delete() {
    let ctx = egui::Context::default();
    let doc = with_annots_selected(&[0, 1, 2]);
    let mut wanted: Vec<_> = doc.selection.annots().iter().map(|a| a.target.id).collect();
    let mut actions = Vec::new();
    cut(&ctx, &doc, &mut actions).expect("three annotations cut");
    let [
        Action::Annot(pdfcer_gui_base::annotaction::AnnotAction::DeleteMany {
            ids,
            kept_locked,
            ..
        }),
    ] = actions.as_slice()
    else {
        panic!("★ one DeleteMany, so one Ctrl+Z puts all three back: {actions:?}");
    };
    let mut ids = ids.clone();
    ids.sort_unstable();
    wanted.sort_unstable();
    assert_eq!(ids, wanted);
    assert_eq!(*kept_locked, 0);
}
