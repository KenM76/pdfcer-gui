//! # `markup::highlight` — what the highlighter draws
//!
//! The Highlight tool draws in one of five shapes, chosen in Tool Options:
//! following **text** (falling back to a box over blank paper), a plain
//! **area** box that never follows text, or a washed **ellipse**, **freehand**
//! stroke or **polygon**. A shape is drawn by the gesture of its own markup
//! kind and authored as that kind with the pen [`Pen::washed`]: highlighter
//! colour, no outline, multiplied into the page. Holding Alt while dragging
//! in Text mode draws an area box.
//!
//! The choice is read in two places and nowhere else: [`drawn_kind`] maps the
//! armed kind to the kind the canvas draws, and [`pen_for`] maps the pen.
//! The armed tool itself stays `Markup(Highlight)`, so the ribbon shows the
//! highlighter pressed whatever shape it draws.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-markuptools/markup/highlight.md`.

use super::MarkupKind;
use super::pen::Pen;
use pdfcer_gui_prefs::prefs::markuptools::HighlightShape as Shape;

const SHAPE_MEMORY_KEY: &str = "pdfcer-highlight-shape"; // ui-text-exempt: internal memory id, never displayed

/// The chosen shape.
#[must_use]
pub fn shape(ctx: &egui::Context) -> Shape {
    ctx.data(|d| d.get_temp::<Shape>(egui::Id::new(SHAPE_MEMORY_KEY)))
        .unwrap_or_default()
}

/// Choose a shape. A vertex run in progress is abandoned, since the polygon
/// it was drawing is no longer what the highlighter draws.
pub fn set_shape(ctx: &egui::Context, shape: Shape) {
    if self::shape(ctx) == shape {
        return;
    }
    super::vertex::abandon(ctx);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(SHAPE_MEMORY_KEY), shape));
    crate::diag::trace(|| format!("highlight-shape shape={shape:?}"));
}

/// Set the shape remembered from the preferences file, at launch. Unlike
/// [`set_shape`] it abandons nothing and traces nothing: no tool is drawing.
pub fn seed(ctx: &egui::Context, shape: Shape) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(SHAPE_MEMORY_KEY), shape));
}

/// The kind the canvas draws when `armed` is the armed tool's markup kind:
/// the highlighter's shape kind for `Highlight`, `armed` itself otherwise.
#[must_use]
pub fn drawn_kind(ctx: &egui::Context, armed: Option<MarkupKind>) -> Option<MarkupKind> {
    if armed == Some(MarkupKind::Highlight) {
        Some(shape(ctx).kind())
    } else {
        armed
    }
}

/// The pen the canvas draws with this frame: `pen` washed for a highlighter
/// shape, marked as an area box for Area mode or Alt held, `pen` otherwise.
#[must_use]
pub fn pen_for(host: super::Host, ctx: &egui::Context, pen: Pen) -> Pen {
    if (host.armed)(ctx) != Some(MarkupKind::Highlight) {
        return pen;
    }
    match shape(ctx) {
        Shape::Text if ctx.input(|i| i.modifiers.alt) => pen.area(),
        Shape::Text => pen,
        Shape::Area => pen.area(),
        Shape::Ellipse | Shape::Freehand | Shape::Polygon => pen.washed(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markup::testhost::{HOST, arm};

    #[test]
    fn highlighter_draws_its_shape_and_other_kinds_are_untouched() {
        let ctx = egui::Context::default();
        let hl = Some(MarkupKind::Highlight);
        assert_eq!(drawn_kind(&ctx, hl), hl);
        set_shape(&ctx, Shape::Polygon);
        assert_eq!(drawn_kind(&ctx, hl), Some(MarkupKind::Polygon));
        let rect = Some(MarkupKind::Rectangle);
        assert_eq!(drawn_kind(&ctx, rect), rect);
        assert_eq!(drawn_kind(&ctx, None), None);
    }

    #[test]
    fn the_pen_washes_only_with_the_highlighter_armed() {
        use super::super::pen::Wash;
        let ctx = egui::Context::default();
        set_shape(&ctx, Shape::Ellipse);
        assert_eq!(pen_for(HOST, &ctx, Pen::default()).wash, Wash::Off);
        arm(&ctx, Some(MarkupKind::Highlight));
        let pen = pen_for(HOST, &ctx, Pen::default());
        assert_eq!(pen.wash, Wash::Shape);
        assert_eq!(pen.ink, Pen::default().highlighter);
        set_shape(&ctx, Shape::Area);
        assert_eq!(pen_for(HOST, &ctx, Pen::default()).wash, Wash::Area);
    }
}
