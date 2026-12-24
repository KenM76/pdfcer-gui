//! Everything the ce-dimension feature asks the document to do.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/actions.md`.

/// A colour as `space:c1,c2,..` for a trace line: the space the file stores.
fn colour_key(colour: pdfcer_core::annot_author::Color) -> String {
    use pdfcer_core::annot_author::Color;
    let (space, parts) = match colour {
        Color::Gray(v) => ("gray", vec![v]),
        Color::Rgb(r, g, b) => ("rgb", vec![r, g, b]),
        Color::Cmyk(c, m, y, k) => ("cmyk", vec![c, m, y, k]),
    };
    let parts: Vec<String> = parts.iter().map(|v| format!("{v:.3}")).collect();
    format!("{space}:{}", parts.join(","))
}

use std::ops::{Deref, DerefMut};

use crate::funnel::Funnel;
#[cfg(test)]
use pdfcer_core::dimension::{DimStandard, DimensionId, ScaleState, Unit};
use pdfcer_core::edit::{EditError, EditSession};
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;

mod groupverbs;
mod verbs;

pub use pdfcer_gui_base::editactions::DimensionAction;

/// The open document and the funnel its edits pass through.
pub(crate) struct DimDoc<'a> {
    doc: &'a mut OpenDoc,
    funnel: Funnel<EditError>,
}

impl Deref for DimDoc<'_> {
    type Target = OpenDoc;
    fn deref(&self) -> &OpenDoc {
        self.doc
    }
}

impl DerefMut for DimDoc<'_> {
    fn deref_mut(&mut self) -> &mut OpenDoc {
        self.doc
    }
}

/// Run `edit` once as one guarded, document-scoped edit labelled `label`.
fn vector_edit(
    doc: &mut DimDoc<'_>,
    label: &str,
    page: usize,
    operands: usize,
    edit: impl FnOnce(&mut EditSession) -> Result<Vec<String>, EditError>,
) {
    doc.funnel.run(doc.doc, label, page, operands, edit);
}

/// **Set or clear a ce dimension's caption.**
///
/// `set_dimension_label` owns the whole contract — the
/// whitespace-only refusal, keeping the measurement, and regenerating
/// the appearance at the new caption.
fn set_label(
    doc: &mut DimDoc<'_>,
    dimension: pdfcer_core::dimension::DimensionId,
    label: Option<&str>,
) {
    let page = doc.view.page_index;
    vector_edit(doc, "dimension-label", page, 1, |session| {
        session.dimensions_mut().set_dimension_label(dimension, label).map(|report| {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!(
                    "dimension-label-applied id={} changed={} lines={} measured={:?} printed={:?}",
                    dimension.0,
                    report.changed,
                    label.map_or(0, |l| l.lines().count()),
                    report.measured,
                    report.printed
                )
            });
            if !report.changed {
                return Vec::new();
            }
            vec![match report.applied {
                Some(_) => crate::text::panels::dimension::label_set(&report.measured),
                None => crate::text::panels::dimension::label_restored(&report.printed),
            }]
        })
    });
}

/// **Add a group** with its number format, optionally starting from another
/// group's calibration and optionally becoming the authoring group.
///
/// Creating a group regenerates nothing — it has no members yet — so
/// it is not in `regenerates_the_whole_group` and clears no rasters.
/// It is still a document edit: the sidecar gains a record, and a save
/// taken afterwards carries the group.
fn add_group(
    doc: &mut DimDoc<'_>,
    name: &str,
    format: pdfcer_core::dimension::NumberFormat,
    scale_from: Option<pdfcer_core::dimension::GroupId>,
    author_into: bool,
) {
    let unit = format.unit;
    let source = scale_from.and_then(|g| {
        doc.session
            .dimensions()
            .dimension_model()
            .group(g)
            .map(|g| (g.scale, g.format.unit))
    });
    let mut created = None;
    vector_edit(doc, "add-dimension-group", 0, 1, |session| {
        let before = session.undo_depth();
        let id = match source {
            Some((scale, from)) => {
                let scale = scale.in_unit(from, unit);
                let id = session
                    .dimensions_mut()
                    .add_dimension_group_with_scale(name, scale, format)?;
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "dimension-group-scale-copied group={} unit={unit:?} scale={scale:?} \
                         undo_steps={}",
                        id.0,
                        session.undo_depth().saturating_sub(before)
                    )
                });
                id
            }
            None => session
                .dimensions_mut()
                .add_dimension_group_with_format(name, format)?,
        };
        created = Some(id);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "dimension-group-added group={} unit={unit:?} numbers={} undo_depth={}",
                id.0,
                fraction_key(format.fraction),
                session.undo_depth()
            )
        });
        Ok::<_, pdfcer_core::edit::EditError>(Vec::new())
    });
    if let (true, Some(id)) = (author_into, created) {
        crate::measure::queue_active_group(id);
    }
}

