//! `Action::Vector`, run by `pdfcer_gui_objects::actions::vector`.

pub use pdfcer_gui_base::subactions::VectorAction;

use crate::app::state::OpenDoc;

/// Apply one page-geometry edit.
pub(super) fn apply(doc: &mut OpenDoc, action: VectorAction) {
    pdfcer_gui_objects::actions::vector::apply(&super::geometry::HOST, doc, action);
}
