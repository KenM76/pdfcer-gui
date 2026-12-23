//! # `app::actions::commentpick` — the file pickers a placed comment opens on
//!
//! `BeginTextAnnot`'s apply arm asks for the file before the dialog opens, as
//! the reference readers do and outside any layout pass. The dialog's Add then
//! reaches the placing verb in `pdfcer_gui_annots`, which reads the file.

use std::path::PathBuf;

/// Ask which file to attach, through the same picker (and harness seam,
/// `PDFCER_DIAG_ATTACH_PATH`) as a document-level attachment. `None` when
/// the operator cancelled, which places nothing.
pub(super) fn attachment() -> Option<PathBuf> {
    match crate::app::files::pick_attachment_source() {
        crate::app::files::Picked::Path(path) => Some(path),
        _ => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                "attach-annot-cancelled".to_owned()
            });
            None
        }
    }
}

/// Ask which recording to attach. `None` when the operator cancelled.
pub(super) fn sound() -> Option<PathBuf> {
    match crate::app::files::pick_sound_source() {
        crate::app::files::Picked::Path(path) => Some(path),
        _ => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                "sound-annot-cancelled".to_owned()
            });
            None
        }
    }
}

/// Ask which clip to place. `None` when the operator cancelled.
pub(super) fn media() -> Option<PathBuf> {
    match crate::app::files::pick_media_source() {
        crate::app::files::Picked::Path(path) => Some(path),
        _ => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                "screen-annot-cancelled".to_owned()
            });
            None
        }
    }
}
