//! **The width handle of an open paragraph** — drag its right edge and the
//! paragraph re-wraps at that width (`OPERATOR_REQUESTS.md` O295).
//!
//! Contract: offered only while the text tool is armed and the draft is a
//! paragraph (`Anchor::Block`) on a drawn page. A drag that ends at a width
//! different from the block's own settles the draft — committing any typing
//! first — and raises `TextAction::Reflow` with `width` in PDF points. The
//! rubber band drawn during the drag is the cursor, not content (rule 4).
//!
//! Registered in the page layer after the page widgets and before the gesture
//! layer, as the guides are, so a press on the handle never reaches the
//! page's `Response` and cannot also move the caret or start a marquee.
//!
//! The width is read along the paragraph's own x axis in PDF space, so the
//! handle sits on whichever screen edge `urx` maps to on a rotated page.

use egui::{Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::strip::PageView;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::textverbs::TextAction;
use pdfcer_gui_base::viewer;
use pdfcer_gui_textedit::{Anchor, read};

/// Half the handle's reach either side of the edge, in screen points.
const REACH: f32 = 5.0;
/// The side of the drawn grip square, in screen points.
const GRIP: f32 = 7.0;
/// The narrowest column a drag may ask for, in PDF points — about two
/// characters of 10 pt body text, below which every word is its own line.
const MIN_WIDTH_PT: f64 = 18.0;
/// A drag that moves the edge less than this, in PDF points, is no request.
const DEAD_PT: f64 = 0.5;
/// egui temp-data key for the width the current drag would ask for.
const STATE: &str = "textedit.width-grip";
/// egui temp-data key for where on the handle the current drag was grabbed.
const GRAB: &str = "textedit.width-grip-grab"; // ui-text-exempt: a temp-data key

/// The width that keeps the edge `grab` points right of the pointer at `x`,
/// both along the paragraph's own axis in PDF points.
fn width_at(x: f64, grab: f64, llx: f64) -> f64 {
    (x + grab - llx).max(MIN_WIDTH_PT)
}

/// Offer the handle and, on release, raise the re-wrap. Returns whether the
/// handle took the pointer this frame.
pub(crate) fn offer(ui: &Ui, doc: &OpenDoc, pages: &[PageView], actions: &mut Vec<Action>) -> bool {
    let Some(draft) = read(ui.ctx()) else {
        return false;
    };
    let Anchor::Block {
        block,
        llx,
        lly,
        urx,
        ury,
        recognised: false,
        ..
    } = draft.anchor
    else {
        return false;
    };
    let (Some(view), Some(sheet)) = (
        pages.iter().find(|v| v.page == draft.page),
        doc.pages.get(draft.page),
    ) else {
        return false;
    };
    let screen = |x: f64, y: f64| -> Option<Pos2> {
        #[allow(clippy::cast_possible_truncation)]
        let canvas = viewer::pdf_space_to_canvas(Pos2::new(x as f32, y as f32), sheet)?;
        Some(view.map.to_screen(canvas))
    };
    let (Some(top), Some(bottom)) = (screen(urx, ury), screen(urx, lly)) else {
        return false;
    };
    let edge = Rect::from_two_pos(top, bottom);
    let response = handle(ui, edge, Id::new((STATE, draft.page, block)));
    let accent = egui_shell::theme::Theme::of(ui.ctx()).palette.accent;
    let painter = ui.painter();

    let ctx = ui.ctx();
    let along = |p: Pos2| {
        viewer::canvas_to_pdf_space(view.map.to_page(p), sheet).map(|pdf| f64::from(pdf.x))
    };
    // The press is up to `REACH` off the edge; the edge keeps that offset so
    // it does not jump to the pointer.
    if response.drag_started()
        && let Some(x) = ctx.input(|i| i.pointer.press_origin()).and_then(along)
    {
        ctx.data_mut(|d| d.insert_temp(Id::new(GRAB), urx - x));
    }
    let grab = ctx
        .data(|d| d.get_temp::<f64>(Id::new(GRAB)))
        .unwrap_or(0.0);
    let wanted = response
        .interact_pointer_pos()
        .and_then(along)
        .map(|x| width_at(x, grab, llx));
    if let Some(width) = wanted {
        ctx.data_mut(|d| d.insert_temp(Id::new(STATE), width));
    }
    // The release frame carries no pointer position; the last one stands.
    let width = wanted.or_else(|| ctx.data(|d| d.get_temp::<f64>(Id::new(STATE))));
    if response.dragged()
        && let Some(width) = width
        && let (Some(a), Some(b)) = (screen(llx, ury), screen(llx + width, lly))
    {
        painter.rect_stroke(
            Rect::from_two_pos(a, b),
            0.0,
            Stroke::new(1.5, accent),
            egui::StrokeKind::Middle,
        );
    }
    if response.drag_stopped() {
        ctx.data_mut(|d| {
            d.remove::<f64>(Id::new(STATE));
            d.remove::<f64>(Id::new(GRAB));
        });
        if let Some(width) = width.filter(|w| (w - (urx - llx)).abs() > DEAD_PT) {
            release(ctx, actions, (draft.page, block), width, urx - llx);
        }
    }
    response.hovered() || response.dragged() || response.drag_stopped()
}

/// Register the handle over the paragraph's right `edge` and draw its grip.
fn handle(ui: &Ui, edge: Rect, id: Id) -> egui::Response {
    let upright = edge.width() <= edge.height();
    let reach = if upright {
        edge.expand2(Vec2::new(REACH, 0.0))
    } else {
        edge.expand2(Vec2::new(0.0, REACH))
    };
    let response = ui.interact(reach, id, Sense::drag());
    // ui-text-exempt: a diagnostic region name, never displayed.
    pdfcer_gui_base::diag::ui_rect("text.paragraph-width", reach);
    let cursor = if upright {
        egui::CursorIcon::ResizeHorizontal
    } else {
        egui::CursorIcon::ResizeVertical
    };
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(cursor);
    }
    let accent = egui_shell::theme::Theme::of(ui.ctx()).palette.accent;
    ui.painter().rect_filled(
        Rect::from_center_size(edge.center(), Vec2::splat(GRIP)),
        1.0,
        accent,
    );
    response
}

/// Settle the draft and raise the re-wrap of `(page, block)` at `width` PDF
/// points, from its present width `was`.
fn release(
    ctx: &egui::Context,
    actions: &mut Vec<Action>,
    (page, block): (usize, usize),
    width: f64,
    was: f64,
) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!("text-edit-width-dragged page={page} block={block} width={width:.9} was={was:.9}")
    });
    pdfcer_gui_textedit::settle(ctx, actions);
    actions.push(Action::Text(TextAction::Reflow {
        page,
        block,
        width: Some(width),
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Grabbing the handle beside the edge asks for no change**, and the
    /// edge then moves by the pointer's travel.
    #[test]
    fn a_width_handle_grabbed_beside_the_edge_does_not_jump() {
        let (llx, urx) = (72.0, 300.0);
        for press in [urx - 4.5, urx, urx + 4.5] {
            let grab = urx - press;
            assert!((width_at(press, grab, llx) - (urx - llx)).abs() < 1e-9);
            assert!((width_at(press + 30.0, grab, llx) - (urx - llx + 30.0)).abs() < 1e-9);
        }
    }

    /// The narrowest column still holds.
    #[test]
    fn a_width_never_falls_below_the_narrowest_column() {
        assert!((width_at(10.0, 2.0, 72.0) - MIN_WIDTH_PT).abs() < f64::EPSILON);
    }
}
