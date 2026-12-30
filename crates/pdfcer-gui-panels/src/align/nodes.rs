//! # `panels::align::nodes` — the panel at the Node rung
//!
//! The engine moves the anchors of one object per call, so a press acts on
//! the entered object's anchors. Anchors selected on other paths stay put and
//! are counted.

use pdfcer_gui_align::{PanelAction, pdfcer_align::Point as CanvasPoint};
use pdfcer_vector::Point;

use super::commit::page_move;
use super::measure::on_canvas;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionidentity::SelectionLevel;
use pdfcer_gui_base::{appaction::Action, subactions::VectorAction};

/// The anchors node mode acts on: the entered object's, in selection order,
/// with their page positions and how many selected anchors lie elsewhere.
pub struct Nodes {
    pub page: usize,
    pub object: usize,
    pub nodes: Vec<(usize, Point)>,
    pub elsewhere: usize,
}

/// Measure the node selection, or `None` when the selection is not at the
/// Node rung on a page object of the current page.
#[must_use]
pub fn measure(doc: &OpenDoc) -> Option<Nodes> {
    let page = doc.view.page_index;
    if doc.selection.level() != SelectionLevel::Node {
        return None;
    }
    let entered = doc.selection.entered_object()?;
    let object = entered.object.page_object_index()?;
    let provider = doc.page_objects()?;
    let points = provider.object_node_points(object);
    let mut nodes: Vec<(usize, Point)> = Vec::new();
    let mut elsewhere = 0;
    for e in doc.selection.in_selection_order() {
        let Some(node) = e.node else { continue };
        if e.page != page || e.object != entered.object {
            elsewhere += 1;
            continue;
        }
        if nodes.iter().any(|(i, _)| *i == node) {
            continue;
        }
        let at = points
            .iter()
            .find_map(|(i, p)| (*i == node).then_some(*p))?;
        nodes.push((node, at));
    }
    (!nodes.is_empty()).then_some(Nodes {
        page,
        object,
        nodes,
        elsewhere,
    })
}

/// The edit `action` makes to the anchors: the outer `None` for an action on
/// objects, the inner when no anchor would move.
pub(super) fn plan(doc: &OpenDoc, m: &Nodes, action: &PanelAction) -> Option<Option<Action>> {
    let sheet = doc.pages.get(m.page)?;
    let canvas: Vec<CanvasPoint> = m
        .nodes
        .iter()
        .map(|(_, p)| on_canvas(p.x, p.y, sheet))
        .collect::<Option<_>>()?;
    let moves: Vec<(usize, Point)> = m
        .nodes
        .iter()
        .zip(action.on_points(&canvas)?)
        .filter_map(|((i, p), by)| {
            let (dx, dy) = page_move(by, sheet)?;
            Some((*i, Point::new(p.x + dx, p.y + dy)))
        })
        .collect();
    Some((!moves.is_empty()).then(|| {
        VectorAction::MoveNodes {
            page: m.page,
            object: m.object,
            moves,
        }
        .into()
    }))
}
