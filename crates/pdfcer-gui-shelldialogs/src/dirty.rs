//! # `dirty` — whether a document has a file and edits not yet on disk
//!
//! The one answer every close, save and hand-off asks; `pdfcer-gui`
//! re-exports it at `app::save`.

use pdfcer_gui_base::opendoc::OpenDoc;

/// **Does the active document have a real file behind it?**
#[must_use]
pub fn has_a_file(doc: &OpenDoc) -> bool {
    doc.path.is_file()
}

/// **Does this document have edits that are not on disk?** — the one
/// question, in the one place. Edits that arrived from another window count
/// until the document is saved, though the session here never made them.
#[must_use]
pub fn has_unsaved_edits(doc: &OpenDoc) -> bool {
    doc.carried_edits > 0
        || ((doc.session.history().is_modified()
            || doc.session.redaction().has_pending_redaction())
            && doc.edit_epoch != doc.saved_epoch)
}

/// How many edits are not on disk: those made here since the last save, and
/// those that arrived from another window.
#[must_use]
pub fn unsaved_edit_count(doc: &OpenDoc) -> u64 {
    doc.edit_epoch
        .saturating_sub(doc.saved_epoch)
        .saturating_add(doc.carried_edits)
}
