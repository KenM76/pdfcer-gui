//! # `canvas::layer` — the per-frame form layer over the drawn pages
//!
//! Each frame `pdfcer-gui` hands [`overlay`] the pages it drew ([`Frame`]),
//! what the tool and mode allow ([`Gates`]) and its painters ([`Host`]). In
//! Edit mode a click selects a field (`selecting`); elsewhere it fills one,
//! with the field wash, the spotlight, the signature tags and hand-signature
//! grips (`marks`, `sigtags`, `sigadjust`) and the button looks (`looks`).
//! Everything here reads the document; edits leave as [`Action`]s.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/canvas/layer.md`.

mod frame;
pub mod looks;
mod marks;
mod selecting;
mod sigadjust;
mod sigtags;

pub use frame::{DrawnPage, FieldMark, Frame, Gates, GripsFn, Host, PageView};
pub use selecting::{DIAG_SELECT_FIELD, band_select, right_click_hits_a_field};

use egui::Ui;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::fieldaction::FieldAction;
use pdfcer_gui_base::opendoc::OpenDoc;

use super::boxes::{BoxKind, Placed, WidgetBox, hit};
use super::{advance, click_at, editor, placed, settle};

/// **The one entry point.** Read the click, draw the focused field's editor,
/// and raise whatever the operator asked for.
pub fn overlay(
    ui: &mut Ui,
    doc: &OpenDoc,
    frame: Frame<'_>,
    gates: Gates,
    host: Host,
    actions: &mut Vec<Action>,
) {
    // Cleared before any early return, so a flag set on a frame where the
    // canvas then stopped drawing cannot be read by a later frame's Escape.
    let ctx = ui.ctx().clone();
    super::forget_escape(&ctx);

    // The pick filter's Form fields row off: no field is selected, filled or
    // drawn as a target, and a selected one is let go so no grip stays inert.
    if !gates.fields {
        settle(&ctx, doc, actions);
        if doc.selected_field.is_some() {
            crate::diag::trace(|| "form-field-selected none".to_owned());
            actions.push(FieldAction::Select(None).into());
        }
        return;
    }
    // In Edit mode a click selects the field; elsewhere it fills it. Asked
    // before `offered`: selection does not inherit filling's gates (a
    // certified document refuses filling, not looking at what a field is).
    if gates.authoring && !gates.typing {
        settle(&ctx, doc, actions);
        if doc.annotations_visible() {
            select_layer(ui, doc, frame, host, actions);
        }
        return;
    }
    if !gates.offered {
        // Whatever was focused is not focusable now. Commit, not discard.
        settle(&ctx, doc, actions);
        return;
    }
    fill_layer(ui, doc, frame, host, actions);
}

/// Edit mode: the seeded pick, the click, the cursor, every field's box and
/// the selection's outline and grips.
fn select_layer(ui: &Ui, doc: &OpenDoc, frame: Frame<'_>, host: Host, actions: &mut Vec<Action>) {
    let ctx = ui.ctx();
    let placed = placed(ctx, doc);
    selecting::seeded_select(doc, &placed.targets, actions);
    selecting::select_click(ctx, doc, frame, &placed.targets, actions);
    selecting::select_cursor(ctx, frame.pages, &placed.targets);
    // Every box, unconditionally: an authoring surface must show its subject
    // (O209). `marks::authoring_boxes` says why `targets`, not `boxes`.
    marks::authoring_boxes(ui, frame.pages, &placed.targets, host.target);
    // The selection drawn, with its grips (O53, H7): `pressing::grabbable`
    // hit-tests the same grip set whether or not it is painted.
    selecting::selection_overlay(ctx, ui.visuals(), doc, frame.pages, &placed.targets, host);
}

/// Filling: Tab, the wash, the spotlight, the signature marks, the focused
/// editor, then the click and the cursor.
fn fill_layer(ui: &mut Ui, doc: &OpenDoc, frame: Frame<'_>, host: Host, actions: &mut Vec<Action>) {
    let ctx = ui.ctx().clone();
    let placed = placed(&ctx, doc);
    looks::track(&ctx, doc, frame.pages);
    let list = &placed.boxes;
    // First, so the editor drawn below is the one Tab has just arrived at;
    // before the empty-list return, so a press claimed on the frame an undo
    // removed the last field is consumed rather than left parked.
    advance(&ctx, doc, list, actions);
    if list.is_empty() {
        sign(ui, doc, frame, host, &placed, actions);
        return;
    }
    // The wash first so every later mark lands on top of it; the spotlight on
    // the wash and under the editor's caret. Both are the cursor (O96, O98):
    // painted over the finished texture, they reach no print, export or save.
    marks::shade(ui, doc, frame.pages, list, host.shade);
    marks::spotlight(ui, frame.pages, list, host.spotlight);
    // The signature marks take their click before the fill click (O266).
    let signing = sign(ui, doc, frame, host, &placed, actions);
    // The focused editor first, so a click on another field is seen by the
    // editor it leaves (a focus loss, hence a commit) before it focuses one.
    let maps: Vec<_> = frame.pages.iter().map(|v| (v.page, v.map)).collect();
    let claimed = editor(ui, doc, &maps, list, actions);
    if !claimed && !signing {
        click(&ctx, doc, frame, list, actions);
    }
    cursor(&ctx, frame.pages, list);
}

/// The red tags on unsigned boxes and the grips on placed hand signatures.
/// Returns whether either took this frame's click.
fn sign(
    ui: &Ui,
    doc: &OpenDoc,
    frame: Frame<'_>,
    host: Host,
    placed: &Placed,
    actions: &mut Vec<Action>,
) -> bool {
    let tags = sigtags::overlay(ui, frame, &placed.unsigned, &doc.hand_signed, actions);
    let marks = (&doc.pages[..], &doc.hand_signed);
    tags | sigadjust::overlay(ui, marks, frame, &placed.unsigned, host.draw_grips, actions)
}

/// Read a primary click on a page this frame drew, and hand it to the field
/// layer with its page-space point.
fn click(
    ctx: &egui::Context,
    doc: &OpenDoc,
    frame: Frame<'_>,
    list: &[WidgetBox],
    actions: &mut Vec<Action>,
) {
    let Some(pos) = ctx.pointer_interact_pos() else {
        return;
    };
    let Some(page) = frame.clicked(egui::PointerButton::Primary) else {
        return;
    };
    let Some(map) = frame.map_of(page) else {
        return;
    };
    click_at(ctx, doc, (page, map.to_page(pos)), list, actions);
}

/// Set the pointer's shape over a fillable widget.
fn cursor(ctx: &egui::Context, pages: &[PageView], list: &[WidgetBox]) {
    let Some(pos) = ctx.pointer_latest_pos() else {
        return;
    };
    for view in pages {
        if !view.map.image_rect().contains(pos) {
            continue;
        }
        if let Some(widget_box) = hit(list, view.page, view.map.to_page(pos)) {
            ctx.set_cursor_icon(match widget_box.kind {
                BoxKind::Text { .. } => egui::CursorIcon::Text,
                _ => egui::CursorIcon::PointingHand,
            });
            return;
        }
    }
}
