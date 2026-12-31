//! The selection box the canvas drew this pass, for a layer drawn after it
//! (the Align panel's handles) to place itself against.

use egui::{Context, Id, Painter, Rect};
use pdfcer_gui_foundation::pagespace::{PagePt, PageRect, page_pt};

use pdfcer_gui_base::canvasmapping::PageMapping;

/// The side of the canvas-space square at the origin whose screen rect is
/// [`DrawnBox::unit`].
pub const SPAN: f32 = 1000.0;

/// The selection box on screen, the canvas's clip, and where the canvas-space
/// square of side [`SPAN`] at the origin is on screen.
#[derive(Debug, Clone, Copy)]
pub struct DrawnBox {
    pub selection: Rect,
    pub clip: Rect,
    pub unit: Rect,
    pass: u64,
}

fn key() -> Id {
    Id::new("align.handles.box") // ui-text-exempt: memory key
}

/// Record the selection box the canvas drew this pass.
pub fn publish(painter: &Painter, mapping: &PageMapping, selection: Rect) {
    let ctx = painter.ctx();
    let drawn = DrawnBox {
        selection,
        clip: painter.clip_rect(),
        unit: mapping.rect_to_screen(PageRect::from_min_max(
            PagePt::ZERO,
            page_pt(f64::from(SPAN), f64::from(SPAN)),
        )),
        pass: ctx.cumulative_pass_nr(),
    };
    ctx.data_mut(|d| d.insert_temp(key(), drawn));
}

/// The box published on this pass, if the canvas drew one.
#[must_use]
pub fn this_pass(ctx: &Context) -> Option<DrawnBox> {
    ctx.data(|d| d.get_temp::<DrawnBox>(key()))
        .filter(|drawn| drawn.pass == ctx.cumulative_pass_nr())
}
