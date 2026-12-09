//! Reading a pan off the pointer, for any canvas that scrolls under a hand.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-touch/hand.md`.

use egui::Vec2;

/// The pointer movement of an in-progress pan over this canvas, or `None` when
/// no pan is happening. A middle drag always pans; a primary drag pans when
/// `primary_pans` (the armed tool pans with the primary button).
///
/// The drag must have started on the canvas's own layer and still be over it:
/// a window drawn over the canvas (the 3D viewer on Android, where windows
/// are drawn inside the application's) takes its own drags, and a rectangle
/// test alone would pan the page under it.
#[must_use]
pub fn pan_delta(ui: &egui::Ui, primary_pans: bool) -> Option<Vec2> {
    let origin = ui.input(|i| i.pointer.press_origin());
    let over = pointer_on_canvas(ui) && origin.is_none_or(|p| on_canvas(ui, p));
    ui.input(|i| {
        let panning = i.pointer.middle_down() || (primary_pans && i.pointer.primary_down());
        if panning && over {
            let delta = i.pointer.delta();
            (delta != Vec2::ZERO).then_some(delta)
        } else {
            None
        }
    })
}

/// Whether `p` is on this canvas and no window drawn over it.
fn on_canvas(ui: &egui::Ui, p: egui::Pos2) -> bool {
    ui.max_rect().contains(p) && ui.ctx().layer_id_at(p) == Some(ui.layer_id())
}

/// Whether the pointer is on this canvas and no window drawn over it, so the
/// wheel and drags there are the canvas's.
#[must_use]
pub fn pointer_on_canvas(ui: &egui::Ui) -> bool {
    ui.input(|i| i.pointer.latest_pos())
        .is_some_and(|p| on_canvas(ui, p))
}
