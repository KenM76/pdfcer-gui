//! # `rotate` — turn one annotation, or one ce dimension, about a pivot
//!
//! Every refusal is worded onto the decline slot from inside the edit, because
//! none is knowable before the call.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/lib.md`, Item notes.

use pdfcer_model::object::ObjId;

use pdfcer_gui_base::declined::Declined;

use crate::host::{AnnotDoc, vector_edit};

/// **Turn a markup annotation about a pivot.**
pub(crate) fn rotate(doc: &mut AnnotDoc<'_>, id: ObjId, pivot: (f64, f64), degrees: f64) {
    let decline = doc.decline();
    vector_edit(doc, "rotate-annotation", 0, 1, |session| {
        session
            .annotations_mut()
            .rotate_annotation(id, pivot, degrees)
            .inspect_err(|error| {
                // **The refusal is caught here and worded**, rather than
                // being left to `vector_edit`'s generic arm, which since O116
                // words an un-categorised sentence naming no remedy.
                // [`resize`]'s own comment is the argument and it applies
                // unchanged: a grip that is dragged, released, and does
                // nothing with no explanation is this project's founding
                // defect.
                //
                // From INSIDE the closure, because none of these is knowable
                // before the call — whether a document's certification forbids
                // an annotation change is a census over its objects, and
                // whether the routing sent the wrong kind here is a fact about
                // the value the engine resolved.
                //
                // **Every** `EditError` is worded, unlike [`resize`], which
                // words one variant and leaves the rest to the trace. The
                // difference is that a resize refuses in several shapes with
                // distinct remedies, and this verb has essentially none the
                // operator can act on — so a catch-all that says *the page is
                // exactly as it was* is honest here where a catch-all there
                // would have been a shrug.
                decline(Declined::Rotate(refusal_for(error)));
            })
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    //
                    // It carries the ANGLE, the PIVOT and both rectangles,
                    // which is what a wrong build gets wrong. A line saying only
                    // "a rotation applied" would be identical for a build that
                    // turned the other way, pivoted about a corner instead of
                    // the centre, or left the appearance `/Matrix` alone — and
                    // that last one produces a `/Rect` that grew around artwork
                    // that did not move, which looks exactly like the correct
                    // behaviour this function discloses.
                    //
                    // `-applied`, per the convention `forms::import_data`
                    // records: the funnel writes its own bare-named line for
                    // the same edit and `.last()` would read that one.
                    format!(
                        "rotate-annotation-applied id={} deg={degrees:.2} px={:.2} py={:.2} \
                         keys={} matrix={} from={:.1}x{:.1} to={:.1}x{:.1}",
                        id.num,
                        pivot.0,
                        pivot.1,
                        outcome.geometry_keys_rotated.len(),
                        u8::from(outcome.appearance_matrix_updated),
                        outcome.from.urx - outcome.from.llx,
                        outcome.from.ury - outcome.from.lly,
                        outcome.to.urx - outcome.to.llx,
                        outcome.to.ury - outcome.to.lly,
                    )
                });
                // **NO DISCLOSURE.** The outline is drawn at the mark's own
                // angle (`canvas::annotquad`, `OPERATOR_REQUESTS.md` O147), so
                // it hugs the artwork and there is no swelling box to explain.
                // `text::rotating` carries why a `rect_grew` sentence must not
                // be restored here for the O145 growth defect.
                Vec::new()
            })
    });
}

/// **The engine's rectangle rule as a stable single-word token**, for the trace.
const fn rect_rule_token(rule: pdfcer_annot::annot_change::RectDerivation) -> &'static str {
    // ui-text-exempt: trace tokens, never displayed in the UI.
    match rule {
        pdfcer_annot::annot_change::RectDerivation::Artwork => "artwork",
        pdfcer_annot::annot_change::RectDerivation::Geometry => "geometry",
        pdfcer_annot::annot_change::RectDerivation::PreviousRect => "previous-rect",
        _ => "other",
    }
}

