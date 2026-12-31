//! # `actions::crossdoc` — pages dragged out of one open document and
//! into another
//!
//! Contract: [`insert_from_open_document`] copies `pages` of the document in
//! tab position `source_slot` into the active one at `position`, through the
//! same insert an Insert-from-file runs. With `take`, and only once the insert
//! landed, it deletes them from the source through the host's funnel and files
//! one disclosure under the TARGET's epoch: the move's sentence, then what the
//! removal broke in the source.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/actions/crossdoc.md`.

use pdfcer_gui_base::editdisclosure::{EditDisclosure, record_edit_disclosure};
use pdfcer_gui_base::opendoc::Status;

use super::host::{Host, PageDoc, vector_edit};
use super::{PagePolicy, delete, insert_from_view};

/// The application's open documents, as the move reads and edits them.
///
/// `parked` holds the documents in tab order with the active one removed, so
/// every slot above `active_slot` is one place earlier in it.
pub struct OpenDocs<'a> {
    /// The tab position of the document on screen.
    pub active_slot: usize,
    /// The other open documents.
    pub parked: &'a mut [Status],
    /// The document on screen.
    pub status: &'a mut Status,
}

impl OpenDocs<'_> {
    /// The `parked` index of tab position `slot`, which is not `slot`.
    const fn parked_index(&self, slot: usize) -> usize {
        if slot < self.active_slot {
            slot
        } else {
            slot.wrapping_sub(1)
        }
    }
}

/// `Action::InsertPagesFromOpenDocument` — copy `pages` out of the document
/// in tab position `source_slot` into the active one at `position`; with
/// `take`, remove them from the source afterwards.
pub fn insert_from_open_document(
    docs: OpenDocs<'_>,
    host: Host,
    policy: PagePolicy,
    source_slot: usize,
    pages: &[usize],
    position: pdfcer_pageops::InsertPosition,
    take: bool,
) {
    if source_slot == docs.active_slot {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-drop-refused slot={source_slot} reason=same-document"
            )
        });
        return;
    }
    let parked_index = docs.parked_index(source_slot);
    let Some(Status::Open(source)) = docs.parked.get(parked_index) else {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-drop-refused slot={source_slot} reason=source-not-open"
            )
        });
        return;
    };
    let view = source.session.view();
    let source_path = source.path.clone();
    let Status::Open(target) = &mut *docs.status else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "page-drop-refused reason=no-target".to_owned()
        });
        return;
    };
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "page-drop from={source_path:?} pages={} into={:?} position={position:?}",
            pages.len(),
            target.path,
        )
    });
    let inserted = insert_from_view(
        &mut PageDoc::new(target, host),
        &view,
        pages,
        position,
        policy.labels,
    );
    if !take || inserted == 0 {
        return;
    }
    // The move's sentence is stamped with the TARGET's revision: the status
    // bar draws only the active document's disclosure.
    let target_epoch = target.edit_epoch;
    let source_label = pdfcer_gui_pages::text::doctabs::tab_label(&source_path, false);
    take_pages_from(
        docs,
        host,
        policy,
        source_slot,
        pages,
        target_epoch,
        &source_label,
    );
}

/// The second half of a move: remove the pages from the document they came
/// from, now that the first half has happened.
fn take_pages_from(
    docs: OpenDocs<'_>,
    host: Host,
    policy: PagePolicy,
    source_slot: usize,
    pages: &[usize],
    target_epoch: u64,
    source_label: &str,
) {
    let parked_index = docs.parked_index(source_slot);
    let Some(Status::Open(source)) = docs.parked.get_mut(parked_index) else {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-move-take-refused slot={source_slot} reason=source-not-open"
            )
        });
        return;
    };
    let before = source.pages.len();
    // The source's own disclosures (outline items, links and labels the
    // removal broke) are captured here and re-filed under the target's epoch:
    // filed against the parked source, nobody would ever see them.
    let mut source_notes: Vec<String> = Vec::new();
    // Through the funnel on the SOURCE, so its render worker is cancelled,
    // its epoch bumped and its kept rasters resynced.
    vector_edit(
        &mut PageDoc::new(source, host),
        "page-move-take",
        0,
        pages.len(),
        |session| {
            let outcome = delete(session, pages, policy);
            if let Ok(notes) = &outcome {
                source_notes.clone_from(notes);
            }
            outcome
        },
    );
    let removed = before.saturating_sub(source.pages.len());
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "page-move-took slot={source_slot} asked={} removed={removed}",
            pages.len()
        )
    });
    // Decided by what happened: `removed == 0` means the pages are now in both
    // documents, which the operator must not discover by counting.
    let mut notes = vec![if removed == 0 {
        pdfcer_gui_pages::text::doctabs::move_left_the_source_alone(source_label)
    } else {
        pdfcer_gui_pages::text::doctabs::moved_out_of(removed, source_label)
    }];
    notes.extend(source_notes);
    record_edit_disclosure(Some(EditDisclosure {
        epoch: target_epoch,
        notes,
    }));
}
