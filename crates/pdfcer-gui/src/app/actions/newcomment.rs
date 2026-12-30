//! # `app::actions::newcomment` — route a [`NewComment`] to its verb
//!
//! Every kind is placed by `pdfcer_gui_annots::newcomment`, except comparison
//! marks, whose verb is the compare panel's (`pdfcer_gui_annots::comparemark`).

use pdfcer_gui_base::newcomment::NewComment;

use crate::app::prefs::Prefs;
use crate::app::state::OpenDoc;
use pdfcer_gui_annots::markup::pen::Pen;

/// Author `comment` in the pen's colour and opacity for its kind.
pub(super) fn apply(doc: &mut OpenDoc, prefs: &Prefs, pen: Pen, comment: NewComment) {
    let unplaced = pdfcer_gui_annots::newcomment::apply(
        &mut super::annots::annot_doc(doc),
        prefs,
        pen,
        comment,
    );
    match unplaced {
        None => {}
        Some(NewComment::ComparisonMarks(marks)) => {
            super::annots::compare_marks(doc, &prefs.author_name, &marks)
        }
        Some(other) => debug_assert!(
            false,
            // ui-text-exempt: a debug_assert message for a developer; never rendered.
            "{other:?} has no body in pdfcer_gui_annots::newcomment::apply"
        ),
    }
}
