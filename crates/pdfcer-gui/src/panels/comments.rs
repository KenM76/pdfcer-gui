//! The Comments panel, drawn by `pdfcer_gui_annots::comments`; this module
//! supplies what only the app knows, the mode's markup capability.

pub use pdfcer_gui_annots::comments::*;

use crate::app::actions::Action;
use crate::app::state::OpenDoc;
use crate::panels::PanelsState;

/// Draws the panel with the stance `canvas::tool::capabilities` reports, the
/// same call the canvas makes.
pub fn body(ui: &mut egui::Ui, doc: &OpenDoc, state: &mut PanelsState, actions: &mut Vec<Action>) {
    let authoring = pdfcer_gui_canvas::tool::capabilities(ui.ctx()).author_markup;
    pdfcer_gui_annots::comments::body(ui, doc, state.comments_mut(), authoring, actions);
}

#[cfg(test)]
mod tests;
