//! Single-dimension verbs: each creates, moves or restyles one ce dimension.

use pdfcer_core::dimension::{
    Anchor, CentreMarkSpec, DimensionEnd, DimensionId, DimensionKind, GroupId, StyleOverrides,
};

use super::{anchor_tokens, colour_key, constraint_token, shape_token, trace_members_shown};
use crate::app::actions::apply::vector_edit;
use crate::app::state::OpenDoc;

// One `add_dimension`, one undo entry — the same contract
// `CommitMarkup` holds, through the same funnel, so the protocol is
// not written a second time.
pub(super) fn commit(
    doc: &mut OpenDoc,
    page: usize,
    group: GroupId,
    kind: DimensionKind,
    disclosures: Vec<String>,
    anchors: &[(usize, Anchor)],
) {
    let constraint = match &kind {
        DimensionKind::Linear { constraint, .. } => constraint_token(*constraint),
        _ => "-",
    };
    let shape = shape_token(&kind);
    vector_edit(doc, "add-dimension", page, 1, |session| {
        // The gesture's disclosures are returned as the edit's, which
        // is what puts them on the status bar stamped with the epoch
        // this commit produced.
        let anchored = anchor_tokens(anchors);
        session.dimensions_mut().add_dimension_anchored(page, group, kind, anchors).map(|(annot, dim)| {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "dimension-added dim={} annot={}_{} group={} constraint={constraint} shape={shape} anchors={anchored}",
                    dim.0, annot.num, annot.generation, group.0
                )
            });
            disclosures
        })
    });
    trace_members_shown(doc, group);
}

// One annotation redrawn, and its printed NUMBER changes — see the
// variant. The page it is on is not known here (a `DimensionId` names a
// sidecar record, not a page), so page `0` is passed with the note every
// document-scoped verb in this file passes it with, and the strip is
// deliberately NOT cleared: exactly one annotation moved.
pub(super) fn set_dimension_group(doc: &mut OpenDoc, dimension: DimensionId, group: GroupId) {
    vector_edit(doc, "set-dimension-group", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_dimension_group(dimension, group)
            .map(|()| Vec::new())
    });
}

// Re-measures, so it owes a disclosure. `VertexOutcome` carries the
// label before and after, because the old value cannot be
// reconstructed once the geometry it came from is gone — and
// "12.40 m -> 13.85 m" is a disclosure where "13.85 m" is just the
// number already on the page.
pub(super) fn move_vertex(
    doc: &mut OpenDoc,
    dimension: DimensionId,
    index: usize,
    dx: f64,
    dy: f64,
) {
    vector_edit(doc, "move-dimension-vertex", 0, 1, |session| {
        session
            .dimensions_mut()
            .move_dimension_vertex(dimension, index, dx, dy)
            .map(|outcome| {
                // Nothing to say when the number did not move - a
                // corner dragged along its own segment changes the
                // shape and not the length, and reporting "13.85 m ->
                // 13.85 m" would train the operator to ignore the line
                // that matters.
                if outcome.label == outcome.previous_label {
                    Vec::new()
                } else {
                    vec![crate::text::measure::vertex_remeasured(
                        &outcome.previous_label,
                        &outcome.label,
                    )]
                }
            })
    });
}

// The two verbs that change how many corners a measured shape has.
//
// Both re-measure, so both owe the disclosure `MoveVertex` owes, plus
// the corner count: that is the fact the gesture exists to change, and
// an insert that landed on the wrong segment looks exactly like one
// that landed on the right one until you read the number.
//
// Unlike `MoveVertex` above, the disclosure is NOT suppressed when
// the label is unchanged, and the asymmetry is deliberate. A corner
// dragged along its own segment changes the shape and not the length,
// so "13.85 m -> 13.85 m" there is noise. Here the operator changed the
// corner COUNT, which always changed even when the length happens not
// to have — a corner added exactly on a segment adds no length — and a
// gesture that altered the shape and said nothing is the silence this
// whole piece of work is about.
//
// Page `0` with the note every document-scoped verb in this file passes
// it with (a `DimensionId` names a sidecar record, not a page), and the
// strip is deliberately NOT cleared: exactly one annotation moved.
pub(super) fn insert_vertex(
    doc: &mut OpenDoc,
    dimension: DimensionId,
    after: usize,
    at: pdfcer_core::vector::Point,
) {
    vector_edit(doc, "insert-dimension-vertex", 0, 1, |session| {
        session
            .dimensions_mut()
            .insert_dimension_vertex(dimension, after, at)
            .map(|outcome| {
                vec![crate::text::measure::vertex_inserted(
                    outcome.vertices,
                    &outcome.previous_label,
                    &outcome.label,
                )]
            })
    });
}

