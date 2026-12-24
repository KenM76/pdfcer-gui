//! # `actions::vector` — everything that changes page GEOMETRY
//!
//! What happens to the marks on the page: delete, move, transform, paste,
//! node and path edits, text-run merge and split, restack, placed content.
//! Every verb addresses paint-order indices into ONE page's content stream,
//! so every edit runs through the funnel's page scope (`run_on_page`); the
//! application's resync still widens it when the page set moved.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objects/actions/vector.md`.

use pdfcer_gui_base::opendoc::OpenDoc;

use super::Host;

mod each;
mod inform_delete;
mod leaftransform;
mod nodeshape;
mod parts;
mod pathend;
mod replaceimage;
mod shrinkimages;
mod textmerge;
mod textmove;

pub use pdfcer_gui_base::subactions::VectorAction;

/// **Apply one geometry verb**, as one undoable command.
pub fn apply(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    let deletes = matches!(
        action,
        VectorAction::DeleteSelection { .. }
            | VectorAction::DeleteParts { .. }
            | VectorAction::DeleteSubpath { .. }
            | VectorAction::DeleteTextLine { .. }
            | VectorAction::DeleteNode { .. }
            | VectorAction::DeleteSubpathInForm { .. }
            | VectorAction::DeleteTextLineInForm { .. }
            | VectorAction::DeleteNodeInForm { .. }
            | VectorAction::SplitTextLines { .. }
    );
    let epoch = doc.edit_epoch;
    route(host, doc, action);
    // A delete or a split renumbers what follows it, so a surviving selection would name
    // objects the operator never picked, and a second Delete would remove them.
    if deletes && doc.edit_epoch != epoch {
        doc.selection.clear();
    }
}

/// Hand the verb to the group that owns it. Exhaustive, so a new variant
/// fails to compile until it is routed.
fn route(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    use VectorAction as V;
    match action {
        a @ (V::DeleteSelection { .. }
        | V::DeleteParts { .. }
        | V::DeleteSubpath { .. }
        | V::DeleteTextLine { .. }
        | V::DeleteNode { .. }
        | V::DeleteSubpathInForm { .. }
        | V::DeleteTextLineInForm { .. }
        | V::DeleteNodeInForm { .. }) => parts::delete(host, doc, a),
        a @ (V::MoveHandleInForm { .. }
        | V::MoveSubpathInForm { .. }
        | V::MoveNodeInForm { .. }
        | V::MoveNodesInForm { .. }
        | V::MoveSubpath { .. }
        | V::MoveNode { .. }
        | V::MoveHandle { .. }
        | V::MoveNodes { .. }) => parts::reshape(host, doc, a),
        a @ (V::MoveTextLine { .. }
        | V::MoveTextLineInForm { .. }
        | V::MoveTextLines { .. }
        | V::MoveTextLinesInForm { .. }) => textmove::apply(host, doc, a),
        a @ (V::MoveSelection { .. }
        | V::MoveEach { .. }
        | V::MoveEachInForm { .. }
        | V::MoveMixed { .. }
        | V::TransformEach { .. }
        | V::MoveLeavesInForm { .. }
        | V::TransformLeavesInForm { .. }) => whole(host, doc, a),
        V::PasteObjects { page, clip, at } => paste_objects(host, doc, page, &clip, at),
        V::TransformObjects {
            page,
            objects,
            matrix,
            keep_line_weight,
        } => transform_objects(host, doc, page, &objects, matrix, keep_line_weight),
        a => other(host, doc, a),
    }
}

/// Moves and transforms of whole objects and whole form parts.
fn whole(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    match action {
        VectorAction::MoveSelection {
            page,
            objects,
            dx,
            dy,
        } if !objects.is_empty() => {
            host.edit
                .run_on_page(doc, "move-objects", page, objects.len(), |session| {
                    session.objects_mut().move_objects(page, &objects, dx, dy)
                });
        }
        VectorAction::MoveEach {
            page,
            moves,
            gesture,
        } if !moves.is_empty() => each::move_each(host, doc, page, &moves, gesture),
        VectorAction::MoveEachInForm {
            page,
            moves,
            gesture,
        } if !moves.is_empty() => each::move_each_in_form(host, doc, page, &moves, gesture),
        VectorAction::MoveMixed {
            page,
            objects,
            leaves,
            widgets,
            annots,
            notes,
            gesture,
        } => pdfcer_gui_moves::apply(
            doc,
            host.edit,
            page,
            &pdfcer_gui_moves::Moves {
                objects: &objects,
                leaves: &leaves,
                notes: &notes,
                widgets: &widgets,
                annots: &annots,
            },
            gesture,
        ),
        VectorAction::TransformEach {
            page,
            transforms,
            gesture,
        } if !transforms.is_empty() => each::transform_each(host, doc, page, &transforms, gesture),
        VectorAction::MoveLeavesInForm {
            page,
            leaves,
            dx,
            dy,
        } if !leaves.is_empty() => {
            host.edit
                .run_on_page(doc, "move-leaves-in-form", page, leaves.len(), |session| {
                    session
                        .objects_mut()
                        .move_objects_in_form(page, &leaves, dx, dy)
                        .map(|outcome| outcome.disclosures)
                });
        }
        VectorAction::TransformLeavesInForm {
            page,
            leaves,
            matrix,
            keep_line_weight,
        } => leaftransform::apply(host, doc, page, &leaves, matrix, keep_line_weight),
        _ => {}
    }
}

