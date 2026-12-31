//! # `actions` — the page verbs, and the resync a structural edit owes
//!
//! Every [`PageAction`] is applied here against a [`PageDoc`]: the open
//! document plus the [`Host`] `pdfcer-gui` names once (its edit funnel, its
//! Extract body, its same-file test). The Pages panel's picks are passed in
//! as a [`PageSelection`], because what an edit does to them differs per verb.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/actions.md`.

pub mod crossdoc;
mod extract;
pub mod host;
pub mod importtext;
mod insertblank;
pub mod merge;
mod pageinsert;
pub mod pagesize;
pub mod pagestamp;
mod resync;
pub mod split;
mod verbs;
mod whitemargins;

use pdfcer_core::edit::EditSession;
use pdfcer_gui_base::editdisclosure::record_note;
use pdfcer_gui_pagescope::pageselection::PageSelection;
use pdfcer_gui_prefs::prefs::PageLabelPolicy;

pub(crate) use host::vector_edit;
pub use host::{Host, PageDoc, Pick, Refused, SavePick};
pub use pageinsert::{insert_from_file, insert_from_view};
use pdfcer_gui_base::subactions::PageAction;
pub use resync::resync;
pub use verbs::{PagePolicy, delete, merge_into, reorder, rotate, trace_labels};

/// Apply one page verb, and do what it owes the Pages panel's picks.
pub fn apply(
    doc: &mut PageDoc<'_>,
    selection: &mut PageSelection,
    action: PageAction,
    policy: PagePolicy,
) {
    match action {
        PageAction::RotatePages { pages, delta } => {
            each(doc, "rotate-pages", &pages, |s| rotate(s, &pages, delta));
        }
        // Three distinct trace names: `vector_edit` publishes this label and
        // `pagesize` publishes `page-size-sheet` and `page-size-applied`.
        PageAction::SetPageSize { pages, rect } => {
            each(doc, "page-size-changed", &pages, |s| {
                pagesize::set(s, &pages, rect)
            });
        }
        PageAction::ScalePages { pages, request } => {
            each(doc, "page-scaled", &pages, |s| {
                pagesize::scale(s, &pages, &request)
            });
        }
        PageAction::StampBates { stamp, first } => {
            stamped(doc, "bates-stamped", stamp.pages.as_deref(), |s| {
                pagesize::bates(s, &stamp, first)
            });
        }
        PageAction::StampRunningText { stamp } => {
            stamped(doc, "running-stamped", stamp.pages.as_deref(), |s| {
                pagestamp::running_text(s, &stamp)
            });
        }
        PageAction::AddPrinterMarks { marks } => {
            stamped(doc, "printer-marks", marks.pages.as_deref(), |s| {
                pagestamp::printer_marks(s, &marks)
            });
        }
        PageAction::RemoveBates { pages } => {
            stamped(doc, "bates-removed", pages.as_deref(), |s| {
                pagesize::remove_bates(s, pages.as_deref())
            });
        }
        PageAction::SetLabels {
            first,
            last,
            format,
        } => {
            vector_edit(doc, "page-labels-set", first, last + 1 - first, |session| {
                session
                    .page_ops_mut()
                    .set_page_labels(first, last, &format)
                    .map(|ranges| vec![crate::text::labels::applied(first, last, ranges)])
            });
        }
        PageAction::ClearLabels => clear_labels(doc),
        PageAction::RemoveWhiteMargins { pages, margin_mm } => {
            whitemargins::apply(doc, &pages, margin_mm);
        }
        PageAction::SetPageBoxes { edits } => {
            if let Some(first) = edits.first().map(|e| e.page_index) {
                vector_edit(doc, "page-crop-changed", first, edits.len(), |s| {
                    pagesize::crop(s, &edits)
                });
            }
        }
        other => structure(doc, selection, other, policy),
    }
}

/// The verbs that add, remove, reorder or write out whole pages.
fn structure(
    doc: &mut PageDoc<'_>,
    selection: &mut PageSelection,
    action: PageAction,
    policy: PagePolicy,
) {
    match action {
        PageAction::PastePages { bytes, after } => paste(doc, bytes, after, policy.labels),
        PageAction::DeletePages { pages } => delete_arm(doc, selection, &pages, policy),
        PageAction::ReorderPages { order } => reorder_arm(doc, selection, &order, policy.labels),
        PageAction::MergeIntoDocument { path } => merge_into(doc, &path),
        PageAction::InsertPagesFromFile {
            path,
            pages,
            position,
        } => {
            insert_from_file(doc, &path, &pages, position, policy.labels);
        }
        PageAction::InsertBlankPages {
            width_pt,
            height_pt,
            count,
            position,
        } => {
            insertblank::insert_blank(doc, (width_pt, height_pt), count, position, policy.labels);
        }
        PageAction::ExtractPages {
            pages,
            labels,
            delete_after,
        } => {
            let host = doc.host();
            let written = extract::extract(doc, host, &pages, labels, policy.separations);
            if written && delete_after {
                delete_arm(doc, selection, &pages, policy);
            }
        }
        PageAction::SplitDocument(request) => {
            let same_file = doc.host().same_file;
            split::split(doc, &request, policy.separations, same_file);
        }
        // Routed by `apply` before it reaches here.
        PageAction::RotatePages { .. }
        | PageAction::SetPageSize { .. }
        | PageAction::ScalePages { .. }
        | PageAction::StampBates { .. }
        | PageAction::StampRunningText { .. }
        | PageAction::AddPrinterMarks { .. }
        | PageAction::RemoveBates { .. }
        | PageAction::SetLabels { .. }
        | PageAction::ClearLabels
        | PageAction::RemoveWhiteMargins { .. }
        | PageAction::SetPageBoxes { .. } => {}
    }
}

