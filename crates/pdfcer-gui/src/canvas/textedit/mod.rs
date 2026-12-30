//! # `canvas::textedit` — the on-canvas text editor's application half
//!
//! The editor is `pdfcer_gui_textedit`, re-exported here, so
//! `canvas::textedit::composing` stays the one "is the operator typing"
//! predicate. This module keeps what names the armed tool, the page view or
//! the dispatch: the click [`route`], the paragraph [`widthgrip`], the text
//! box's rubber band and raster patch ([`freetext`]), and [`owned_by`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/lib.md`.

use pdfcer_gui_textedit::*;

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
    if pdfcer_gui_textedit::freetext::is(draft) {
        freetext::tool_matches(tool)
    } else {
        tool.text_edit_kind() == Some(draft.kind)
    }
}
