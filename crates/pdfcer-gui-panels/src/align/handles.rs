//! # `panels::align::handles` — the panel's handles on the canvas
//!
//! The canvas records the selection box it drew (`canvas::selectionbox`); [`show`]
//! runs after it in a foreground layer, so a press on a handle never reaches
//! the page beneath.

use egui::{Area, Context, Id, Order, Pos2, Rect, Tooltip};
use pdfcer_gui_align::pdfcer_align::{HandleSpot, Reference};
use pdfcer_gui_align::{
    HandleColors, Outcome, PanelAction, PanelForm, Subject, ghost_outlines, handle_hint,
    show_handles,
};

use super::{AlignState, Measured, host::AppHost};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_canvas::selectionbox::{self, DrawnBox, SPAN};

/// A canvas-space box on screen.
#[allow(clippy::cast_possible_truncation)] // screen space is f32
fn on_screen(drawn: &DrawnBox, r: pdfcer_gui_align::pdfcer_align::Rect) -> Rect {
    let at = |x: f64, y: f64| {
        let part = egui::vec2(x as f32, y as f32) / SPAN;
        drawn.unit.min + part * drawn.unit.size()
    };
    Rect::from_two_pos(at(r.x0, r.y0), at(r.x1, r.y1))
}

/// Draw the handles when they apply, and run the one clicked.
pub fn show(ctx: &Context, doc: &OpenDoc, state: &AlignState, actions: &mut Vec<Action>) {
    if !state.handles_on {
        return;
    }
    let Some(drawn) = selectionbox::this_pass(ctx) else {
        return;
    };
    let Some(m) = super::measure(ctx, doc).filter(|m| m.boxes.len() > 1) else {
        return;
    };
    let shown = Area::new(Id::new("align.handles")) // ui-text-exempt: widget id
        .order(Order::Foreground)
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            ui.set_clip_rect(drawn.clip);
            let (accent, on_accent) = egui_shell::theme::Theme::accent_pair(ui.ctx());
            let colors = HandleColors::new(ui.visuals().window_fill, accent, on_accent);
            let mut host = AppHost::new(drawn.clip);
            let outcome = show_handles(ui, &mut host, drawn.selection, &colors);
            if let Some(spot) = outcome.hovered {
                let shift = ui.input(|i| i.modifiers.shift);
                let ghosts = ghosts(&m, &press(spot, shift, &state.form), &drawn);
                ghost_outlines(ui.painter(), &ghosts, &colors);
                Tooltip::always_open(
                    ctx.clone(),
                    ui.layer_id(),
                    Id::new("align.handle.hint"), // ui-text-exempt: widget id
                    egui::PopupAnchor::Pointer,
                )
                .show(|ui| ui.label(handle_hint(spot, state.form.reference)));
            }
            outcome.clicked
        });
    if let Some(click) = shown.inner {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("align-handle spot={:?} shift={}", click.spot, click.shift)
        });
        let action = press(click.spot, click.shift, &state.form);
        super::run(ctx, doc, &action, actions);
    }
}

/// What a press on `spot` does.
fn press(spot: HandleSpot, shift: bool, form: &PanelForm) -> PanelAction {
    let reference: Reference = form.reference;
    PanelAction::Align(spot.options(shift, reference, form.moves_as_group()))
}

/// Where `action` would put the measured boxes, on screen.
fn ghosts(m: &Measured, action: &PanelAction, drawn: &DrawnBox) -> Vec<Rect> {
    let items = m.items();
    let subject = Subject {
        items: &items,
        areas: m.areas,
        depth: &m.depth,
        seed: 0,
        ellipse: None,
    };
    let Some(Outcome::Moves(moves)) = action.on_objects(&subject) else {
        return Vec::new();
    };
    m.boxes
        .iter()
        .zip(moves)
        .map(|(r, by)| on_screen(drawn, r.moved(by)))
        .collect()
}
