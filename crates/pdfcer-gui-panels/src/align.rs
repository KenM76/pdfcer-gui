//! # `panels::align` — the Align and Distribute panel, wired to the document
//!
//! The panel and the geometry are the `pdfcer-gui-align` and `pdfcer-align`
//! crates. This side measures the selection in canvas space, runs a
//! [`PanelAction`], and turns the canvas moves into one engine edit.

use pdfcer_gui_align::pdfcer_align::{Ellipse, Point};
use pdfcer_gui_align::{Outcome, PanelAction, PanelForm, PanelView, Subject};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionidentity::SelectionLevel;
use pdfcer_gui_moves::text::panels::align as t;

mod commit;
mod ellipse;
mod handles;
mod host;
pub(crate) mod leftout;
mod measure;
mod nodes;

pub use commit::shift;
pub use handles::show as show_handles;
pub use measure::{Measured, measure};

/// The panel's whole extent.
pub const REGION: &str = "align.panel"; // ui-text-exempt: diagnostic region name

/// What the panel remembers between frames. It answers to the operator, not
/// the document.
#[derive(Debug, Clone, Default)]
pub struct AlignState {
    pub form: PanelForm,
    /// The on-canvas handles are showing.
    pub handles_on: bool,
}

/// Why a press changed nothing: a trace reason and the operator's sentence.
pub(super) struct Declined(&'static str, &'static str);

/// Draw the panel.
pub fn body(ui: &mut egui::Ui, doc: &OpenDoc, state: &mut AlignState, actions: &mut Vec<Action>) {
    pdfcer_gui_base::diag::ui_rect_visible(REGION, ui.max_rect(), ui.clip_rect());
    let measured = measure(ui.ctx(), doc);
    let points = nodes::measure(doc);
    for line in notes(doc, measured.as_ref(), points.as_ref()) {
        ui.label(line);
    }
    let view = view(doc, measured.as_ref(), points.as_ref(), state.handles_on);
    let mut host = host::AppHost::new(ui.clip_rect());
    if let Some(action) = pdfcer_gui_align::show(ui, &mut host, &view, &mut state.form) {
        press(ui.ctx(), doc, &action, state, actions);
    }
}

/// What the selection holds that no button will move.
fn notes(doc: &OpenDoc, m: Option<&Measured>, points: Option<&nodes::Nodes>) -> Vec<String> {
    if let Some(points) = points {
        return (points.elsewhere > 0)
            .then(|| t::nodes_elsewhere(points.elsewhere))
            .into_iter()
            .collect();
    }
    match m {
        Some(m) => m.left_out.notes(),
        None if leftout::anything_selected(doc) => vec![leftout::unmeasured(doc).1],
        None => Vec::new(),
    }
}

fn view(
    doc: &OpenDoc,
    m: Option<&Measured>,
    points: Option<&nodes::Nodes>,
    handles_on: bool,
) -> PanelView {
    let page_center = measure::page_box(doc).map_or(Point::new(0.0, 0.0), |r| r.center());
    PanelView {
        selected: m.map_or(0, |m| m.boxes.len()),
        text_selected: m.map_or(0, |m| m.anchors.iter().flatten().count()),
        points_selected: points.map_or(0, |p| p.nodes.len()),
        point_mode: doc.selection.level() == SelectionLevel::Node,
        has_page: true,
        has_drawing: m.is_some_and(|m| m.areas.drawing.is_some()),
        can_turn: m.is_some_and(Measured::can_turn),
        selected_ellipses: m.map_or(0, |m| ellipse::all(doc, m).len()),
        page_center,
        handles_on,
        ..PanelView::default()
    }
}

/// Run one press: push its edit as one undo step, or say why nothing moved.
pub fn press(
    ctx: &egui::Context,
    doc: &OpenDoc,
    action: &PanelAction,
    state: &mut AlignState,
    actions: &mut Vec<Action>,
) {
    if let PanelAction::SetHandles(on) = *action {
        state.handles_on = on;
        return;
    }
    run(ctx, doc, action, actions);
}

/// Run `action` against the selection.
pub fn run(ctx: &egui::Context, doc: &OpenDoc, action: &PanelAction, actions: &mut Vec<Action>) {
    if let Some(points) = nodes::measure(doc)
        && let Some(done) = nodes::plan(doc, &points, action)
    {
        match done {
            Some(edit) => push(action, points.nodes.len(), edit, actions),
            None => decline(
                doc,
                action,
                "nothing-moves",
                vec![t::already_aligned().to_owned()],
            ),
        }
        return;
    }
    let Some(m) = measure(ctx, doc) else {
        let (reason, said) = leftout::unmeasured(doc);
        decline(doc, action, reason, vec![said]);
        return;
    };
    let seed = ctx.input(|i| i.time).to_bits();
    match plan(doc, &m, action, seed) {
        Ok(Some(edit)) => push(action, m.boxes.len(), edit, actions),
        Ok(None) => {
            let mut said = vec![t::already_aligned().to_owned()];
            said.extend(m.left_out.notes());
            decline(doc, action, "nothing-moves", said); // ui-text-exempt: diagnostic trace token
        }
        Err(Declined(reason, said)) => decline(doc, action, reason, vec![said.to_owned()]),
    }
}

/// The one edit `action` makes, or `None` when nothing would move.
fn plan(
    doc: &OpenDoc,
    m: &Measured,
    action: &PanelAction,
    seed: u64,
) -> Result<Option<Action>, Declined> {
    let items = m.items();
    let found: Vec<(usize, Ellipse)> = ellipse::all(doc, m);
    let subject = Subject {
        items: &items,
        areas: m.areas,
        depth: &m.depth,
        seed,
        ellipse: match found.as_slice() {
            [one] => Some(*one),
            _ => None,
        },
    };
    match action.on_objects(&subject) {
        None => Ok(None),
        Some(Outcome::NoEllipse) => Err(Declined("not-an-ellipse", t::not_an_ellipse())), // ui-text-exempt: diagnostic trace token
        Some(Outcome::Moves(moves)) => Ok(commit::moves(doc, m, &moves, action.gesture())),
        Some(Outcome::Placements(placed)) => commit::turns(doc, m, &placed, action.gesture()),
    }
}

fn push(action: &PanelAction, n: usize, edit: Action, actions: &mut Vec<Action>) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("align-pressed op={action:?} n={n}")
    });
    actions.push(edit);
}

fn decline(doc: &OpenDoc, action: &PanelAction, reason: &str, said: Vec<String>) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("align-declined op={action:?} reason={reason}")
    });
    pdfcer_gui_base::editdisclosure::record_notes(doc.edit_epoch, said);
}
