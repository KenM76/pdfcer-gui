//! # `app::status::decline::record` — every writer of the decline slot
//!
//! **The recording half of [`super`].**
//!
//! Design and rationale: `docs/modules/pdfcer-gui-statusbar/decline/record.md`.

use super::{Declined, LAST};
use pdfcer_gui_canvas::zoom::ZoomOutcome;

/// Record a decline that carries everything it says — the field verbs'
/// recorder (`pdfcer_gui_forms::actions::Host::decline`).
pub fn record_declined(declined: Declined) {
    LAST.with_borrow_mut(|slot| *slot = Some(declined));
}

/// Record what a framing zoom did, so the bar can say so if it declined.
pub fn record(outcome: ZoomOutcome) {
    let declined = super::of(outcome);
    LAST.with_borrow_mut(|slot| *slot = declined);
}

/// Record that a restyle of existing text refused, and why.
pub fn record_text_style(why: pdfcer_gui_base::text::status::TextStyleRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::TextStyle(why)));
}

/// Record that a flatten was refused by the document's certification.
pub fn record_flatten_certified() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::FlattenCertified));
}

/// Record that the **Points tool** was asked for in a mode that cannot change
/// page content — [`Declined::NodeToolNeedsEditMode`].
pub fn record_node_tool_needs_edit_mode() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::NodeToolNeedsEditMode));
}

/// Record that *"give this page its own copy"* did not happen.
pub fn record_unshare(why: pdfcer_gui_base::text::unshare::UnshareRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::Unshare(why)));
}

/// Record that Group or Ungroup changed nothing, and why.
pub fn record_group(why: pdfcer_gui_base::text::grouping::GroupRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::Group(why)));
}

/// Record that an edit was refused because the file is kept under RC4.
pub fn record_rc4_refused() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::Rc4Refused));
}

/// Record that an edit was refused because the opening password withholds
/// its permission.
pub fn record_password_refused() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::PasswordRefused));
}

/// Record that an edit was refused because background work held the document.
pub fn record_session_busy() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::SessionBusy));
}

/// Record that a gesture was refused for needing more than one undo step,
/// and trace it.
pub fn record_too_many_for_one_undo(changes: usize, limit: usize) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("undo-depth-declined changes={changes} limit={limit}")
    });
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::TooManyForOneUndo { changes, limit }));
}

/// Record why a document did not move to another window.
pub fn record_window_move(why: pdfcer_gui_base::text::siblings::WindowMoveRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::WindowMove(why)));
}

/// Record why a paste of another program's copy placed nothing.
pub fn record_os_paste(why: pdfcer_gui_base::text::ospaste::OsPasteRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::OsPaste(why)));
}

/// Record why `format.merge_text_runs` merged nothing. A success is narrated
/// through the funnel's disclosures instead.
pub fn record_run_merge(why: pdfcer_gui_base::text::runmerge::RunMergeRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::RunMerge(why)));
}

/// Record why `format.split_text_lines` split nothing, and trace it.
pub fn record_run_split(why: pdfcer_gui_base::text::runsplit::RunSplitRefusal) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("split-text-lines-declined reason={}", why.token())
    });
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::RunSplit(why)));
}

/// Record why Continue path or Open path here changed nothing, and trace it.
pub fn record_path_edit(why: pdfcer_gui_base::text::pathedit::PathEditRefusal) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("path-edit-declined reason={}", why.token())
    });
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::PathEdit(why)));
}

/// Record that `file.save_copy` was given a destination and produced no file.
pub fn record_save_failure() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::SaveFailed));
}

/// Record that the Settings window's Save reached no disk.
pub fn record_settings_not_saved() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::SettingsNotSaved));
}

/// Record that `edit.undo` or `edit.redo` arrived with an empty stack.
pub fn record_history_empty(declined: Declined) {
    LAST.with_borrow_mut(|slot| *slot = Some(declined));
}

/// Record that a layer create, change or delete wrote nothing, and why.
pub fn record_layer(why: pdfcer_gui_base::text::panels::layeredit::LayerRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::Layer(why)));
}
