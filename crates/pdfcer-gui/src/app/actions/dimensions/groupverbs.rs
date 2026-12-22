//! Dimension-group verbs: each changes one group record and every member it draws.

use pdfcer_core::dimension::{DimStandard, GroupId, GroupStyle, NumberFormat, ScaleState, Unit};
use pdfcer_core::edit::GroupDeletion;

use super::{trace_members_shown, trace_members_style};
use crate::app::actions::apply::vector_edit;
use crate::app::state::OpenDoc;

pub(super) fn set_group_scale(
    doc: &mut OpenDoc,
    group: GroupId,
    scale: ScaleState,
    format: NumberFormat,
) {
    vector_edit(doc, "set-group-scale", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_group_scale(group, scale, format)
            .map(|_| Vec::new())
    });
    trace_members_shown(doc, group);
}

pub(super) fn set_group_unit(doc: &mut OpenDoc, group: GroupId, unit: Unit) {
    vector_edit(doc, "set-group-unit", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_group_unit(group, unit)
            .map(|_| Vec::new())
    });
    trace_members_shown(doc, group);
}

// The one group verb that regenerates NOTHING. No member's
// appearance depends on what its group is called, so no raster is
// dropped and `regenerates_the_whole_group` says so.
pub(super) fn rename_group(doc: &mut OpenDoc, group: GroupId, name: &str) {
    vector_edit(doc, "rename-dimension-group", 0, 1, |session| {
        session
            .dimensions_mut()
            .rename_dimension_group(group, name)
            .map(|()| Vec::new())
    });
}

// Routed through `delete_dimension_group_with` for BOTH policies,
// including `Refuse` — which is exactly what the no-argument
// `delete_dimension_group` does.
//
// One call site rather than two, because the difference between them is
// a value this variant already carries, and a `match` here would be a
// second place for the default policy to be decided. The engine's own
// pair exists for callers who have no policy to express; this one
// always does.
//
// The returned count is the number REASSIGNED, and it is deliberately
// dropped: the dialog computed the member count before pressing, from
// the model it was already holding, and that is the number it showed.
// Reporting a second count afterwards would be two answers to one
// question — the shape `set_group_style`'s return value already taught
// this module to refuse.
pub(super) fn delete_group(doc: &mut OpenDoc, group: GroupId, policy: GroupDeletion) {
    // A reassignment moves members between groups, which re-measures
    // and redraws each of them wherever it is. A refusal moves nothing.
    // Deciding here rather than in `regenerates_the_whole_group` because
    // it is a property of the POLICY, not of the verb — the predicate
    // takes the variant and cannot see inside it.
    if matches!(policy, GroupDeletion::Reassign(_)) {
        doc.strip_rasters.clear();
    }
    vector_edit(doc, "delete-dimension-group", 0, 1, |session| {
        session
            .dimensions_mut()
            .delete_dimension_group_with(group, policy)
            .map(|_| Vec::new())
    });
}

pub(super) fn set_group_standard(doc: &mut OpenDoc, group: GroupId, standard: DimStandard) {
    vector_edit(doc, "set-group-standard", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_group_standard(group, standard)
            .map(|_| Vec::new())
    });
}

pub(super) fn set_group_style(doc: &mut OpenDoc, group: GroupId, style: GroupStyle) {
    vector_edit(doc, "set-group-style", 0, 1, |session| {
        session
            .dimensions_mut()
            .set_group_style(group, style)
            .map(|_| Vec::new())
    });
    trace_members_style(doc, group);
}

// The returned `bool` is the RESULTING visibility, and it is
// deliberately dropped. The dialog re-reads the model next frame, so
// carrying the answer back would give the surface two sources for one
// fact — and the one carried here would be the older of the two by the
// time anything drew it.
pub(super) fn toggle_layer(doc: &mut OpenDoc, group: GroupId, visible: bool) {
    vector_edit(doc, "toggle-dimension-layer", 0, 1, |session| {
        session
            .dimensions_mut()
            .toggle_dimension_layer(group, visible)
            .map(|_| Vec::new())
    });
}
