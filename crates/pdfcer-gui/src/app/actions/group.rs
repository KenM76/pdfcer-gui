//! `Action::Group`, run by `pdfcer_gui_objectverbs::actions::group`.

pub use pdfcer_gui_base::groupaction::GroupAction;

use crate::app::state::OpenDoc;

/// Commit one Group or Ungroup.
pub(super) fn apply(doc: &mut OpenDoc, action: GroupAction) {
    pdfcer_gui_objectverbs::actions::group::apply(&super::geometry::HOST, doc, action);
}
