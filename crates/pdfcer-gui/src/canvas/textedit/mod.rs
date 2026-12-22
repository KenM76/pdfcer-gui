//! # `canvas::textedit` — the on-canvas text editor's application half
//!
//! The editor is `pdfcer_gui_textedit`, re-exported here, so
//! `canvas::textedit::composing` stays the one "is the operator typing"
//! predicate. This module keeps what names the armed tool, the page view or
//! the dispatch: the click [`route`], the paragraph [`widthgrip`], the text
//! box's rubber band and raster patch ([`freetext`]), and [`owned_by`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/lib.md`.

pub use pdfcer_gui_textedit::*;

/// The text box typed in place: the tool-bound and raster halves.
pub mod freetext;
/// Where a text-tool click goes: a note, a form field, or the caret.
pub mod route;
/// The right-edge handle that re-wraps an open paragraph at a dragged width.
pub mod widthgrip;

use crate::canvas::tool::CanvasTool;

/// Whether `tool` is the one `draft` belongs to. A draft whose tool is not
/// armed is settled by `app::frame`.
#[must_use]
pub fn owned_by(draft: &Draft, tool: CanvasTool) -> bool {
    if freetext::is(draft) {
        freetext::tool_matches(tool)
    } else {
        tool.text_edit_kind() == Some(draft.kind)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_built_in_table_matches_the_shell_keymap() {
        let shell = crate::shell::manifest::built_in();
        let live = shell.keymap.expect("the built-in shell has a keymap");
        for (chord, id) in super::draftkeys::BUILT_IN {
            assert_eq!(
                live.get(chord),
                Some(id),
                "{chord} is not `{id}` in the shell"
            );
        }
    }
}