pub(super) fn remove_vertex(doc: &mut OpenDoc, dimension: DimensionId, index: usize) {
    vector_edit(doc, "remove-dimension-vertex", 0, 1, |session| {
        session
            .dimensions_mut()
            .remove_dimension_vertex(dimension, index)
            .map(|outcome| {
                vec![crate::text::measure::vertex_removed(
                    outcome.vertices,
                    &outcome.previous_label,
                    &outcome.label,
                )]
            })
    });
}

// One annotation redrawn, in place. No value is re-measured —
// `place_dimension` writes two fields the value function does not read
// — so unlike `SetDimensionGroup` there is not even a number to
// disclose. The page is not known here (a `DimensionId` names a sidecar
// record, not a page), so page `0` is passed with the note every
// document-scoped verb in this file passes it with.
pub(super) fn place(doc: &mut OpenDoc, dimension: DimensionId, offset: f64, text_along: f64) {
    vector_edit(doc, "place-dimension", 0, 1, |session| {
        session
            .dimensions_mut()
            .place_dimension(dimension, offset, text_along)
            .map(|()| Vec::new())
    });
}

pub(super) fn set_style(doc: &mut OpenDoc, dimension: DimensionId, style: StyleOverrides) {
    if let Some(colour) = style.color {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "dimension-style id={} colour={}",
                dimension.0,
                colour_key(colour)
            )
        });
    }
    vector_edit(doc, "set-dimension-style", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_dimension_style(dimension, style)
            .map(|_| Vec::new())
    });
}

pub(super) fn set_display(doc: &mut OpenDoc, dimension: DimensionId, show_diameter: bool) {
    vector_edit(doc, "set-dimension-display", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_dimension_display(dimension, show_diameter)
            .map(|_| Vec::new())
    });
}

pub(super) fn set_circle_shown(doc: &mut OpenDoc, dimension: DimensionId, shown: bool) {
    vector_edit(doc, "set-circle-shown", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_circular_circle_shown(dimension, shown)
            .map(|_| Vec::new())
    });
}

pub(super) fn set_centre_mark(
    doc: &mut OpenDoc,
    dimension: DimensionId,
    mark: Option<CentreMarkSpec>,
) {
    vector_edit(doc, "set-centre-mark", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_centre_mark(dimension, mark)
            .map(|outcome| {
                if outcome.label_moved {
                    vec![
                        pdfcer_gui_base::text::panels::dimension::centre_mark_label_moved()
                            .to_owned(),
                    ]
                } else {
                    Vec::new()
                }
            })
    });
}

pub(super) fn set_anchor(
    doc: &mut OpenDoc,
    dimension: DimensionId,
    point: usize,
    anchor: Option<Anchor>,
) {
    vector_edit(doc, "set-dimension-anchor", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_dimension_anchor(dimension, point, anchor)
            .map(|outcome| match outcome.state {
                Some(pdfcer_core::dimension::AnchorState::Unsolvable(why)) => {
                    vec![pdfcer_gui_base::text::panels::dimension::anchor_unsolved(
                        why,
                    )]
                }
                _ => Vec::new(),
            })
    });
}

pub(super) fn set_area(doc: &mut OpenDoc, dimension: DimensionId, area: bool) {
    vector_edit(doc, "set-dimension-area", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_dimension_area(dimension, area)
            .map(|()| Vec::new())
    });
    // The engine's own label after the switch: what a driven check
    // compares, since perimeter and area differ only in the printed text.
    let shown = doc
        .session
        .dimensions()
        .dimension_display(dimension)
        .map(|d| d.text)
        .unwrap_or_default();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "dimension-area-applied id={} area={} text=\"{shown}\"",
            dimension.0,
            u8::from(area)
        )
    });
}

pub(super) fn set_extension_gap(
    doc: &mut OpenDoc,
    dimension: DimensionId,
    end: DimensionEnd,
    gap: Option<f64>,
) {
    vector_edit(doc, "set-dimension-extension-gap", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_dimension_extension_gap(dimension, end, gap)
            .map(|()| Vec::new())
    });
}
