//! # `app::dispatch::batch` — the Tools ▸ Batch band's arms
//!
//! `tools.merge_files`, `tools.bates_files` and `tools.batch_print`, kept out of
//! [`crate::app::dispatch`] under **R2**.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/dispatch/batch.md`.

use crate::app::PdfcerApp;
use crate::app::actions::Action;

/// Whether this module owns `id`.
pub(crate) fn handles(id: &str) -> bool {
    // ui-text-exempt: registered command ids, never displayed.
    matches!(
        id,
        "tools.merge_files" | "tools.bates_files" | "tools.batch_print"
    )
}

/// Do whatever this build does about a Batch command.
pub(crate) fn dispatch(app: &mut PdfcerApp, id: &str, _actions: &mut [Action]) {
    match id {
        "tools.merge_files" => merge_files(app),
        "tools.bates_files" => bates_files(app),
        "tools.batch_print" => batch_print(app),
        // See `handles`: loud in a developer build, and never reached in a
        // release one because the guard and this match state the same set.
        other => unreachable!(
            // ui-text-exempt: a developer-build panic message; never rendered.
            "batch::dispatch reached with an id it does not handle: {other}"
        ),
    }
}

/// `tools.bates_files` — ask for the files, then open the window that numbers
/// them. An empty pick opens nothing.
fn bates_files(app: &mut PdfcerApp) {
    let sources = crate::app::files::pick_bates_sources();
    if sources.is_empty() {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "bates-batch-cancelled reason=no-sources-chosen".to_owned()
        });
        return;
    }
    app.dialogs.open_bates_batch(sources, app.settings.clone());
}

/// `tools.batch_print` — ask for the files, open each, and open the Print
/// window on them. An empty pick opens nothing.
fn batch_print(app: &mut PdfcerApp) {
    let sources = crate::app::files::pick_batch_print_sources();
    if sources.is_empty() {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "print-batch-cancelled reason=no-sources-chosen".to_owned()
        });
        return;
    }
    let epoch = match &app.status {
        crate::app::state::Status::Open(doc) => Some(doc.edit_epoch),
        _ => None,
    };
    let batch = crate::dialogs::print::batch::Batch::load(&sources, &app.settings, epoch);
    app.dialogs.open_batch_print(batch, &app.prefs);
}

/// `tools.merge_files` — ask for the sources, ask where it goes, write it.
fn merge_files(app: &mut PdfcerApp) {
    let sources = crate::app::files::pick_merge_sources();
    if sources.is_empty() {
        // Cancelled, or a build with no picker. Nothing is traced beyond the
        // fact: a cancelled Combine is a complete, correct, uninteresting
        // outcome, exactly as a cancelled Open is.
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "merge-files-cancelled reason=no-sources-chosen".to_owned()
        });
        return;
    }

    // The suggested destination sits **beside the first source**, which is
    // the only folder pdfcer has any evidence about. `Combined.pdf` names the
    // result rather than the verb, on `save_copy_suffix`'s rule.
    //
    // And it can never be one of the sources, which is the guarantee
    // `pick_save_path`'s docs ask every caller for: `Combined.pdf` is a
    // constant, and a source that happens to be called `Combined.pdf` would
    // have to be chosen again by hand at the picker. That is the difference
    // between a suggestion an operator may accept without reading and one that
    // could destroy an input.
    let suggested = sources[0].parent().map_or_else(
        || std::path::PathBuf::from(crate::text::files::merge_target_name()),
        |dir| dir.join(crate::text::files::merge_target_name()),
    );

    let crate::app::files::Picked::Path(target) = crate::app::files::pick_save_path(
        &suggested,
        crate::text::files::merge_target_dialog_title(),
    ) else {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "merge-files-cancelled reason=no-destination-chosen".to_owned()
        });
        return;
    };

    pdfcer_gui_pagedialogs::actions::merge::write_merge(&app.status, &sources, &target);
}
