//! A real page for the tests that need one: the first page of the engine's
//! four-page fixture.

use std::path::PathBuf;

use pdfcer_model::document::Document;
use pdfcer_model::page_tree::Page;

/// The first page of the engine's `pageops/four-pages.pdf`.
pub(crate) fn four_pages_first() -> Page {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../pdfcer/fixtures/synthetic/pageops/four-pages.pdf");
    let doc = Document::load(&path)
        .unwrap_or_else(|e| panic!("the engine fixture {} does not load: {e}", path.display()));
    pdfcer_model::page_tree::pages(&doc)
        .expect("a page tree")
        .swap_remove(0)
}
