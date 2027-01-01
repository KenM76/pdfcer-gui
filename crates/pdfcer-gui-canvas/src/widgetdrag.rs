//! # `canvas::widgetdrag` — dragging a form field's box to where it belongs
//!
//! The third module on the annotation branch of [`crate::dragroute`]'s
//! fork. [`crate::dimdrag`] answers for a ce dimension,
//! [`crate::annotdrag`] for ordinary markup, and this for a **form
//! field's widget** — the box an operator types into.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/widgetdrag.md`.
//!
//! ## conventions: drag-moves
//!
//! Corpus: `ui-conventions/drag-moves.md`. D5 — Shift constrains to one axis —
//! is applied above this module in [`crate::dragroute`], so all four
//! verbs on that fork receive one already-constrained delta from one filter.

use pdfcer_gui_foundation::pagespace::{PageRect, PageVec};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::fieldaction::FieldAction;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_markuptools::markup::Phase;

/// The trace line a committed move writes.
// ui-text-exempt: diagnostic trace name, never displayed
const TRACE: &str = "widget-drag";

/// One frame of a widget drag.
pub struct Frame {
    /// The pointer's travel since the press, in canvas space, already
    /// constrained by Shift if it is held.
    pub delta: PageVec,
    /// Where the gesture is.
    pub phase: Phase,
}

/// The selected widget's box, in canvas space, when one is draggable.
#[must_use]
pub fn grab_box(ctx: &egui::Context, doc: &OpenDoc) -> Option<PageRect> {
    let selected = doc.selected_field.as_ref()?;
    let placed = pdfcer_gui_forms::canvas::placed(ctx, doc);
    let target = placed.targets.iter().find(|t| {
        t.page == selected.page && t.field == selected.field && t.widget == selected.widget
    })?;
    Some(target.rect)
}

/// Drive one frame of the drag.
pub fn drag(
    frame: &Frame,
    ctx: &egui::Context,
    doc: &OpenDoc,
    actions: &mut Vec<Action>,
) -> Option<PageRect> {
    let selected = doc.selected_field.as_ref()?;
    let placed = pdfcer_gui_forms::canvas::placed(ctx, doc);
    let target = placed.targets.iter().find(|t| {
        t.page == selected.page && t.field == selected.field && t.widget == selected.widget
    })?;

    if frame.phase != Phase::Complete {
        return Some(target.rect.translate(frame.delta));
    }

    let page = doc.pages.get(selected.page)?;
    let d = super::moving::page_delta(frame.delta, page)?;
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "{TRACE} field={} widget={} dx={:.9} dy={:.9}",
            selected.field, selected.widget, d.dx, d.dy
        )
    });
    // A zero delta is sent rather than filtered, for `annotdrag`'s reason:
    // the engine accepts one by name, and filtering here would mean this shell
    // deciding from a float comparison that an operator's gesture was not one.
    actions.push(Action::Field(FieldAction::MoveWidget {
        field: selected.field.clone(),
        widget: selected.widget,
        dx: d.dx,
        dy: d.dy,
    }));
    None
}
