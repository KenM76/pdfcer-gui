//! # `app::actions::annots` — the app's side of `pdfcer_gui_annots`
//!
//! The annotation verbs live in `pdfcer-gui-annots`, reached through an
//! [`AnnotDoc`] over the open document. This module supplies the [`HOST`]
//! that handle carries (the edit funnels, the decline slot, the undo-depth
//! check, the draw layer and the text-box overflow test) and applies `Arrange`, whose `/Annots` permutation
//! `pdfcer_gui_formdialogs::actions::reorder` owns because the tab-order panel needs it too.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/lib.md`.

pub(crate) use pdfcer_gui_annots::styleread;
use pdfcer_gui_annots::{AnnotDoc, Host};

use crate::app::actions::annot::AnnotAction;
use crate::app::state::OpenDoc;

/// What every annotation verb runs against.
pub(crate) const HOST: Host = Host {
    funnel: super::funnel::funnel(),
    draw_layer: |doc, label, options| super::drawlayer::onto(doc, label, options).ok(),
    text_box_clips: pdfcer_gui_textedit::freetext::clips,
};

/// What `Action::Link` runs through.
pub(super) const LINKS: pdfcer_gui_funnel::Funnel<pdfcer_gui_annots::links::Worded> =
    super::funnel::funnel();

/// Write a comparison's changes to `doc` as comments signed `author`.
pub(super) fn compare_marks(
    doc: &mut OpenDoc,
    author: &str,
    marks: &pdfcer_gui_base::newcomment::ComparisonMarks,
) {
    pdfcer_gui_annots::comparemark::apply(super::funnel::funnel(), doc, author, marks);
}

/// The open document as an annotation verb sees it.
pub(crate) fn annot_doc(doc: &mut OpenDoc) -> AnnotDoc<'_> {
    AnnotDoc::new(doc, HOST)
}

/// Apply one annotation verb. `author_name` is the operator's, which only
/// this scope can see; whether to keep the document's is the action's.
pub(super) fn apply_action(doc: &mut OpenDoc, action: AnnotAction, author_name: &str) {
    match pdfcer_gui_annots::apply(&mut annot_doc(doc), action, author_name) {
        None => {}
        Some(AnnotAction::Arrange { page, id, to }) => super::reorder::arrange(doc, page, id, to),
        Some(other) => debug_assert!(
            false,
            // ui-text-exempt: a debug_assert message for a developer; never rendered.
            "{other:?} has no body in pdfcer_gui_annots::apply"
        ),
    }
}

#[cfg(test)]
mod tests;
