//! Escape's last claimants and the popup-open-at-frame-start record.

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::selectionstate::SelectionState;

/// **Claimants 5 to 7**: the press no transient gesture took.
///
/// The text selection is tested first because it can be non-empty in Read,
/// where the ladder has nothing to ascend. Then the ladder, then whatever is
/// selected outside it (a markup, link or ce dimension, or a form field), and
/// only with nothing selected does the press leave the container and, last, the
/// page-only window: the most transient thing is retired first, one per press.
pub(super) fn escape_selection(
    ctx: &egui::Context,
    page_index: usize,
    selected_field: Option<&pdfcer_gui_base::opendoc::SelectedField>,
    selection: &mut SelectionState,
    text_selection: &mut Option<pdfcer_gui_base::textselection::TextSelection>,
    actions: &mut Vec<Action>,
) {
    if text_selection.take().is_some() {
        crate::trace::text_selection(page_index, None, "escape");
        return;
    }
    let outcome = selection.escape();
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("canvas-escape outcome={outcome:?} sel={}", selection.len())
    });
    use pdfcer_gui_base::selectionidentity::EscapeOutcome;
    if !matches!(
        outcome,
        EscapeOutcome::Nothing | EscapeOutcome::ClearedSelection
    ) {
        return;
    }
    // Clicking a form field selects it in both places, so the press that empties
    // the ladder lets go of the rest too, or the field would outlive it.
    // ui-text-exempt: diagnostic traces, never displayed in the UI
    let said = if selection.clear_annot() {
        "ClearedAnnotation"
    } else if selected_field.is_some() {
        actions.push(pdfcer_gui_forms::actions::FieldAction::Select(None).into());
        pdfcer_gui_base::diag::trace(|| "form-field-selected none".to_owned());
        "ClearedField"
    } else if matches!(outcome, EscapeOutcome::ClearedSelection) {
        return;
    } else if pdfcer_gui_base::smartselect::leave(ctx) {
        "LeftContainer"
    } else if pdfcer_gui_base::windowshape::leave_page_only(ctx) {
        pdfcer_gui_base::diag::trace(|| "fullscreen asked=false by=escape".to_owned());
        "LeftFullScreen"
    } else {
        return;
    };
    pdfcer_gui_base::diag::trace(|| format!("canvas-escape outcome={said}"));
}

const POPUP_AT_START: &str = "canvas-keys-popup-at-start"; // ui-text-exempt: an egui data key, never displayed

/// Record whether an egui popup was open as this frame began. Called first
/// thing in the frame: a popup drawn before the canvas has already closed on
/// this frame's Escape by the time the ladder reads the key.
pub fn note_popup_at_frame_start(ctx: &egui::Context) {
    let open = egui::Popup::is_any_open(ctx);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(POPUP_AT_START), open));
}

pub(super) fn popup_open_at_frame_start(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::new(POPUP_AT_START)))
        .unwrap_or(false)
}