/// Add a group set up like `template`, then trace whether the new group's
/// scale, format, standard and style read back equal to the template's.
fn add_group_like(doc: &mut DimDoc<'_>, name: &str, template: pdfcer_core::dimension::GroupId) {
    vector_edit(doc, "add-dimension-group-like", 0, 1, |session| {
        let id = session
            .dimensions_mut()
            .add_dimension_group_like(name, template)?;
        let model = session.dimensions().dimension_model();
        if let (Some(new), Some(like)) = (model.group(id), model.group(template)) {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "dimension-group-like group={} template={} unit={:?} numbers={} same_scale={} same_format={} same_standard={} same_style={} undo_depth={}",
                    id.0,
                    template.0,
                    new.format.unit,
                    fraction_key(new.format.fraction),
                    u8::from(new.scale == like.scale),
                    u8::from(new.format == like.format),
                    u8::from(new.standard == like.standard),
                    u8::from(new.style == like.style),
                    session.undo_depth()
                )
            });
        }
        Ok::<_, pdfcer_core::edit::EditError>(Vec::new())
    });
}

/// A fraction mode as a trace token: `decimal:<places>`, `reduced:<den>` or
/// `kept:<den>`.
fn fraction_key(fraction: pdfcer_core::dimension::FractionMode) -> String {
    use pdfcer_core::dimension::FractionMode;
    match fraction {
        FractionMode::Decimal { places } => format!("decimal:{places}"),
        FractionMode::Fraction {
            denominator,
            reduce: true,
        } => format!("reduced:{denominator}"),
        FractionMode::Fraction {
            denominator,
            reduce: false,
        } => format!("kept:{denominator}"),
    }
}

/// The trace's word for what a commit draws: `circular+mark` and
/// `centre-mark` tell the circular tool's two switches apart.
fn shape_token(kind: &pdfcer_core::dimension::DimensionKind) -> &'static str {
    use pdfcer_core::dimension::DimensionKind as K;
    match kind {
        K::Circular {
            centre_mark: Some(_),
            ..
        } => "circular+mark",
        K::Circular { .. } => "circular",
        K::CentreMark { .. } => "centre-mark",
        K::CentreLine { .. } => "centre-line",
        _ => "-",
    }
}

/// The trace's word for a commit's anchors: `-`, or `index:target:role`
/// joined by commas.
fn anchor_tokens(anchors: &[(usize, pdfcer_core::dimension::Anchor)]) -> String {
    if anchors.is_empty() {
        return "-".to_owned();
    }
    anchors
        .iter()
        .map(|(i, a)| format!("{i}:{}:{}", a.target.0, a.role.token()))
        .collect::<Vec<_>>()
        .join(",")
}

/// Apply one ce-dimension verb to the open document.
pub fn apply(doc: &mut OpenDoc, funnel: Funnel<EditError>, action: DimensionAction) {
    let doc = &mut DimDoc { doc, funnel };
    use DimensionAction as A;
    if action.regenerates_the_whole_group() {
        doc.strip_rasters.clear();
    }
    match action {
        A::Commit {
            page,
            group,
            kind,
            disclosures,
            anchors,
        } => verbs::commit(doc, page, group, kind, disclosures, &anchors),
        A::SetGroupScale {
            group,
            scale,
            format,
        } => groupverbs::set_group_scale(doc, group, scale, format),
        A::SetGroupUnit { group, unit } => groupverbs::set_group_unit(doc, group, unit),
        A::AddGroup {
            name,
            format,
            scale_from,
            author_into,
        } => add_group(doc, &name, format, scale_from, author_into),
        A::AddGroupLike { name, template } => add_group_like(doc, &name, template),
        A::RenameGroup { group, name } => groupverbs::rename_group(doc, group, &name),
        A::SetLabel { dimension, label } => set_label(doc, dimension, label.as_deref()),
        A::DeleteGroup { group, policy } => groupverbs::delete_group(doc, group, policy),
        A::SetDimensionGroup { dimension, group } => {
            verbs::set_dimension_group(doc, dimension, group)
        }
        A::MoveVertex {
            dimension,
            index,
            dx,
            dy,
        } => verbs::move_vertex(doc, dimension, index, dx, dy),
        // The one arm in this file that touches no document. See the variant:
        // it exists because the canvas cannot reach `app::status::decline`, and
        // a corner drag that is refused with no sentence is the founding defect
        // of this project wearing a new grip.
        A::DeclineVertexEdit { why } => (funnel.decline)(Declined::VertexEditRefused(why)),
        A::InsertVertex {
            dimension,
            after,
            at,
        } => verbs::insert_vertex(doc, dimension, after, at),
        A::RemoveVertex { dimension, index } => verbs::remove_vertex(doc, dimension, index),
        A::Place {
            dimension,
            offset,
            text_along,
        } => verbs::place(doc, dimension, offset, text_along),
        A::SetGroupStandard { group, standard } => {
            groupverbs::set_group_standard(doc, group, standard)
        }
        A::SetGroupStyle { group, style } => groupverbs::set_group_style(doc, group, *style),
        A::ToggleLayer { group, visible } => groupverbs::toggle_layer(doc, group, visible),
        A::SetStyle { dimension, style } => verbs::set_style(doc, dimension, *style),
        A::SetDisplay {
            dimension,
            show_diameter,
        } => verbs::set_display(doc, dimension, show_diameter),
        A::SetCircleShown { dimension, shown } => verbs::set_circle_shown(doc, dimension, shown),
        A::SetCentreMark { dimension, mark } => verbs::set_centre_mark(doc, dimension, mark),
        A::SetAnchor {
            dimension,
            point,
            anchor,
        } => verbs::set_anchor(doc, dimension, point, anchor),
        A::SetArea { dimension, area } => verbs::set_area(doc, dimension, area),
        A::SetExtensionGap {
            dimension,
            end,
            gap,
        } => verbs::set_extension_gap(doc, dimension, end, gap),
    }
}

