//! # `app::files::targets` — the pickers that ask where to write a file

use super::seams::{
    DIAG_ATTACHMENT_SAVE_PATH, DIAG_MESH_SAVE_PATH, DIAG_PICTURE_SAVE_PATH, DIAG_SAVE_PATH,
};
use super::{Picked, SAVE_QUEUE_POS, from_env, queued, seeded};

/// **Ask where to write one attachment out.**
#[must_use]
pub fn pick_attachment_target(suggested: &std::path::Path) -> Picked {
    if let Some(answer) = seeded(DIAG_ATTACHMENT_SAVE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("attachment-save-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let mut dialog = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::panels::attachments::save_dialog_title())
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"]);
    if let Some(dir) = suggested.parent().filter(|d| !d.as_os_str().is_empty()) {
        dialog = dialog.set_directory(dir);
    }
    if let Some(name) = suggested.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    let answer = dialog.save_file().map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("attachment-save-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask where to write a 3D model's mesh.** An `.obj` ending chooses OBJ;
/// anything else is STL.
#[must_use]
pub fn pick_mesh_target(suggested: &std::path::Path) -> Picked {
    if let Some(answer) = seeded(DIAG_MESH_SAVE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("mesh-save-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let mut dialog = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::panels::models::mesh_dialog_title())
        .add_filter(
            pdfcer_gui_base::text::panels::models::mesh_filter_stl(),
            &["stl"],
        )
        .add_filter(
            pdfcer_gui_base::text::panels::models::mesh_filter_obj(),
            &["obj"],
        );
    if let Some(dir) = suggested.parent().filter(|d| !d.as_os_str().is_empty()) {
        dialog = dialog.set_directory(dir);
    }
    if let Some(name) = suggested.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    let answer = dialog.save_file().map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("mesh-save-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask where to write a picture of a 3D model**: a PNG, or with `sphere` a
/// JPEG.
#[must_use]
pub fn pick_picture_target(suggested: &std::path::Path, sphere: bool) -> Picked {
    if let Some(answer) = seeded(DIAG_PICTURE_SAVE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("picture-save-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let (filter, extensions): (_, &[&str]) = if sphere {
        (
            pdfcer_gui_base::text::panels::models::picture_filter_jpeg(),
            &["jpg", "jpeg"],
        )
    } else {
        (
            pdfcer_gui_base::text::panels::models::picture_filter_png(),
            &["png"],
        )
    };
    let mut dialog = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::panels::models::picture_dialog_title())
        .add_filter(filter, extensions);
    if let Some(dir) = suggested.parent().filter(|d| !d.as_os_str().is_empty()) {
        dialog = dialog.set_directory(dir);
    }
    if let Some(name) = suggested.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    let answer = dialog.save_file().map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("picture-save-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask where to write a new document.**
#[must_use]
pub fn pick_save_path(suggested: &std::path::Path, title: &str) -> Picked {
    if let Some(raw) = std::env::var_os(DIAG_SAVE_PATH) {
        let answer = queued(&raw, &SAVE_QUEUE_POS)
            .or_else(|| from_env(Some(raw)))
            .unwrap_or(Picked::Cancelled);
        pdfcer_gui_base::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed.
                "save-picked source=env answer={answer:?} title={title}"
            )
        });
        return answer;
    }
    let answer = native_save(suggested, title);
    pdfcer_gui_base::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed.
            "save-picked source=native answer={answer:?}"
        )
    });
    answer
}

/// The platform save dialog, pre-filled from `suggested` and headed `title`.
fn native_save(suggested: &std::path::Path, title: &str) -> Picked {
    let mut dialog = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(title)
        .add_filter(pdfcer_gui_base::text::files::filter_pdf(), &["pdf"]);
    if let Some(dir) = suggested.parent().filter(|d| !d.as_os_str().is_empty()) {
        dialog = dialog.set_directory(dir);
    }
    if let Some(name) = suggested.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    dialog.save_file().map_or(Picked::Cancelled, Picked::Path)
}