/// The verbs with a module of their own.
fn other(host: &Host, doc: &mut OpenDoc, action: VectorAction) {
    match action {
        VectorAction::MergeTextRuns { page, target, runs } => {
            textmerge::apply(host, doc, page, target, &runs);
        }
        VectorAction::SplitTextLines { page, target } => {
            super::runsplit::apply(host, doc, page, target);
        }
        VectorAction::PlacePageContent {
            page,
            rect,
            file,
            source_page,
        } => super::pagecontent::place(host, doc, &file, source_page, page, rect),
        VectorAction::Restack { page, objects, to } => {
            super::restack::apply(host, doc, page, &objects, to);
        }
        VectorAction::NodeShape {
            page,
            host: on,
            nodes,
            shape,
        } => nodeshape::apply(host, doc, page, on, &nodes, shape),
        end @ VectorAction::PathEnd { .. } => pathend::apply(host, doc, end),
        VectorAction::ReplaceImage {
            page,
            object,
            image,
        } => replaceimage::apply(host, doc, page, object, &image),
        VectorAction::ShrinkImages { page, ids, patch } => {
            shrinkimages::apply(host, doc, page, &ids, patch);
        }
        _ => {}
    }
}

/// Paste a clip at `at`. The clip is decoded inside the edit, so a payload
/// that is not a clip refuses through the funnel with the engine's sentence.
fn paste_objects(
    host: &Host,
    doc: &mut OpenDoc,
    page: usize,
    clip: &[u8],
    at: pdfcer_core::vector::Matrix,
) {
    let mut added = 0_u64;
    let mut pasted = 0_u64;
    // Annotations pasted: `pasted=` counts content objects only, so an
    // annotation-only paste is told from one that did nothing by this field.
    let mut annots = 0_u64;
    // Replies whose `/IRT` link the clip stripped.
    let mut unthreaded = 0_u64;
    let mut dropped = 0_u64; // keys the paste could not carry; the engine says which
    let Ok(layer) = (host.draw_layer)(doc, "paste-objects") else {
        return;
    };
    let on = super::layer_id(layer.as_ref());
    host.edit
        .run_on_page(doc, "paste-objects", page, clip.len(), |session| {
            let clip = pdfcer_core::vector::ObjectClip::from_bytes(clip)?;
            session
                .objects_mut()
                .paste_objects_on_layer(page, &clip, at, on)
                .map(|outcome| {
                    added = outcome.resources_added;
                    pasted = outcome.objects_pasted;
                    annots = outcome.annotations_pasted;
                    unthreaded = outcome.replies_unthreaded;
                    let pdfcer_core::edit::PasteOutcome { dropped_keys, .. } = &outcome;
                    dropped = dropped_keys.values().sum();
                    let mut notes = outcome.disclosures;
                    notes.extend(layer.map(|l| l.receipt));
                    notes
                })
        });
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "paste-objects-applied page={page} pasted={pasted} annots={annots} unthreaded={unthreaded} \
             resources_added={added} at=[{:.4} {:.4} {:.4} {:.4} {:.2} {:.2}]",
            at.a, at.b, at.c, at.d, at.e, at.f,
        )
    });
}

/// Move, resize or rotate a selection of any kinds as one command. A mixed
/// selection transforms whole and a singular matrix refuses by name
/// (`TransformOptions::default()`); the trace reports the engine's
/// `objects_transformed`, and carries the matrix a wrong build would get wrong.
fn transform_objects(
    host: &Host,
    doc: &mut OpenDoc,
    page: usize,
    objects: &[usize],
    matrix: pdfcer_core::vector::Matrix,
    keep_line_weight: bool,
) {
    let mut transformed = None;
    let mut weight_scaled = 0_usize;
    host.edit
        .run_on_page(doc, "transform-objects", page, objects.len(), |session| {
            session
                .objects_mut()
                .transform_objects(
                    page,
                    objects,
                    matrix,
                    pdfcer_core::vector::TransformOptions::default()
                        .with_scale_stroke_width(!keep_line_weight),
                )
                .map(|outcome| {
                    transformed = Some(outcome.objects_transformed);
                    weight_scaled = outcome.stroke_width_changed.len();
                    outcome.disclosures
                })
        });
    // Written only when the engine applied it; a refusal is the funnel's
    // `transform-objects-refused` line.
    if let Some(transformed) = transformed {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "transform-objects-applied page={page} asked={} \
                 transformed={transformed} keep_weight={keep_line_weight} \
                 weight_scaled={weight_scaled} m=[{:.4} {:.4} {:.4} {:.4} {:.2} {:.2}]",
                objects.len(),
                matrix.a,
                matrix.b,
                matrix.c,
                matrix.d,
                matrix.e,
                matrix.f,
            )
        });
    }
}
