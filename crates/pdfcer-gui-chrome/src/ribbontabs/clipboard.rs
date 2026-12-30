//! The **Clipboard** tab — *what am I taking out, or putting in?*
//!
//! Design and rationale: `docs/modules/pdfcer-gui-chrome/ribbontabs/clipboard.md`.

use super::large;
use egui_shell::manifest::{Item, Tab};
use pdfcer_gui_base::text::ribbon;

/// The condition a verb that changes the document is shown under: Review and
/// Edit, where markup may be authored. Copy changes nothing, so it has none.
pub const CHANGES_DOCUMENT: &str = "mode.author_markup"; // ui-text-exempt: a condition name, never displayed

/// The condition a verb that removes page content is shown under: Edit.
const EDITS_CONTENT: &str = "mode.edit_content"; // ui-text-exempt: a condition name, never displayed

/// A large command shown only where the document may change.
fn changing(id: &str) -> Item {
    large(id).shown_when(CHANGES_DOCUMENT)
}

/// The Clipboard tab.
pub fn tab() -> Tab {
    Tab::new("clipboard", ribbon::tab_clipboard())
        .with_icon("paste")
        .with_question(ribbon::question_clipboard())
        .with_groups([
            super::group(
                "clipboard",
                ribbon::group_clipboard_clipboard(),
                [
                    changing("edit.cut"),
                    large("edit.copy"),
                    changing("edit.paste"),
                    changing("edit.paste_duplicate"),
                    changing("edit.duplicate"),
                ],
            ),
            super::group(
                "other_programs",
                ribbon::group_clipboard_other_programs(),
                [
                    large("edit.copy_as_vector"),
                    // It removes page content, so it is absent wherever content
                    // cannot change, Review included.
                    large("edit.cut_as_vector").shown_when(EDITS_CONTENT),
                    large("edit.copy_snapshot_outlines"),
                    large("edit.copy_snapshot_text"),
                ],
            ),
        ])
}
