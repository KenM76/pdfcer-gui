//! # `app::dispatch::aligning` — the seven one-click aligns (Ctrl+Alt+keypad)
//!
//! Each lines the selection up the way the Align panel is set to, as a press
//! in the panel would.

use pdfcer_gui_align::PanelAction;
use pdfcer_gui_align::pdfcer_align::Place;

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::state::Status;
use pdfcer_gui_panels::align;

/// Where each command lines the selection up, across and down.
fn places(id: &str) -> Option<(Option<Place>, Option<Place>)> {
    // ui-text-exempt: registered command ids, never displayed.
    Some(match id {
        "edit.align_left" => (Some(Place::Start), None),
        "edit.align_right" => (Some(Place::End), None),
        "edit.align_top" => (None, Some(Place::Start)),
        "edit.align_bottom" => (None, Some(Place::End)),
        "edit.align_centre_x" => (Some(Place::Mid), None),
        "edit.align_centre_y" => (None, Some(Place::Mid)),
        "edit.align_centre" => (Some(Place::Mid), Some(Place::Mid)),
        _ => return None,
    })
}

/// Dispatch one of the seven.
pub(super) fn dispatch(ctx: &egui::Context, app: &PdfcerApp, id: &str, actions: &mut Vec<Action>) {
    let (Some((x, y)), Status::Open(doc)) = (places(id), &app.status) else {
        return;
    };
    crate::diag::trace(|| format!("align-chord id={id}")); // ui-text-exempt: diagnostic trace
    let options = app.panels.align.form.align_options(x, y);
    align::run(ctx, doc, &PanelAction::Align(options), actions);
}
