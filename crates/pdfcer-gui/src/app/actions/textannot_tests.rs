//! The two stamp properties the operator asked for by name: *"the text
//! comes out vertical"* on a `/Rotate 90` page, and *"still can't adjust
//! the size of a stamp on the canvas, or by entering a different size in
//! the properties box"*. Both routes end in
//! [`pdfcer_gui_annots::resize`] / [`pdfcer_gui_annots::textannot::commit`], so both are unit
//! tests over those functions with a real document — no window, no
//! pointer; the driven check is owed separately.

use pdfcer_gui_annots::textannot::{Placement, commit};

use crate::app::prefs::Prefs;
use crate::app::state::open_local_fixture;
use pdfcer_annot::annot::page_annotations;
use pdfcer_forms::annot_author::StampName;
use pdfcer_gui_base::wordmarkup::TextAnnotKind;
use pdfcer_gui_base::{
    annotkind::AnnotKind,
    annotselection::{AnnotSelection, AnnotTarget},
};
use pdfcer_model::page_tree::Rect;

/// Place an `Approved` stamp at `rect` on page 0 and return its id and the
/// `/Rect` the engine wrote.
fn place_stamp(
    doc: &mut crate::app::state::OpenDoc,
    rect: Rect,
) -> (pdfcer_model::object::ObjId, Rect) {
    let placed = Placement {
        page: 0,
        kind: TextAnnotKind::Stamp,
        rect,
        stamp: StampName::Approved,
        // The gallery's own default, so these tests measure the stamp an
        // operator actually gets rather than one this module invented.
        stamp_size: pdfcer_gui_base::wordmarkup::DEFAULT_STAMP_SIZE,
        icon: pdfcer_gui_base::wordmarkup::DEFAULT_STICKY_ICON,
        callout: None,
    };
    commit(
        &mut super::annots::annot_doc(doc),
        &Prefs::default(),
        &placed,
        "APPROVED",
        pdfcer_forms::annot_author::Color::Rgb(0.8, 0.1, 0.1),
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

fn select(doc: &mut crate::app::state::OpenDoc, id: pdfcer_model::object::ObjId) {
    doc.selection.select_annot(AnnotSelection {
        target: AnnotTarget {
            page: 0,
            id,
            kind: AnnotKind::Markup,
            subtype: "Stamp".to_owned(),
            locked: false,
        },
        outline: egui::Rect::NOTHING.into(),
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
    let oriented = pdfcer_gui_base::annotquad::oriented_by_id(&view, &doc.pages[0], id)
        .expect("the stamp has an appearance");
    let degrees = oriented
        .degrees
        .expect("the appearance matrix is a rotation");
    assert!(
        (degrees - 90.0).abs() < 0.5 || (degrees - 450.0).abs() < 0.5,
        "the stamp should be pre-turned by the page's rotation, got {degrees}"
    );
    assert!(
        doc.session.history().can_undo(),
        "author + turn is one undo step"
    );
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
        &mut super::annots::annot_doc(&mut doc),
        id,
        (before.llx, before.lly),
        (1.5, 1.5),
        true,
        pdfcer_gui_base::scaling::Modifiers::default(),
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
        &mut super::annots::annot_doc(&mut doc),
        id,
        (after.llx, after.lly),
        (2.0, 1.0),
        false,
        pdfcer_gui_base::scaling::Modifiers::default(),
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
        &mut super::annots::annot_doc(&mut doc),
        id,
        &pdfcer_forms::annot_author::restyle::TextAnnotStyle {
            font_size: Some(30.0),
            stamp_fit: Some(pdfcer_forms::annot_author::StampFit::GrowToText),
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
