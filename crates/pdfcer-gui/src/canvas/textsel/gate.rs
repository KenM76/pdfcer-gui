//! # `canvas::textsel::gate` — **who owns the primary button**, and the whole
//! argument for the answer
//!
//! Design and rationale: `docs/modules/pdfcer-gui/canvas/textsel/gate.md`.

use crate::canvas::tool::CanvasTool;
use pdfcer_gui_base::modecapability::Capabilities;

/// **Whether a press on the canvas means *select text*.**
#[must_use]
pub fn takes_the_press(tool: CanvasTool, caps: Capabilities) -> bool {
    tool.is_text() || (matches!(tool, CanvasTool::Select) && !caps.edit_content)
}