/// The trace token for a linear ce dimension's direction.
const fn constraint_token(c: pdfcer_core::vector::AxisConstraint) -> &'static str {
    use pdfcer_core::vector::AxisConstraint as A;
    match c {
        A::Aligned => "aligned",
        A::Horizontal => "horizontal",
        A::Vertical => "vertical",
    }
}

/// One `dimension-member-shown` line per member of `group`: the text each
/// one reads now, as the engine derives it from the group's scale and format.
fn trace_members_shown(doc: &OpenDoc, group: pdfcer_core::dimension::GroupId) {
    if !crate::diag::enabled() {
        return;
    }
    let model = doc.session.dimensions().dimension_model();
    for member in model.members(group) {
        if let Some(shown) = doc.session.dimensions().dimension_display(member.id) {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "dimension-member-shown group={} dim={} text=\"{}\"",
                    group.0, member.id.0, shown.text
                )
            });
        }
    }
}

/// One `dimension-member-style` line per member of `group`: the resolved
/// dash, opacity and circle dash each will draw with, and the tier each
/// came from.
fn trace_members_style(doc: &OpenDoc, group: pdfcer_core::dimension::GroupId) {
    if !crate::diag::enabled() {
        return;
    }
    let model = doc.session.dimensions().dimension_model();
    let Some(g) = model.group(group) else {
        return;
    };
    for member in model.members(group) {
        let drawn = pdfcer_core::dimension::resolve_style(g, &member.style);
        let from = pdfcer_core::dimension::style_provenance(g, &member.style);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "dimension-member-style group={} dim={} dash={} solid={} line_type={} opacity={} opacity_from={} circle_dash={} circle_line_type={} circle_solid={}",
                group.0,
                member.id.0,
                from.dash.token(),
                drawn.dash.is_solid(),
                drawn.line_type.line_type().map_or("custom", |l| l.token()),
                drawn.opacity,
                from.opacity.token(),
                from.circle_dash.token(),
                drawn
                    .circle
                    .dash
                    .unwrap_or(drawn.line_type)
                    .line_type()
                    .map_or("custom", |l| l.token()),
                drawn.circle_stroke().dash.is_solid()
            )
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_core::dimension::DEFAULT_GROUP_ID;

    /// The blast-radius predicate agrees with the module header's table.
    #[test]
    fn every_group_verb_is_document_wide_and_every_other_is_not() {
        let g = DEFAULT_GROUP_ID;
        let d = DimensionId(0);

        // Group-scoped: every member, on every page.
        for a in [
            DimensionAction::SetGroupScale {
                group: g,
                scale: ScaleState::NeverSet,
                format: Unit::Millimeter.default_format(),
            },
            DimensionAction::SetGroupStandard {
                group: g,
                standard: DimStandard::default(),
            },
            DimensionAction::SetGroupStyle {
                group: g,
                style: Box::default(),
            },
            DimensionAction::ToggleLayer {
                group: g,
                visible: false,
            },
        ] {
            assert!(
                a.regenerates_the_whole_group(),
                "{a:?} touches every member and must clear the whole strip"
            );
        }

        // Annotation-scoped, plus `AddGroup`, which creates rather than changes
        // and so has no members to regenerate.
        for a in [
            DimensionAction::AddGroup {
                name: "Detail".to_owned(),
                format: Unit::Millimeter.default_format(),
                scale_from: None,
                author_into: false,
            },
            DimensionAction::SetStyle {
                dimension: d,
                style: Box::default(),
            },
            DimensionAction::SetDisplay {
                dimension: d,
                show_diameter: true,
            },
        ] {
            assert!(
                !a.regenerates_the_whole_group(),
                "{a:?} touches one record and must not clear the whole strip"
            );
        }
    }
}
