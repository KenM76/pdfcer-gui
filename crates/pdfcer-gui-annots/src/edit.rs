//! # `edit` — delete, move and resize one annotation
//!
//! A resize refusal with a remedy is worded onto the decline slot from inside
//! the edit; every other refusal stays trace-only, because wording a decline
//! is catalogue work per refusal and an `EditError`'s `Display` is diagnostic
//! prose, not operator text.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/lib.md`, Item notes.

use pdfcer_gui_base::declined::Declined;
use pdfcer_model::object::ObjId;

use crate::host::{AnnotDoc, vector_edit};

/// **Remove one annotation from the document.**
pub fn delete(doc: &mut AnnotDoc<'_>, page: usize, id: ObjId) {
    // A `/Redact` mark reaches this too (click the mark, press Delete —
    // `OPERATOR_REQUESTS.md` O161) and the engine's
    // `delete_annotation` routes it to `delete_redaction_mark` itself
    // (`AnnotationDeletionRoute::RedactionMark`), so the panel's Remove and
    // the canvas's Delete share one verb without this function naming it. The
    // test below is the guard that keeps that route reachable from here.
    vector_edit(doc, "delete-annotation", page, 1, |session| {
        session
            .annotations_mut()
            .delete_annotation(id)
            .map(|report| {
                crate::text::markup::deleted_collateral(
                    report.popup_removed,
                    report.parent_popup_cleared,
                    report.replies_orphaned,
                    report.group_members_promoted,
                )
                .into_iter()
                .collect()
            })
    });
    // The selection named an object that no longer exists. Cleared here rather
    // than left for the next frame to notice: an outline around a deleted
    // annotation promises that a second Delete would do something, and the
    // second Delete would refuse.
    doc.selection.clear_annot();
}

/// **Move one markup annotation by a page-space delta.**
pub(crate) fn move_annot(doc: &mut AnnotDoc<'_>, id: ObjId, dx: f64, dy: f64) {
    vector_edit(doc, "move-annotation", 0, 1, |session| {
        session
            .annotations_mut()
            .move_annotation(id, dx, dy)
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        // `-applied`, per the convention `forms::import_data`
                        // records: the funnel writes its own bare-named line for
                        // the same edit and `.last()` would read that one.
                        "move-annotation-applied id={} dx={dx:.3} dy={dy:.3} keys={} popup={}",
                        id.num,
                        outcome.geometry_keys_moved.len(),
                        outcome.popup_left_behind.is_some()
                    )
                });
                outcome
                    .popup_left_behind
                    .map(|_| vec![pdfcer_gui_base::text::markup::popup_left_behind()])
                    .unwrap_or_default()
            })
    });
}

/// **Scale a markup annotation about an anchor.** `OPERATOR_REQUESTS.md` O51.
pub fn resize(
    doc: &mut AnnotDoc<'_>,
    id: ObjId,
    anchor: (f64, f64),
    (sx, sy): (f64, f64),
    uniform: bool,
    modifiers: pdfcer_gui_base::scaling::Modifiers,
) {
    let (opts, is_stamp) = resize_options(doc, id, modifiers);
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!("resize-annotation-options id={} stamp={is_stamp}", id.num)
    });
    let decline = doc.decline();
    vector_edit(doc, "resize-annotation", 0, 1, |session| {
        session
            .annotations_mut()
            .resize_annotation(id, anchor, sx, sy, &opts)
            .inspect_err(|e| record_resize_refusal(decline, e))
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "resize-annotation-applied id={} sx={sx:.4} sy={sy:.4} uniform={uniform} \
                         keys={} appearance={:?} stroke={}",
                        id.num,
                        outcome.geometry_keys_scaled.len(),
                        outcome.appearance,
                        outcome.stroke_width.is_some()
                    )
                });
                resize_notes(&outcome)
            })
    });

    /// The resize options: the operator's switches, never derived from the
    /// geometry; for a stamp, both set, because scaling artwork is the resize.
    fn resize_options(
        doc: &AnnotDoc<'_>,
        id: ObjId,
        modifiers: pdfcer_gui_base::scaling::Modifiers,
    ) -> (pdfcer_vector::annot_review::ResizeOptions, bool) {
        let is_stamp = doc.selection.annot().is_some_and(|a| {
            a.target.id == id
                && doc.pages.get(a.target.page).is_some_and(|page| {
                    pdfcer_annot::annot::page_annotations(&doc.session.graph(), page.id)
                        .into_iter()
                        .any(|found| found.id == Some(id) && found.subtype.as_slice() == b"Stamp")
                })
        });
        let opts = if is_stamp {
            modifiers
                .to_options()
                .with_scale_stroke_width(true)
                .with_allow_appearance_distortion(true)
        } else {
            modifiers.to_options()
        };
        (opts, is_stamp)
    }
}

/// Word a resize refusal that has a remedy; the rest stay trace-only.
pub(crate) fn record_resize_refusal(
    decline: fn(pdfcer_gui_base::declined::Declined),
    error: &pdfcer_edit_error::EditError,
) {
    // **The refusal is caught here and worded**, rather than
    // being left to `vector_edit`'s generic arm, which traces the
    // engine's reason and, per O116, words only *"That change was
    // refused, and the document is unchanged."* That floor ends
    // the silence; it cannot name a remedy, and naming one is the
    // whole value of catching the refusal here.
    //
    // A resize that silently does nothing is this project's
    // founding failure: the operator drags a grip, lets go, the
    // shape snaps back, and no surface anywhere says why.
    //
    // Recorded from INSIDE the closure because the condition is
    // not knowable before the call — whether an appearance is
    // pdfcer's own is a property of the file. `record_save_failure`
    // is called from the apply phase for the identical reason;
    // `record_flatten_certified` is not, because its refusal is a
    // query.
    //
    // Only this one variant. Every other `EditError` stays
    // trace-only, which is honest: wording a
    // decline is catalog work per refusal, and a `format!` of an
    // `EditError`'s `Display` would route diagnostic prose into the
    // UI — the thing `check-ui-strings`' exclusion 3 names in as
    // many words.
    if let pdfcer_edit_error::EditError::ResizeAppearanceNotRebuildable {
        uniform: was_uniform,
        ..
    } = error
    {
        decline(Declined::ResizeNotRebuildable {
            uniform: *was_uniform,
        });
    }
    // And its sibling: a `/Text` sticky or a `NoZoom` annotation
    // has no size to scale. Worded because the Properties panel's
    // geometry fields can raise this resize even though the
    // sticky's canvas grips are move-only. `subtype == "Text"` is
    // the engine's own test for which of `resize_annotation`'s two
    // `why` sentences it chose.
    if let pdfcer_edit_error::EditError::ResizeFixedSizeMarker { subtype, .. } = error {
        decline(Declined::ResizeFixedSizeMarker {
            by_flag: subtype != "Text",
        });
    }
}

/// What a resize owes the status line besides itself.
pub(crate) fn resize_notes(outcome: &pdfcer_vector::annot_review::AnnotationResize) -> Vec<String> {
    let mut notes = Vec::new();
    if outcome.stroke_width.is_none() {
        notes.push(crate::text::markup::stroke_width_unchanged());
    }
    if matches!(
        outcome.appearance,
        pdfcer_vector::annot_review::ResizedAppearance::CarriedDistorted
    ) {
        notes.push(crate::text::markup::appearance_distorted());
    }
    notes
}
