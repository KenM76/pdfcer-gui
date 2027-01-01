//! Documents the verb tests edit, and the same documents as saved and reopened.

#![cfg(test)]

use std::path::PathBuf;

use pdfcer_core::edit::EditSession;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_model::document::Document;
use pdfcer_model::page_tree;
use pdfcer_model::writer::SaveOptions;

/// `document` as an open one.
pub fn opened(document: Document) -> OpenDoc {
    let pages = page_tree::pages(&document).expect("pages");
    OpenDoc::new("page.pdf".into(), EditSession::new(document), pages)
}

/// The repository fixture `name`, opened.
pub fn fixture(name: &str) -> OpenDoc {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    opened(Document::load(&path).expect("the fixture loads"))
}

/// The document as its saved bytes reopen it.
pub fn reopened(doc: &OpenDoc) -> OpenDoc {
    let bytes = doc
        .session
        .to_incremental_bytes(&SaveOptions::identity())
        .expect("saves");
    opened(Document::from_bytes(bytes.0).expect("reopens"))
}
