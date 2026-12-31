//! # `canvas::textedit::sweep` — a text-tool drag that starts on text selects it
//!
//! Contract: [`over_text`] answers whether a text-tool drag belongs to the
//! caret rather than to a new text box. A drag pressed inside the open editor
//! box is already a selection sweep (`keys::pointer` makes it one). A drag
//! pressed on a page run with the edit caret armed opens a draft on that run
//! at the press, and `keys::pointer` sweeps from there on the following
//! frames. Anything else is the box gesture, unchanged.

use pdfcer_gui_foundation::pagespace::PagePt;

use super::{Click, TextEditKind};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

/// Whether the drag pressed at `from` (canvas space) selects text instead of
/// drawing a box; opens the run's draft on the drag's first frame.
pub fn over_text(
    ctx: &egui::Context,
    doc: &OpenDoc,
    page_index: usize,
    kind: Option<TextEditKind>,
    from: PagePt,
    actions: &mut Vec<Action>,
) -> bool {
    if super::hit::owns_canvas(ctx, from) {
        return true;
    }
    if kind != Some(TextEditKind::Edit) || !super::place::run_under(doc, page_index, from) {
        return false;
    }
    let click = Click {
        doc,
        page_index,
        kind: TextEditKind::Edit,
        canvas_point: from,
        on_image: false,
    };
    if let Err(refusal) = super::click(ctx, &click, actions) {
        decline(actions, refusal, " via=sweep"); // ui-text-exempt: trace suffix
    }
    true
}

/// Raise `refusal` for the status bar and trace it with `via` appended.
pub fn decline(
    actions: &mut Vec<pdfcer_gui_base::appaction::Action>,
    refusal: super::Refusal,
    via: &str,
) {
    actions.push(pdfcer_gui_base::appaction::Action::DeclineOnCanvas(
        pdfcer_gui_base::subactions::CanvasDecline::TextClick(refusal),
    ));
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("text-edit-declined reason={refusal:?}{via}")
    });
}
