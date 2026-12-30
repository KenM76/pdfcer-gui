//! # `canvas::guides` — the canvas half of the guides
//!
//! The drag, the preview and the drawing are `pdfcer_gui_measure::guides`.
//! This half hands them what only the canvas knows: the pages the frame drew
//! and the theme's ink at the guides' alphas.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/guides.md`.

use egui::{Color32, Context, Rect, Ui};
use pdfcer_gui_measure::guides::{self as g, DISCARD_ALPHA, GUIDE_ALPHA, Hover, Ink};

use crate::canvas::rulers::CanvasGeometry;
use crate::canvas::strip::PageView;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

#[cfg(test)]
pub(super) use g::plant_drag_for_test;
pub(super) use g::{cancel_drag, ruler_drag};
pub use pdfcer_gui_base::guidemodel::{Guide, GuideAxis, Guides, MAX_PER_DOCUMENT};
pub use pdfcer_gui_base::guidestore::{
    CAP, GUIDES_FILE, default_path, opening, recall, recall_at, remember, remember_at,
};

/// The content-area selection ink at `alpha`. By its role name, not
/// `visuals().selection.stroke`: that is egui's selected-widget channel.
fn ink_at(ctx: &Context, alpha: u8) -> Color32 {
    super::overlay::at_alpha(egui_shell::theme::Theme::canvas_selection_ink(ctx), alpha)
}

/// Draw the in-flight guide, and commit it when the pointer comes up.
pub(super) fn settle(
    ui: &Ui,
    doc: &OpenDoc,
    geometry: Option<&CanvasGeometry>,
    actions: &mut Vec<Action>,
) {
    let Some(geometry) = geometry else {
        return;
    };
    let page_at = |p| geometry.page_at(p);
    let hover = Hover {
        viewport: geometry.viewport,
        page_at: &page_at,
    };
    let ink = Ink {
        guide: ink_at(ui.ctx(), GUIDE_ALPHA),
        discard: ink_at(ui.ctx(), DISCARD_ALPHA),
    };
    g::settle(ui, doc, Some(hover), ink, actions);
}

/// Grab a guide to move it, or double-click it to remove it.
pub(super) fn canvas_drag(
    ui: &mut Ui,
    doc: &OpenDoc,
    pages: &[PageView],
    actions: &mut Vec<Action>,
) {
    g::canvas_drag(ui, doc, pages.iter().map(|v| (v.page, v.map)), actions);
}

/// Draw every guide on every page the frame is showing.
pub(super) fn draw(ui: &Ui, doc: &OpenDoc, pages: &[PageView], clip: Rect) {
    let ink = ink_at(ui.ctx(), GUIDE_ALPHA);
    g::draw(ui, doc, pages.iter().map(|v| (v.page, v.map)), clip, ink);
}
