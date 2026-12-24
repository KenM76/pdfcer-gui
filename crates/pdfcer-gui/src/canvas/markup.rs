//! Wiring for [`pdfcer_gui_annots::markup`]: the armed tool, the text editor's
//! composition and the page's text sweep as its [`Host`], and the entry points
//! that supply it, at the paths the canvas calls.

pub use pdfcer_gui_annots::markup::*;

use crate::canvas::{textsel, tool};

/// The application's answers to the markup gestures.
pub const HOST: Host = Host {
    armed: |ctx| tool::selected(ctx).markup_kind(),
    composing: crate::canvas::textedit::composing,
    // The same options the extraction ran with (`textsel::PageContext`), so
    // the runs a drag sweeps are segmented as the canvas paints them and the
    // find bar searches them.
    text_drag: |doc, page_index, from, to| {
        let page_text = doc.page_text()?;
        let page = doc.pages.get(page_index)?;
        let ctx = textsel::PageContext::new(&page_text, page, page_index, doc.edit_epoch);
        textsel::drag(&ctx, from, to)
    },
};

/// What the highlighter draws.
pub mod highlight {
    pub use pdfcer_gui_annots::markup::highlight::*;

    use super::{HOST, MarkupKind, pen::Pen};
    use crate::canvas::tool::CanvasTool;

    /// The tool the canvas behaves as when `tool` is armed: the highlighter's
    /// shape kind for `Markup(Highlight)`, `tool` itself otherwise.
    #[must_use]
    pub fn drawn_as(ctx: &egui::Context, tool: CanvasTool) -> CanvasTool {
        if tool == CanvasTool::Markup(MarkupKind::Highlight) {
            CanvasTool::Markup(shape(ctx).kind())
        } else {
            tool
        }
    }

    /// [`pdfcer_gui_annots::markup::highlight::pen_for`] with the armed tool.
    #[must_use]
    pub fn pen_for(ctx: &egui::Context, pen: Pen) -> Pen {
        pdfcer_gui_annots::markup::highlight::pen_for(HOST, ctx, pen)
    }
}

/// The click-shaped kinds: PolyLine and Polygon, and the endings that finish them.
pub mod vertex {
    pub use pdfcer_gui_annots::markup::vertex::*;

    use super::{HOST, pen::Pen};
    use crate::app::actions::Action;
    use pdfcer_gui_annots::markup::vertex as v;

    /// Whether Finish would author the armed vertex run.
    #[must_use]
    pub fn finishable(ctx: &egui::Context) -> bool {
        v::finishable(HOST, ctx)
    }

    /// Finish the armed vertex run; whether it authored.
    pub fn finish(ctx: &egui::Context, actions: &mut Vec<Action>, pen: Pen) -> bool {
        v::finish(HOST, ctx, actions, pen)
    }

    /// Enter finishes and Backspace drops the last vertex of a run in progress.
    pub fn keys(ctx: &egui::Context, actions: &mut Vec<Action>, pen: Pen) {
        v::keys(HOST, ctx, actions, pen);
    }

    /// Escape finishes a run long enough to author, else abandons it; whether
    /// it took the key.
    pub fn escape(ctx: &egui::Context, actions: &mut Vec<Action>, pen: Pen) -> bool {
        v::escape(HOST, ctx, actions, pen)
    }
}

/// Freehand: press, follow the pointer, release.
pub mod ink {
    pub use pdfcer_gui_annots::markup::ink::*;

    use crate::canvas::gesture::DragKind;

    /// Keep the trail alive exactly while a freehand drag is.
    pub fn sync(ctx: &egui::Context, active: Option<DragKind>) {
        let freehand = matches!(active, Some(DragKind::Markup(kind)) if kind.is_freehand());
        pdfcer_gui_annots::markup::ink::sync(ctx, freehand);
    }
}

/// Which markup gesture one drag reaches.
pub mod route {
    pub use pdfcer_gui_annots::markup::route::*;

    use super::HOST;
    use crate::app::actions::Action;

    /// Route one markup drag to its gesture, with the page's text sweep.
    pub fn drag(frame: Drag<'_>, actions: &mut Vec<Action>) -> Previews {
        pdfcer_gui_annots::markup::route::drag(HOST, frame, actions)
    }
}

#[cfg(test)]
mod wiring_tests;
