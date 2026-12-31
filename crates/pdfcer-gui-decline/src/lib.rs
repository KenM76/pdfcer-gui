//! Why a gesture or a command did nothing: the store of worded declines, the
//! recorders every refusing verb writes through, and the slot the status bar
//! draws the live one in.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-decline/lib.md`.

#![forbid(unsafe_code)]

use std::cell::RefCell;

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_canvas::zoom::{self, ZoomOutcome};

/// Named region: the worded decline, when one is live.
const REGION_DECLINE: &str = "status-group:decline"; // ui-text-exempt: trace region name, never displayed

/// Named region: the button beside a decline that runs its remedy.
const REGION_DECLINE_REMEDY: &str = "status-group:decline.remedy"; // ui-text-exempt: trace region name, never displayed

// ---------------------------------------------------------------------------
// What was declined
// ---------------------------------------------------------------------------

use pdfcer_gui_base::declined::{Declined, History};

/// The decline in a framing zoom's outcome, if it is one.
#[must_use]
pub(crate) fn of(outcome: ZoomOutcome) -> Option<Declined> {
    match outcome {
        ZoomOutcome::NoBounds => Some(Declined::NothingToFrame),
        ZoomOutcome::NoCanvas => Some(Declined::CanvasNotDrawn),
        ZoomOutcome::Zoomed { .. } => None,
    }
}

thread_local! {
    /// The most recent declined command, waiting to be read by the status
    /// bar. See the module docs for why a thread-local, and why that is sound
    /// rather than smuggled.
    static LAST: RefCell<Option<Declined>> = const { RefCell::new(None) };
}

// ---------------------------------------------------------------------------
// The store — written by the dispatcher, read by the bar
// ---------------------------------------------------------------------------

/// Forget any live decline — **the operator's next act**.
pub fn retire() {
    LAST.with_borrow_mut(|slot| *slot = None);
}

/// The live decline, if there is one and it still describes what the operator
/// is looking at.
#[must_use]
pub fn live(ctx: &egui::Context, doc: &OpenDoc) -> Option<Declined> {
    let has_bounds = zoom::can_zoom_to_selection(doc);
    let canvas_has_drawn = zoom::last_frame(ctx).is_some();
    let history = History::of(doc);
    // The same accessor `pdfcer_gui::app::conditions` publishes `selection.in_form`
    // from, asked here in the same words, so that the greyed control and the
    // sentence explaining why it is greyed cannot come from two questions that
    // drift apart.
    let selection_in_form = !doc
        .selection
        .leaf_indices_on(doc.view.page_index)
        .is_empty();
    LAST.with_borrow(|slot| {
        slot.clone()
            .filter(|d| d.still_true(has_bounds, canvas_has_drawn, history, selection_in_form))
    })
}

/// Record that a verb refused because what is selected lives inside a form
/// XObject.
pub fn record_inside_form(reason: pdfcer_gui_base::text::status::InsideFormRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::InsideForm(reason)));
}

/// **The raw store, for tests only.**
#[cfg(any(test, feature = "test-fixtures"))]
#[must_use]
pub fn recorded_for_test() -> Option<Declined> {
    LAST.with_borrow(Clone::clone)
}

/// What the BAR would draw — [`live`] under a test-visible name.
#[cfg(any(test, feature = "test-fixtures"))]
pub fn live_for_test(ctx: &egui::Context, doc: &OpenDoc) -> Option<Declined> {
    live(ctx, doc)
}

// ---------------------------------------------------------------------------
// The line
// ---------------------------------------------------------------------------

/// Draw the worded decline into the bar's single row, if one is live, and
/// beside it the button for its remedy when that command is registered.
pub fn show(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    commands: &egui_shell::CommandRegistry,
    actions: &mut Vec<pdfcer_gui_base::appaction::Action>,
) {
    let Some(declined) = live(ui.ctx(), doc) else {
        return;
    };
    line::disclosure_line(ui, REGION_DECLINE, &declined.line());
    let Some(command) = declined.remedy().and_then(|id| commands.get(id)) else {
        return;
    };
    let mut button = ui.button(&command.label);
    if let Some(tip) = &command.tooltip {
        button = button.on_hover_text(tip);
    }
    pdfcer_gui_base::diag::ui_rect(REGION_DECLINE_REMEDY, button.rect);
    if button.clicked() {
        actions.push(pdfcer_gui_base::appaction::Action::Command(
            command.id.clone(),
        ));
    }
}

/// The bar's one-line painter, which the status bar's disclosures share.
pub mod line;

/// What the edit funnel says when a refusing verb recorded nothing.
mod floor;
pub use floor::before_the_verb;

/// The declines the text caret raises.
mod textedit;
pub use textedit::{
    record_edit_text_refusal, record_enter_cannot_split, record_key_refused, record_reflow,
};

/// The rest of the recorders. A glob, because the family grows by one with
/// every verb that learns to decline, and it holds nothing else public.
mod record;
pub use record::*;

/// The mode's refusal of a cut or a paste.
mod clipboard;
pub use clipboard::record_mode_refusal;

/// What a refused canvas gesture may say, and the one writer that says it.
mod canvas;
pub use canvas::record_canvas;

#[cfg(test)]
mod tests;
