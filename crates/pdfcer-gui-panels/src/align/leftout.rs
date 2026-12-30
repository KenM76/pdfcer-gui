//! # `panels::align::leftout` — what a selection holds that Align does not move
//!
//! Align and Distribute act on the current page at the Object rung. Anything
//! else selected is named off-canvas instead of dropped in silence: entries on
//! other pages, a part whose own drawing is selected too (it rides with the
//! drawing), and a selection made at the Part rung. Parts of different placed
//! drawings are grouped here so each drawing gets one engine verb.

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::selectionidentity::SelectionLevel;
use pdfcer_gui_moves::text::panels::align as t;

/// The selected things an Align or Distribute leaves where they are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// Parts of a placed drawing whose drawing is selected too.
    pub carried: usize,
    /// Content, form fields and annotations selected on other pages.
    pub elsewhere: usize,
}

impl LeftOut {
    /// One sentence per kind left out, for the panel and the status line.
    #[must_use]
    pub fn notes(self) -> Vec<String> {
        let mut out = Vec::new();
        if self.carried > 0 {
            out.push(t::parts_ride_with_drawing(self.carried));
        }
        if self.elsewhere > 0 {
            out.push(t::left_on_other_pages(self.elsewhere));
        }
        out
    }
}

/// How many selected things are on a page other than `page`.
#[must_use]
pub fn elsewhere(doc: &OpenDoc, page: usize) -> usize {
    let content = if doc.selection.level() == SelectionLevel::Object {
        doc.selection
            .entries()
            .iter()
            .filter(|e| e.page != page)
            .count()
    } else {
        0
    };
    let fields = doc
        .field_set
        .all(doc.selected_field.as_ref())
        .into_iter()
        .filter(|f| f.page != page)
        .count();
    let annots = doc
        .selection
        .annots()
        .into_iter()
        .filter(|a| a.target.page != page)
        .count();
    content + fields + annots
}

/// Whether anything is selected that a press would have to explain.
#[must_use]
pub fn anything_selected(doc: &OpenDoc) -> bool {
    unmeasured(doc).0 != NOTHING
}

/// The trace reason for an empty selection.
const NOTHING: &str = "nothing-selected"; // ui-text-exempt: diagnostic trace token

/// Why nothing on the current page was measured, as a trace reason and the
/// sentence the operator reads.
#[must_use]
pub fn unmeasured(doc: &OpenDoc) -> (&'static str, String) {
    if doc.selection.level() == SelectionLevel::Part && !doc.selection.is_empty() {
        return ("part-rung", t::parts_rung().to_owned()); // ui-text-exempt: diagnostic trace token
    }
    let n = elsewhere(doc, doc.view.page_index);
    if n > 0 {
        return ("other-pages", t::all_on_other_pages(n)); // ui-text-exempt: diagnostic trace token
    }
    (NOTHING, t::nothing_selected().to_owned())
}