/// **Set a markup annotation's angle absolutely.**
pub(crate) fn set_rotation(doc: &mut AnnotDoc<'_>, id: ObjId, pivot: (f64, f64), degrees: f64) {
    let decline = doc.decline();
    vector_edit(doc, "set-annotation-rotation", 0, 1, |session| {
        session
            .annotations_mut()
            .set_annotation_rotation(id, pivot, degrees)
            .inspect_err(|error| {
                decline(Declined::Rotate(refusal_for(error)));
            })
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    //
                    // `asked=` and `deg=` are BOTH carried and they are
                    // different numbers: the first is the absolute angle the
                    // operator typed, the second is the delta the engine worked
                    // out to get there. A build that passed the typed value
                    // through as a delta would show them equal on the first
                    // edit of an unturned mark — which is most of them — and
                    // diverge only on the second, so a trace carrying one of
                    // the two could not see it.
                    //
                    // `rect_derived=` is `AnnotationRotate::rect_derived_from`
                    // — which of the engine's rules produced the new
                    // rectangle, and the one field an operator report would
                    // need: the artwork and geometry rules compose, the
                    // previous-rect rule cannot, and nothing else on this line
                    // distinguishes them.
                    format!(
                        "set-annotation-rotation-applied id={} asked={degrees:.2} deg={:.2} \
                         px={:.2} py={:.2} rect_derived={} to={:.1}x{:.1}",
                        id.num,
                        outcome.degrees,
                        pivot.0,
                        pivot.1,
                        rect_rule_token(outcome.rect_derived_from),
                        outcome.to.urx - outcome.to.llx,
                        outcome.to.ury - outcome.to.lly,
                    )
                });
                crate::text::rotating::rect_still_grows(outcome.rect_derived_from)
                    .into_iter()
                    .collect()
            })
    });
}

/// **Turn a ce dimension about a pivot.**
pub(crate) fn rotate_dimension(
    doc: &mut AnnotDoc<'_>,
    dimension: pdfcer_dimension::DimensionId,
    annot: ObjId,
    pivot: (f64, f64),
    degrees: f64,
) {
    let decline = doc.decline();
    vector_edit(doc, "rotate-dimension", 0, 1, |session| {
        session
            .dimensions_mut()
            .rotate_dimension(dimension, pivot, degrees)
            .inspect_err(|error| {
                // Same placement and the same argument as [`rotate`]'s: caught
                // inside the closure, because whether the engine refuses is not
                // knowable before the call.
                decline(Declined::Rotate(refusal_for(error)));
            })
            .map(|outcome| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    //
                    // `relaxed=` is the field worth tracing and the one a
                    // wrong build gets wrong: a rotation that turned the
                    // geometry and left a `Horizontal` constraint behind
                    // produces a line and a constraint that disagree, which is
                    // invisible on the canvas and shows up the next time
                    // anything regenerates from the constraint.
                    //
                    // `annot=` is carried purely so a failed run ties back to
                    // the thing the operator had selected; the verb addressed
                    // the sidecar record, not the annotation.
                    format!(
                        "rotate-dimension-applied dim={} annot={} deg={degrees:.2} \
                         px={:.2} py={:.2} relaxed={}",
                        outcome.dimension.0,
                        annot.num,
                        pivot.0,
                        pivot.1,
                        u8::from(outcome.constraint_relaxed),
                    )
                });
                if outcome.constraint_relaxed {
                    vec![crate::text::rotating::axis_lock_relaxed()]
                } else {
                    Vec::new()
                }
            })
    });
}

/// Which worded refusal an `EditError` from either rotation verb becomes.
pub(crate) fn refusal_for(
    error: &pdfcer_edit_error::EditError,
) -> crate::text::rotating::RotateRefusal {
    use crate::text::rotating::RotateRefusal;
    match error {
        // The routing backstop. Unreachable while `canvas::rotating`'s
        // `match` on `AnnotKind` holds and while `canvas::selection::annot`
        // keeps excluding `/Widget` — which is exactly why it is worded: if
        // this sentence ever appears, the routing has broken, and a broken
        // route with a sentence is a bug report rather than a dead handle.
        pdfcer_edit_error::EditError::AnnotationMoveWrongVerb { .. } => RotateRefusal::WrongVerb,
        // The one an operator meets on an ordinary file and cannot guess at:
        // a signed drawing looks exactly like an unsigned one on the canvas.
        pdfcer_edit_error::EditError::CertificationForbidsChange { .. } => RotateRefusal::Certified,
        _ => RotateRefusal::Other,
    }
}
