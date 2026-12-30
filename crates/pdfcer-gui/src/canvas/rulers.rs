//! # `canvas::rulers` — the canvas half of the rulers
//!
//! The gutters, the tick ladder and their drawing are
//! `pdfcer_gui_measure::rulers`, re-exported here. This half holds what only
//! the canvas knows: the geometry the frame drew, and the adapter that reads
//! the open document's scale and zoom for the ruler.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/rulers.md`.

use egui::{Pos2, Rect, Ui};
pub(super) use pdfcer_gui_measure::rulers::{
    Anchor, Axis, Gutters, Ladder, PAGE_SPAN_ALPHA, Scale, reserve,
};
use pdfcer_model::page_tree::Page;

use crate::canvas::strip::PageView;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::opendoc::OpenDoc;

/// The document's scale on `page`, from its dimensioning sidecar.
pub(super) fn doc_scale(doc: &OpenDoc, page: Option<&Page>) -> Scale {
    Scale::of(&doc.session.dimensions().dimension_model(), page)
}

/// Draw both ruler gutters against what the frame drew.
pub(super) fn draw(ui: &Ui, doc: &OpenDoc, gutters: Gutters, geometry: Option<&CanvasGeometry>) {
    let anchor = geometry.and_then(|g| {
        let (index, map) = g.anchor()?;
        let page = doc.pages.get(index)?;
        let ink = egui_shell::theme::Theme::canvas_selection_ink(ui.ctx());
        Some(Anchor {
            map,
            page,
            scale: doc_scale(doc, Some(page)),
            zoom: doc.view.zoom,
            viewport: g.viewport,
            span_tint: super::overlay::at_alpha(ink, PAGE_SPAN_ALPHA),
        })
    });
    pdfcer_gui_measure::rulers::draw(ui, gutters, anchor);
}

/// The geometry the rulers and the guides are drawn against, produced by the
/// canvas once its scroll area has settled.
pub(super) struct CanvasGeometry {
    /// Every page the frame drew, with its screen ⟷ canvas map.
    pub(super) pages: Vec<PageView>,
    /// The page the frame's input was about — the one the ruler's zero is
    /// pinned to.
    pub(super) current: usize,
    /// The scroll viewport, in screen coordinates. Both the region a pointer
    /// must be inside to count as "over the canvas" and the extent a guide
    /// preview is drawn across.
    pub(super) viewport: Rect,
}

impl CanvasGeometry {
    /// The page the ruler's zero is pinned to and its map, falling back to
    /// whatever was drawn first.
    pub(super) fn anchor(&self) -> Option<(usize, PageMapping)> {
        self.pages
            .iter()
            .find(|p| p.page == self.current)
            .or_else(|| self.pages.first())
            .map(|p| (p.page, p.map))
    }

    /// The page under a screen point, if the pointer is over one.
    pub(super) fn page_at(&self, screen: Pos2) -> Option<(usize, PageMapping)> {
        self.pages
            .iter()
            .find(|p| p.map.image_rect().contains(screen))
            .map(|p| (p.page, p.map))
    }
}
