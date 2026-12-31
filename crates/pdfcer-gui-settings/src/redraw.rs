//! Makes every picture of an open document stale after its settings changed.
//!
//! The page on screen keeps its old picture until the new one lands.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/redraw.md`.

use pdfcer_gui_base::opendoc::OpenDoc;

/// Have every page of `doc` drawn again under the settings it now holds.
///
/// A render already running was started under the previous settings and
/// carries the same key as its successor, so it is stopped first.
pub fn every_page(doc: &mut OpenDoc) {
    doc.render_worker.cancel_and_wait();
    doc.page_epochs.bump_all();
    doc.strip_rasters.clear();
}
