//! # `app::actions::annots` — the app's side of `pdfcer_gui_annots`
//!
//! The annotation verbs live in `pdfcer-gui-annots`, reached through an
//! [`AnnotDoc`] over the open document. This module supplies the [`HOST`]
//! that handle carries (the edit funnels, the decline slot, the undo-depth
//! check, the draw layer and the text-box overflow test) and applies `Arrange`, whose `/Annots` permutation
//! `app::actions::reorder` owns because the tab-order panel needs it too.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/lib.md`.

use pdfcer_gui_annots::{AnnotDoc, Host};
pub(crate) use pdfcer_gui_annots::{signed_note, styleread};

use crate::app::actions::annot::AnnotAction;
use crate::app::state::OpenDoc;

/// What every annotation verb runs against.
pub(crate) const HOST: Host = Host {
    edit: super::funnel::host_edit,
    edit_on_page: super::funnel::host_edit_on_page,
    decline: crate::app::status::decline::record_declined,
    within_undo_depth: super::foldeach::within_undo_depth,
    draw_layer: |doc, label, options| super::drawlayer::onto(doc, label, options).ok(),
    text_box_clips: crate::canvas::textedit::freetext::clips,
};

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
