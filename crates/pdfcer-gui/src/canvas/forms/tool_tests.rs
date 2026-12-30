//! The tool gate of the canvas's form layer: which tools fill a field.

use super::offered_in;
use crate::canvas::tool::CanvasTool;
use pdfcer_gui_annots::markup::MarkupKind;
use pdfcer_gui_textedit::TextEditKind;

/// **Filling is offered in the select tool and the text tools, and in no
/// other.** Add text places new text, so it does not fill.
#[test]
fn the_select_and_text_tools_fill_a_form() {
    assert!(offered_in(CanvasTool::Select));
    assert!(offered_in(CanvasTool::Text));
    assert!(offered_in(CanvasTool::TextEdit(TextEditKind::Edit)));
    assert!(!offered_in(CanvasTool::TextEdit(TextEditKind::Add)));
    assert!(!offered_in(CanvasTool::Hand));
    for &kind in MarkupKind::ALL {
        assert!(!offered_in(CanvasTool::Markup(kind)), "{kind:?}");
    }
}
