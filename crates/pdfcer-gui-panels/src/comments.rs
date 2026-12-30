//! The Comments panel, drawn by `pdfcer_gui_annots::comments`; this module
//! supplies what only the app knows, the mode's markup capability.

use crate::PanelsState;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

/// Draws the panel with the stance `canvas::tool::capabilities` reports, the
/// same call the canvas makes.
pub fn body(ui: &mut egui::Ui, doc: &OpenDoc, state: &mut PanelsState, actions: &mut Vec<Action>) {
    let authoring = pdfcer_gui_canvas::tool::capabilities(ui.ctx()).author_markup;
    pdfcer_gui_annots::comments::body(ui, doc, state.comments_mut(), authoring, actions);
}

#[cfg(test)]
mod tests;