/// One edit over `pages`, traced on the first; nothing when none is named,
/// so a pressed control never records an empty command.
fn each<E: Into<Refused>>(
    doc: &mut PageDoc<'_>,
    label: &str,
    pages: &[usize],
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    if let Some(&first) = pages.first() {
        vector_edit(doc, label, first, pages.len(), edit);
    }
}

/// One edit over `pages`, where `None` means every page.
fn stamped<E: Into<Refused>>(
    doc: &mut PageDoc<'_>,
    label: &str,
    pages: Option<&[usize]>,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, E>,
) {
    let page = pages.and_then(|p| p.first().copied()).unwrap_or(0);
    vector_edit(doc, label, page, pages.map_or(0, <[usize]>::len), edit);
}

/// Remove the document's page labels, saying whether there were any.
fn clear_labels(doc: &mut PageDoc<'_>) {
    vector_edit(doc, "page-labels-cleared", 0, 0, |session| {
        session.page_ops_mut().clear_page_labels().map(|cleared| {
            vec![if cleared {
                crate::text::labels::cleared().to_owned()
            } else {
                crate::text::labels::nothing_to_clear().to_owned()
            }]
        })
    });
}

/// Paste every page of a copied clip after page `after`, through
/// [`insert_from_view`], so the paste carries every disclosure an insert does.
fn paste(doc: &mut PageDoc<'_>, bytes: Vec<u8>, after: usize, labels: PageLabelPolicy) {
    // Loaded outside the call: the view borrows it and must outlive the insert.
    let source = match pdfcer_model::document::Document::from_bytes(bytes) {
        Ok(source) => source,
        Err(error) => return paste_refused("reason=", &error.to_string(), doc.edit_epoch),
    };
    // A clip whose page tree will not walk cannot be pasted at all; the
    // operator pressed Paste and is owed an answer either way.
    let count = match pdfcer_model::page_tree::pages_in(&source) {
        Ok(pages) => pages.len(),
        Err(error) => {
            return paste_refused(
                "reason=page-tree detail=", // ui-text-exempt: trace fields
                &error.to_string(),
                doc.edit_epoch,
            );
        }
    };
    let pages: Vec<usize> = (0..count).collect();
    let position = pdfcer_pageops::InsertPosition::After(after);
    insert_from_view(doc, &source.view(), &pages, position, labels);
}

/// Trace and disclose a paste that could not read its clip; `reason` is the
/// trace's key prefix.
fn paste_refused(reason: &str, detail: &str, epoch: u64) {
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    crate::diag::trace(|| format!("paste-pages-refused {reason}{detail}"));
    record_note(epoch, crate::text::pages::insert_failed(detail));
}

/// Delete `pages` as one undo step and clear the panel's picks when it lands:
/// every picked sheet is gone. Guarded on the epoch, so a refused delete
/// leaves the picks as the operator built them.
fn delete_arm(
    doc: &mut PageDoc<'_>,
    selection: &mut PageSelection,
    pages: &[usize],
    policy: PagePolicy,
) {
    let Some(&first) = pages.first() else {
        return;
    };
    let before = doc.edit_epoch;
    vector_edit(doc, "delete-pages", first, pages.len(), |session| {
        delete(session, pages, policy)
    });
    if doc.edit_epoch != before {
        trace_labels(doc, "delete");
        selection.clear();
    }
}

/// Reorder the pages and remap the panel's picks through the permutation,
/// so the reorder arrows work twice in a row.
fn reorder_arm(
    doc: &mut PageDoc<'_>,
    selection: &mut PageSelection,
    order: &[usize],
    labels: PageLabelPolicy,
) {
    if order.is_empty() {
        return;
    }
    let before = doc.edit_epoch;
    vector_edit(doc, "reorder-pages", 0, order.len(), |session| {
        reorder(session, order, labels)
    });
    if doc.edit_epoch != before {
        trace_labels(doc, "reorder");
        selection.remap(&pdfcer_gui_pages::ops::inverse(order));
    }
}

#[cfg(test)]
mod tests;
