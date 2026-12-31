//! # `snapshotclip` — Copy while a snapshot box is laid
//!
//! The first rung of `edit.copy`: with a box on the page, Copy means the box.
//! Places the box's region; it neither reads the internal clipboard nor changes
//! the document.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-clipverbs/snapshotclip.md`.

use pdfcer_gui_base::opendoc::Status;

/// Whether Copy is about the snapshot box: a document is open and has one.
#[must_use]
pub fn owns_copy(status: &Status) -> bool {
    matches!(status, Status::Open(doc) if doc.snapshot.is_some())
}

/// Copy the box in the Snapshot setting's form.
pub fn copy(status: &Status) {
    if let Status::Open(doc) = status {
        copy_as(status, doc.prefs.snapshot.form());
    }
}

/// Copy the box in `form`, then say what landed or why nothing did.
pub fn copy_as(status: &Status, form: pdfcer_gui_prefs::prefs::snapshot::SnapshotForm) {
    let Status::Open(doc) = status else {
        return;
    };
    let epoch = doc.edit_epoch;
    match pdfcer_gui_base::clipboard::snapshot::copy_snapshot_as(doc, form) {
        Ok(copied) => {
            let (blends, underlaid, kept) = match &copied.vectors {
                pdfcer_gui_base::clipboard::snapshot::Vectors::Cut {
                    blends_as_pixels,
                    blends_underlaid,
                    text,
                    ..
                } => (
                    *blends_as_pixels,
                    *blends_underlaid,
                    text.map_or(0, |t| t.svg_text),
                ),
                _ => (0, 0, 0),
            };
            pdfcer_gui_base::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed.
                    "clipboard-snapshot-copy dpi={} asked={} w={} h={} vectors={} formats={} \
                     blends={blends} underlaid={underlaid} text_runs={kept}",
                    copied.dpi,
                    copied.asked_dpi,
                    copied.width_px,
                    copied.height_px,
                    copied.vectors.token(),
                    copied.formats.join(",")
                )
            });
            pdfcer_gui_base::editdisclosure::record_note(
                epoch,
                pdfcer_gui_base::text::snapshot::copied(&copied),
            );
        }
        Err(refusal) => {
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!(
                    "clipboard-snapshot-copy-refused reason={}",
                    reason(&refusal)
                )
            });
            pdfcer_gui_base::editdisclosure::record_note(
                epoch,
                pdfcer_gui_base::text::clipboard::copy_out_refusal(&refusal),
            );
        }
    }
}

/// The refusal's trace token.
fn reason(refusal: &pdfcer_gui_base::clipboard::place::Refusal) -> &'static str {
    use pdfcer_gui_base::clipboard::place::Refusal;
    match refusal {
        Refusal::NoPage => "no-box", // ui-text-exempt: a trace token, never displayed
        Refusal::Render(_) => "render", // ui-text-exempt: a trace token, never displayed
        Refusal::WouldDegrade => "would-degrade", // ui-text-exempt: a trace token, never displayed
        Refusal::Clipboard(_) => "clipboard", // ui-text-exempt: a trace token, never displayed
        Refusal::TooLarge(_) => "too-large", // ui-text-exempt: a trace token, never displayed
    }
}
