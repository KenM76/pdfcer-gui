//! Which display switch a selected ce dimension offers: diameter or radius
//! for a circular one, area or perimeter for a closed perimeter one.

use pdfcer_dimension::{DimensionId, DimensionKind};
use pdfcer_gui_base::annotkind::AnnotKind;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionstate::SelectionState;

/// The selected ce dimension and whether it shows its diameter, when the
/// selection is one circular ce dimension. Read from the session's model, so
/// it includes unsaved edits.
///
/// `selection` is passed rather than read from `doc`: while the canvas runs its
/// frame it holds the selection taken off the document, and `doc.selection` is
/// then empty.
#[must_use]
pub fn circular(doc: &OpenDoc, selection: &SelectionState) -> Option<(DimensionId, bool)> {
    let annot = selection.annot()?;
    if annot.target.kind != AnnotKind::CeDimension {
        return None;
    }
    let model = doc.session.dimensions().dimension_model();
    let record = model
        .dimensions()
        .iter()
        .find(|r| r.annot == Some(annot.target.id))?;
    match record.kind {
        DimensionKind::Circular { show_diameter, .. } => Some((record.id, show_diameter)),
        _ => None,
    }
}

/// The selected ce dimension and whether it shows its area, when the selection
/// is one closed perimeter ce dimension: the engine refuses an area on an open
/// path, so an open one is not offered the switch.
#[must_use]
pub fn perimeter(doc: &OpenDoc, selection: &SelectionState) -> Option<(DimensionId, bool)> {
    let annot = selection.annot()?;
    if annot.target.kind != AnnotKind::CeDimension {
        return None;
    }
    let model = doc.session.dimensions().dimension_model();
    let record = model
        .dimensions()
        .iter()
        .find(|r| r.annot == Some(annot.target.id))?;
    match &record.kind {
        DimensionKind::Perimeter {
            closed: true,
            area,
            points,
            ..
        } if points.len() >= 3 => Some((record.id, *area)),
        _ => None,
    }
}
