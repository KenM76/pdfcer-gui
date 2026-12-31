//! # `actions::resync` — the agreement every edit owes the page vector
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/actions.md`, `fn resync`.

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_model::object::ObjId;

/// **Bring everything stated in page indices back into agreement with the
/// session.** Called by the application's edit funnel after every edit.
pub fn resync(doc: &mut OpenDoc) {
    let before: Vec<(ObjId, u16)> = doc.pages.iter().map(|p| (p.id, p.rotate)).collect();
    let after = match doc.session.pages() {
        Ok(pages) => pages,
        Err(error) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("pages-resync-failed detail={error} kept={}", before.len())
            });
            return;
        }
    };
    let now: Vec<(ObjId, u16)> = after.iter().map(|p| (p.id, p.rotate)).collect();
    // Compared before `doc.pages` is overwritten: the identity sequence is
    // what decides whether an INDEX changed meaning.
    let renumbered = before
        .iter()
        .map(|(id, _)| *id)
        .ne(now.iter().map(|(id, _)| *id));
    let structure_changed = now != before;

    // Replaced on EVERY edit, not only a structural one: a `Page` is a
    // resolved page, and an edit that rewrites `/Contents` keeps its id. See
    // the module doc, "The page vector is replaced on every edit".
    doc.pages = after;
    // Growth fills with the document-wide floor and is not a bump (O74).
    doc.page_epochs.resize(doc.pages.len());
    if !structure_changed {
        return;
    }
    invalidate(doc, renumbered, before.len());
}

/// Drop what a changed page set made wrong: every cached raster, and when an
/// index now names another sheet, every per-page revision, the selections and
/// the view's page.
fn invalidate(doc: &mut OpenDoc, renumbered: bool, was: usize) {
    let page_count = doc.pages.len();
    // Keyed on page index, so cleared wholesale; the strip refills from the
    // visible set on the next frame.
    doc.strip_rasters.clear();
    doc.page_epochs.bump_structure();
    // The current page's raster is a picture of a different sheet now; after
    // a content edit `vector_edit` keeps it instead, as an older picture of
    // the same sheet.
    doc.page_texture = None;

    if renumbered {
        // Page n is a different sheet: a thumbnail whose epoch matches page
        // n's counter would be the wrong drawing (O74).
        doc.page_epochs.bump_all();
        // Both selections name objects on a page index; cleared rather than
        // remapped (see the module doc's table).
        doc.selection.clear();
        doc.text_selection = None;
        // The page in view may no longer exist; `go_to_page` clamps, and
        // `tracked_page` follows so the strip does not read the clamp as a
        // navigation and scroll.
        doc.view.go_to_page(doc.view.page_index, page_count);
        doc.tracked_page = doc.view.page_index;
    }

    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "pages-resync was={was} now={page_count} renumbered={} page={} epoch={}",
            u8::from(renumbered),
            doc.view.page_index + 1,
            doc.edit_epoch,
        )
    });
}
