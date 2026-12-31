//! `Action::XObject`, run by `pdfcer_gui_objectverbs::actions::xobject`.

pub use pdfcer_gui_base::subactions::XObjectAction;

use crate::app::state::OpenDoc;

/// Apply one form-XObject edit.
pub(super) fn apply(doc: &mut OpenDoc, action: XObjectAction) {
    pdfcer_gui_objectverbs::actions::xobject::apply(&super::geometry::HOST, doc, action);
}
