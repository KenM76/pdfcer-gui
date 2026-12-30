//! # `canvas::ocrlayer` — the invisible text a scan carries, drawn
//!
//! A scanned page is a picture. When it has been through OCR it is a picture
//! **plus** a layer of real text, positioned over the marks it was recognised
//! from and drawn in text rendering mode 3 — present, searchable, copyable,
//! and never visible. This module draws it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/canvas/ocrlayer.md`.

use egui::{Color32, CornerRadius, Painter, Rect};

use crate::canvas::strip::PageView;
use pdfcer_gui_base::opendoc::OpenDoc;

pub use pdfcer_gui_base::ocrlayerpref::{
    DEFAULT_COLOUR, colour, colour32, is_ocr_run, painted_fraction, sync, text_alpha, veil_alpha,
};

/// The colour a fully-drawn veil leaves behind.
fn paper() -> Color32 {
    super::shapes::paper()
}

/// **Fade the page raster**, by painting paper over it.
pub(super) fn draw_veil(painter: &Painter, pages: &[PageView], strength: f32) {
    let alpha = veil_alpha(strength);
    if alpha == 0 {
        return;
    }
    let veil = super::overlay::at_alpha(paper(), alpha);
    for view in pages {
        if view.raster.is_none() {
            continue;
        }
        painter.rect_filled(view.paint_rect, CornerRadius::ZERO, veil);
    }
}

/// **Draw the recognised text**, in the operator's colour, through
/// `canvas::ocrink`'s engine render.
pub(super) fn draw_text(painter: &Painter, doc: &OpenDoc, pages: &[PageView], strength: f32) {
    let alpha = text_alpha(strength);
    if alpha == 0 {
        return;
    }
    let Some(page_index) = doc.page_text().map(|text| text.page_index) else {
        return;
    };
    // The page the CACHE describes, found among the pages drawn — never
    // `pages[0]` and never the acting page's map. See the header.
    let Some(view) = pages.iter().find(|view| view.page == page_index) else {
        return;
    };
    let held = edited_rect(painter.ctx(), doc, page_index);
    pdfcer_gui_base::diag::trace_changed("ocr-layer-held", || {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("ocr-layer-held runs={}", usize::from(held.is_some()))
    });
    super::ocrink::paint(painter, doc, view, held, colour(painter.ctx()), alpha);
}

/// The canvas rectangle of the invisible run or paragraph an open text edit is rewriting on
/// `page`, which `textedit::shaped` draws instead. `None` while that preview
/// has fallen back to the editor box.
fn edited_rect(ctx: &egui::Context, doc: &OpenDoc, page: usize) -> Option<Rect> {
    let draft = pdfcer_gui_textedit::read(ctx)?;
    if draft.page != page || !pdfcer_gui_textedit::shaped::read(ctx, &draft)?.invisible() {
        return None;
    }
    let run = match draft.anchor {
        pdfcer_gui_textedit::Anchor::Run { run, .. } => run,
        pdfcer_gui_textedit::Anchor::Block {
            llx, lly, urx, ury, ..
        } => {
            return pdfcer_gui_base::viewgeometry::pdf_rect_to_canvas(
                (llx, lly, urx, ury),
                doc.pages.get(page)?,
            );
        }
        _ => return None,
    };
    // The provenance-bearing extraction, because the editor names runs by its
    // indices.
    let text = doc.provenance_page_text(page)?;
    let bbox = text.runs.get(run)?.bbox?;
    pdfcer_gui_base::viewgeometry::pdf_rect_to_canvas(
        (bbox.llx, bbox.lly, bbox.urx, bbox.ury),
        doc.pages.get(page)?,
    )
}
