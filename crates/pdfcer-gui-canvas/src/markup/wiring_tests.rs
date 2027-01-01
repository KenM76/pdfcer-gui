//! The markup gestures reached through the app's [`super::HOST`]: the armed
//! tool is the real canvas tool.

use super::*;
use crate::tool::CanvasTool;
use pdfcer_gui_base::markuppen::Wash;
use pdfcer_gui_foundation::pagespace::PagePt;
use pdfcer_gui_prefs::markupkind::MarkupKind;

#[test]
fn highlighter_draws_its_shape_and_other_tools_are_untouched() {
    let ctx = egui::Context::default();
    let hl = CanvasTool::Markup(MarkupKind::Highlight);
    assert_eq!(highlight::drawn_as(&ctx, hl), hl);
    pdfcer_gui_markuptools::markup::highlight::set_shape(
        &ctx,
        pdfcer_gui_prefs::prefs::markuptools::HighlightShape::Polygon,
    );
    assert_eq!(
        highlight::drawn_as(&ctx, hl),
        CanvasTool::Markup(MarkupKind::Polygon)
    );
    let rect = CanvasTool::Markup(MarkupKind::Rectangle);
    assert_eq!(highlight::drawn_as(&ctx, rect), rect);
    assert_eq!(
        highlight::drawn_as(&ctx, CanvasTool::Select),
        CanvasTool::Select
    );
}

#[test]
fn the_pen_washes_only_with_the_highlighter_armed() {
    let ctx = egui::Context::default();
    pdfcer_gui_markuptools::markup::highlight::set_shape(
        &ctx,
        pdfcer_gui_prefs::prefs::markuptools::HighlightShape::Ellipse,
    );
    assert_eq!(highlight::pen_for(&ctx, Pen::default()).wash, Wash::Off);
    tool::select(&ctx, CanvasTool::Markup(MarkupKind::Highlight));
    assert_eq!(highlight::pen_for(&ctx, Pen::default()).wash, Wash::Shape);
}

#[test]
fn finish_needs_the_vertex_tool_armed() {
    let ctx = egui::Context::default();
    tool::select(&ctx, CanvasTool::Markup(MarkupKind::Polygon));
    pdfcer_gui_markuptools::markup::vertex::plant_run_for_test(&ctx, 0, MarkupKind::Polygon);
    assert!(vertex::finishable(&ctx));
    tool::select(&ctx, CanvasTool::Select);
    assert!(!vertex::finishable(&ctx), "the tool is no longer armed");
}

/// **A click with no drag never reaches the band gesture**: the gesture
/// machine keeps it a click (the band's own tests refuse the degenerate drag).
#[test]
fn a_click_with_a_markup_tool_armed_stays_a_click() {
    use crate::gesture::{DragKind, GestureOutcome, GestureState, PointerFrame, PressMeaning};

    let mut gestures = GestureState::default();
    let out = gestures.update(
        PointerFrame {
            clicked: true,
            pos: Some(PagePt::new(150.0, 150.0)),
            ..PointerFrame::default()
        },
        PressMeaning::dragging(DragKind::Markup(MarkupKind::Rectangle)),
    );
    assert!(
        matches!(out, GestureOutcome::Click { .. }),
        "a click must stay a click: {out:?}"
    );
}
