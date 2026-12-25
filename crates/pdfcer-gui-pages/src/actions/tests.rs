use super::verbs::delete_disclosures;
use super::*;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::opendoc::fixtures::{FOUR_PAGES, open_fixture};
use pdfcer_model::object::ObjId;

/// Apply one engine verb to a fixture, the way `vector_edit` does.
fn edit(doc: &mut OpenDoc, verb: impl FnOnce(&mut EditSession)) {
    let session = std::sync::Arc::get_mut(&mut doc.session)
        .expect("nothing else holds the session in a test");
    verb(session);
    doc.edit_epoch = doc.edit_epoch.wrapping_add(1);
    resync(doc);
}

/// Put one object on `page` into the canvas selection.
fn select_object_on(doc: &mut OpenDoc, page: usize) {
    use pdfcer_gui_base::objectprovider::TargetId;
    doc.selection.marquee(page, &[TargetId::Object(0)], false);
}

/// **A merge that brings layers says so.** The count is the engine's;
/// this pins that the receipt reads it.
#[test]
fn merging_a_layered_file_names_its_layers() {
    let mut doc = open_fixture(FOUR_PAGES);
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/layered-drawing.pdf");
    let source = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
    let view = source.view();
    let mut notes = Vec::new();
    edit(&mut doc, |s| {
        let outcome = s
            .page_ops_mut()
            .merge_document(&view, pdfcer_core::pageops::InsertPosition::End)
            .expect("a plain merge succeeds");
        assert!(outcome.layers_merged > 0, "{outcome:?}");
        notes = crate::text::pages::merged(&outcome);
    });
    assert!(
        notes.iter().any(|n| n.contains("layer(s) came across")),
        "{notes:?}"
    );
}

/// **A merge from a tagged file says its tags stayed behind.** The flag
/// is the engine's; this pins that the receipt reads it.
#[test]
fn merging_a_tagged_file_says_its_tags_stayed_behind() {
    let mut doc = open_fixture(FOUR_PAGES);
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/tagged-report.pdf");
    let source = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
    let view = source.view();
    let mut notes = Vec::new();
    edit(&mut doc, |s| {
        let outcome = s
            .page_ops_mut()
            .merge_document(&view, pdfcer_core::pageops::InsertPosition::End)
            .expect("a plain merge succeeds");
        assert!(outcome.source_tags_dropped, "{outcome:?}");
        notes = crate::text::pages::merged(&outcome);
    });
    assert!(
        notes.iter().any(|n| n.contains("came from a tagged PDF")),
        "{notes:?}"
    );
}

/// **A delete shortens the page vector, and the view follows it.**
#[test]
fn a_delete_shortens_the_page_vector_and_clamps_the_view() {
    let mut doc = open_fixture(FOUR_PAGES);
    assert_eq!(doc.pages.len(), 4, "the fixture must have four pages");
    doc.view.page_index = 3;

    edit(&mut doc, |s| {
        s.page_ops_mut()
            .delete_pages(&[2, 3])
            .expect("two of four pages may go");
    });

    assert_eq!(doc.pages.len(), 2, "the page vector must follow the delete");
    assert_eq!(
        doc.view.page_index, 1,
        "the operator was on page 4, which no longer exists; the view must land on the \
         last page that does rather than pointing past the end"
    );
    assert_eq!(
        doc.tracked_page, doc.view.page_index,
        "a clamp the canvas reads as a NAVIGATION scrolls the strip for a reason the \
         operator did not cause"
    );
}

/// **A delete clears the canvas selection, because its page index now
/// names a different sheet.**
#[test]
fn a_delete_clears_the_canvas_selection() {
    let mut doc = open_fixture(FOUR_PAGES);
    select_object_on(&mut doc, 2);
    assert!(!doc.selection.is_empty(), "the fixture selection must take");

    edit(&mut doc, |s| {
        s.page_ops_mut()
            .delete_pages(&[0])
            .expect("one of four pages may go");
    });

    assert!(
        doc.selection.is_empty(),
        "the selection named an object on page 3, and page 3 is now the sheet that was \
         page 4 — the entry survives as a pointer at something nobody chose"
    );
}

/// **A reorder renumbers without shortening, and is treated as such.**
#[test]
fn a_reorder_renumbers_and_clears_the_canvas_selection() {
    let mut doc = open_fixture(FOUR_PAGES);
    let before: Vec<ObjId> = doc.pages.iter().map(|p| p.id).collect();
    select_object_on(&mut doc, 0);

    edit(&mut doc, |s| {
        s.page_ops_mut()
            .reorder_pages(&[1, 0, 2, 3])
            .expect("a legal permutation");
    });

    assert_eq!(doc.pages.len(), 4, "a reorder removes nothing");
    let after: Vec<ObjId> = doc.pages.iter().map(|p| p.id).collect();
    assert_ne!(
        before, after,
        "the page vector still describes the old order, so every index in the application \
         now names the wrong sheet"
    );
    assert_eq!(after[0], before[1], "page 2 must have moved to position 1");
    assert!(
        doc.selection.is_empty(),
        "the selection's page index survived a permutation of the pages"
    );
}

/// **A rotation is NOT a renumbering, and the selection survives it.**
#[test]
fn a_rotation_refreshes_the_pages_without_clearing_the_selection() {
    let mut doc = open_fixture(FOUR_PAGES);
    let before = doc.pages[1].rotate;
    select_object_on(&mut doc, 1);

    edit(&mut doc, |s| {
        s.page_ops_mut()
            .rotate_pages(&[1], 90)
            .expect("a quarter turn is legal");
    });

    assert_eq!(
        doc.pages[1].rotate,
        (before + 90) % 360,
        "the page vector still carries the old rotation, so the canvas would keep drawing \
         the sheet the way it was"
    );
    assert!(
        !doc.selection.is_empty(),
        "a rotation adds and removes no operator, so nothing renumbered and there was \
         nothing to clear"
    );
    assert_eq!(doc.pages.len(), 4);
}

/// An edit that touches no page leaves the vector alone and the selection
/// with it.
#[test]
fn an_edit_that_changes_no_page_resyncs_nothing() {
    let mut doc = open_fixture(FOUR_PAGES);
    select_object_on(&mut doc, 0);
    let before: Vec<ObjId> = doc.pages.iter().map(|p| p.id).collect();

    edit(&mut doc, |_| {});

    assert_eq!(doc.pages.iter().map(|p| p.id).collect::<Vec<_>>(), before);
    assert!(!doc.selection.is_empty());
}

/// A delete with nothing to disclose produces **no** sentence, and one with
/// something to disclose produces one per fact.
#[test]
fn a_delete_discloses_one_sentence_per_broken_thing() {
    let mut dangling = pdfcer_core::pageops::DanglingReport::default();
    assert!(
        delete_disclosures(&dangling, 0).is_empty(),
        "a clean delete owes rule 4 nothing"
    );

    dangling.outline_items = 3;
    dangling.page_labels_stale = true;
    let notes = delete_disclosures(&dangling, 0);
    assert_eq!(
        notes.len(),
        2,
        "one sentence per fact, and no more: {notes:?}"
    );
    assert!(
        notes[0].contains('3'),
        "the count must reach the operator: {notes:?}"
    );
    assert!(
        notes.iter().all(|n| n.ends_with('.')),
        "these are prose and take a full stop, per the catalog's conventions: {notes:?}"
    );
}
