//! # `actions::verbs` — the page verbs' engine calls and their disclosures
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pages/actions.md`.

use std::path::Path;

use pdfcer_core::edit::EditSession;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::prefs::PageLabelPolicy;

use super::PageDoc;
use crate::text::pages as t;

// The disclosures a delete owes
// ---------------------------------------------------------------------------

/// **What removing these pages broke, as operator-facing sentences.**
pub(super) fn delete_disclosures(
    dangling: &pdfcer_core::pageops::DanglingReport,
    sets_split: usize,
) -> Vec<String> {
    let mut notes = Vec::new();
    if dangling.outline_items > 0 {
        notes.push(t::deleted_dangling_bookmarks(dangling.outline_items));
    }
    if dangling.links > 0 {
        notes.push(t::deleted_dangling_links(dangling.links));
    }
    if dangling.named_destinations > 0 {
        notes.push(t::deleted_dangling_destinations(
            dangling.named_destinations,
        ));
    }
    if dangling.page_labels_stale {
        notes.push(t::deleted_page_labels_stale().to_owned());
    }
    if sets_split > 0 {
        notes.push(t::deleted_separations_repaired(sets_split));
    }
    notes
}

// ---------------------------------------------------------------------------
// The four verbs
// ---------------------------------------------------------------------------

/// **Insert another document's pages after `after_page`.**
pub fn merge_into(doc: &mut PageDoc<'_>, path: &Path) {
    // Loaded OUTSIDE the edit closure and borrowed inside it, for
    // `insert_from_file`'s stated reason: `merge_document` takes a
    // `DocumentView` over it, so it must outlive the call, and loading it
    // inside would mean reporting a *load* failure from a context that can only
    // report an *edit* failure.
    let source = match pdfcer_model::document::Document::load(path) {
        Ok(source) => source,
        Err(error) => {
            let detail = error.to_string();
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("merge-refused path={path:?} reason={detail}")
            });
            super::record_note(doc.edit_epoch, crate::text::pages::merge_failed(&detail));
            return;
        }
    };
    let view = source.view();
    super::vector_edit(doc, "merge-document", 0, 1, move |session| {
        session
            .page_ops_mut().merge_document(&view, pdfcer_core::pageops::InsertPosition::End)
            .map(|outcome| {
                crate::diag::trace(|| {
                    // `-applied`, not the bare `merge-document` `vector_edit`
                    // writes. Two lines sharing a trace name is how a driven
                    // check reads the wrong one and reports that a verb did
                    // nothing — this project has made that mistake twice, and
                    // the convention is what stops the third.
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!(
                        "merge-document-applied pages={} fields={} renamed={} bookmarks={} layers={} configs_dropped={} ce_dims_carried={} ce_dims_as_lines={} ce_groups_carried={} ce_groups_matched={} ce_groups_renamed={}",
                        outcome.pages_merged,
                        outcome.fields_merged,
                        outcome.fields_renamed,
                        outcome.outline_items_carried,
                        outcome.layers_merged,
                        outcome.layer_configs_dropped,
                        outcome.ce_dimensions_carried,
                        outcome.ce_dimensions_as_lines,
                        outcome.ce_dimension_groups_carried,
                        outcome.ce_dimension_groups_matched,
                        outcome.ce_dimension_groups_renamed,
                    )
                });
                crate::text::pages::merged(&outcome)
            })
    });
}

/// The engine call behind [`PageAction::RotatePages`].
///
/// Handed to `vector_edit` as a closure rather than run here, so the whole
/// four-step protocol — cancel the worker, mutate through `Arc::get_mut`, bump
/// the epoch, drop the texture — is the one in `apply.rs` and not a fifth copy.
///
/// The `usize` `rotate_pages` returns is how many pages **actually changed**,
/// and it is discarded: a page already at the requested rotation contributes
/// nothing and records no command, which is the engine's business and not a
/// disclosure. The empty list is the statement that a rotation rewrites no
/// operator's form and therefore owes rule 4 nothing.
///
/// [`PageAction::RotatePages`]: pdfcer_gui_base::subactions::PageAction::RotatePages
pub fn rotate(
    session: &mut EditSession,
    pages: &[usize],
    delta: i32,
) -> Result<Vec<String>, pdfcer_core::edit::EditError> {
    session
        .page_ops_mut()
        .rotate_pages(pages, delta)
        .map(|_| Vec::new())
}

/// The engine call behind [`PageAction::DeletePages`], with its disclosures.
///
/// The one verb in this file whose return value carries sentences — see
/// [`delete_disclosures`].
///
/// [`PageAction::DeletePages`]: pdfcer_gui_base::subactions::PageAction::DeletePages
pub fn delete(
    session: &mut EditSession,
    pages: &[usize],
    policy: PagePolicy,
) -> Result<Vec<String>, pdfcer_core::edit::EditError> {
    // `delete_pages_with_labels`, not `delete_pages` — the latter is what makes
    // the operator's separation policy a broken promise.
    //
    // `delete_pages` delegates to this verb with `SeparationPolicy::Repair`
    // hard-coded, so Settings > Pages > "what to do when deleting pages splits
    // a preseparated set" was persisted, validated, drawn in a window, and
    // consulted by nothing. An operator who chose **Refuse** — the choice that
    // exists so a print-production file cannot be quietly half-separated — got
    // Repair.
    //
    // The engine named this call as the fix in advance: *"Exists so the
    // policy is reachable before there is a settings store to reach it from …
    // when operator settings land this is the entry point they drive."* The
    // store landed months ago and the entry point was never taken. Found by
    // `tools/verb-coverage.py`, which lists the engine verbs nothing here
    // calls; this one was a MISS sitting next to a HIT for the same act, which
    // is the shape a reader skims past.
    //
    // Under `Refuse` the engine returns `EditError::SeparationSplit` and
    // `vector_edit` traces the refusal. That is the operator's own instruction
    // being honoured, not a fault.
    session
        .page_ops_mut()
        .delete_pages_with_labels(pages, policy.separations, policy.labels.deleted())
        .map(|outcome| {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "pages-deleted removed={} freed={} bookmarks={} links={} \
                 destinations={} labels_stale={} label_ranges={}",
                    outcome.pages_removed,
                    outcome.objects_freed,
                    outcome.dangling.outline_items,
                    outcome.dangling.links,
                    outcome.dangling.named_destinations,
                    u8::from(outcome.dangling.page_labels_stale),
                    outcome.page_label_ranges,
                )
            });
            delete_disclosures(&outcome.dangling, outcome.separations.sets_split)
        })
}

/// The engine call behind [`PageAction::ReorderPages`].
///
/// `order` is passed through untouched: `crate::ops::move_order`
/// builds it to `reorder_pages`' contract and the engine re-checks that it is a
/// permutation, so there is nothing for this layer to add and one more place
/// for a rule to be restated if it did.
///
/// [`PageAction::ReorderPages`]: pdfcer_gui_base::subactions::PageAction::ReorderPages
pub fn reorder(
    session: &mut EditSession,
    order: &[usize],
    labels: PageLabelPolicy,
) -> Result<Vec<String>, pdfcer_core::edit::EditError> {
    session
        .page_ops_mut()
        .reorder_pages_with_labels(order, labels.reordered())
        .map(|_ranges| Vec::new())
}

/// **The two settings a page verb consults**, threaded in from the
/// application because `apply` is handed only the document.
#[derive(Debug, Clone, Copy)]
pub struct PagePolicy {
    /// What happens to a separated set an edit splits.
    pub separations: pdfcer_core::pageops::SeparationPolicy,
    /// What page labels do when pages move.
    pub labels: PageLabelPolicy,
}

/// Trace every page's label, for a driven check to read what a page verb or
/// an open left behind. Nothing when the document stores no labels.
pub fn trace_labels(doc: &OpenDoc, why: &str) {
    crate::diag::trace(|| {
        let labels = doc
            .page_labels()
            .map_or_else(String::new, |labels| labels.join("|"));
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "page-labels-now why={why} pages={} labels={labels}",
            doc.pages.len()
        )
    });
}

// ---------------------------------------------------------------------------
// Extract — the verb that changes no document
// ---------------------------------------------------------------------------
