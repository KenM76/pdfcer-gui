//! # `pdfcer_gui_forms::actions::groups` — deleting a grouping node, and the preview
//! that has to happen first
//!
//! Design and rationale: `docs/modules/pdfcer-gui-forms/actions/groups.md`.

use pdfcer_gui_base::declined::Declined;

use super::host::{FieldDoc, vector_edit};
use crate::text::forms as t;

use crate::panel::armed::set_armed;
pub use crate::panel::armed::{Armed, armed};

/// **Arm a grouping-node deletion, or disarm.**
///
/// `Some(name)` asks the engine what deleting that node would remove and stores
/// the answer; `None` clears — the operator pressed Cancel, or clicked away.
///
/// `None` is a real event and not a no-op, for `FieldAction::Select`'s
/// reason: a disclosure block that will not let go is worse than none, because
/// its contents look current.
///
/// # It changes NO document and must never bump the epoch
///
/// `field_group_deletion_preview` writes nothing — it resolves the node, runs
/// the gates and describes the removal set. So this does not go through
/// the app funnel (`Host::edit`): there is no render worker to
/// stop, no epoch to move, no page to invalidate, and moving the epoch would
/// *immediately retire the preview it had just taken*, which is the one bug
/// this function could plausibly ship with.
///
/// It nonetheless needs `Arc::get_mut`, because the engine's signature is
/// `&mut self`. A borrowed session is reported and dropped, exactly as
/// `vector_edit` reports its own — a preview that silently did not happen would
/// leave a Delete-group button that does nothing when pressed, which is the
/// inert-control failure this project exists to remove.
pub fn arm(doc: &mut FieldDoc<'_>, group: Option<String>) {
    let Some(name) = group else {
        set_armed(None);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            // `-cleared` is load-bearing: see groups.md, "Trace names".
            "form-group-preview-cleared cleared=1".to_owned()
        });
        return;
    };

    let epoch = doc.edit_epoch();
    let host = doc.host();
    // Cancels an in-flight raster first: see groups.md, "Why the preview
    // stops the render worker".
    let Some(session) = doc.session_for_query() else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "form-group-preview-refused reason=session-borrowed".to_owned()
        });
        return;
    };

    match session.forms_mut().field_group_deletion_preview(&name) {
        Ok(preview) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI.
                // The group's NAME is not carried: a field's name is the
                // operator's own words about their document, and `adopt-row`
                // and `bookmark-add` make the same ruling for the same reason.
                // The COUNTS are what a check needs, and they are what proves
                // the preview was actually asked.
                format!(
                    "form-group-preview epoch={epoch} terminals={} widgets={} nodes={}",
                    preview.terminals.len(),
                    preview.widgets_removed,
                    preview.nodes_removed,
                )
            });
            set_armed(Some(Armed { epoch, preview }));
        }
        Err(error) => {
            // Close to unreachable, worded anyway: see groups.md.
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("form-group-preview-refused epoch={epoch} detail={error}")
            });
            set_armed(None);
            (host.funnel.decline)(Declined::FieldGroupPreviewRefused);
        }
    }
}

/// **Delete a grouping node and everything beneath it**, as one undoable
/// command.
pub fn delete(doc: &mut FieldDoc<'_>, group: &str) {
    // The selection is a field, and a field this deletion may be about to
    // remove. Cleared for `delete_field`'s reason: a properties pane describing
    // a field that is gone is worse than an empty one.
    *doc.selected() = None;
    let name = group.to_owned();
    let host = doc.host();
    vector_edit(doc, "delete-field-group", 0, 1, move |session| {
        let outcome = session.forms_mut().delete_field_group(&name);
        if outcome.is_err() {
            (host.funnel.decline)(Declined::FieldGroupDeleteRefused);
        }
        outcome.map(|report| {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI.
                // `-applied`, NOT the bare label — see the module header for
                // the two occasions this project got that wrong.
                format!(
                    "delete-field-group-applied terminals={} widgets={} nodes={}",
                    report.terminals.len(),
                    report.widgets_removed,
                    report.nodes_removed,
                )
            });
            vec![t::field_group_deleted(
                &report.group_name,
                report.terminals.len(),
                report.widgets_removed,
                report.nodes_removed,
            )]
        })
    });
}
