//! # `canvas::viewpos` — **where the view sits this frame**, decided before
//! the strip is drawn
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/viewpos.md`.

use pdfcer_gui_foundation::pagespace::{PageRect, PageVec};

use crate::scrollpos::StripFrame;
use crate::tool::CanvasTool;
use crate::{deep, fit, offset, zoom};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewer;

/// What the frame knows about its pages before the view is placed. Lengths are
/// logical points; rectangles are in the strip.
pub(super) struct Geometry {
    pub current: usize,
    pub current_rect: PageRect,
    /// The row the current page is in: the page itself, or its spread.
    pub row_rect: PageRect,
    pub display_size: PageVec,
    /// The viewport, measured before the scroll area is built.
    pub vp: PageVec,
    pub active_tool: CanvasTool,
}

/// Where the view sits this frame.
pub(super) struct Position {
    pub strip: StripFrame,
    /// Whether the `f64` anchor holds the view, rather than the scroll offset.
    pub deep: bool,
    /// The strip scroll offset the view is at.
    pub offset: PageVec,
}

/// **Settle where the view is, before anything is drawn.**
pub(super) fn position(
    ui: &egui::Ui,
    doc: &mut OpenDoc,
    layout: &viewer::strip::Strip,
    g: Geometry,
) -> Position {
    let Geometry {
        current,
        current_rect,
        row_rect,
        display_size,
        vp,
        active_tool,
    } = g;
    let previous_overhang = doc.pasteboard_overhang;
    let overhang = super::tier::overhang(doc, current);
    doc.pasteboard_overhang = overhang;
    super::trace::pasteboard(overhang, doc.view.off_page);
    let strip = StripFrame {
        current,
        current_min: current_rect.min,
        size: display_size,
        vp,
        overhang,
        zoom: f64::from(doc.view.zoom),
    };
    let deep =
        viewer::deep_position_needed(viewer::page_extent_pts(&doc.pages[current]), doc.view.zoom);
    let handover = deep::track(ui, doc, layout, &strip, active_tool, deep);
    // The frame remembered is still the previous one's: it is written after
    // the pages are drawn.
    let fit_placement = fit::placement(
        doc,
        current_rect,
        row_rect,
        &strip,
        zoom::last_frame(ui.ctx()),
    );
    let decision = offset::decide(
        ui,
        doc,
        layout,
        active_tool,
        offset::Frame {
            deep,
            handover,
            fit_placement,
            current_rect,
            row_rect,
            strip,
            previous_overhang,
        },
    );
    super::trace::placed(
        &decision,
        doc.canvas_frames,
        display_size,
        row_rect,
        vp,
        overhang,
    );
    doc.canvas_frames = doc.canvas_frames.saturating_add(1);
    Position {
        strip,
        deep,
        offset: decision.offset.unwrap_or(doc.frame.last_scroll_offset),
    }
}
