//! Wiring for the ce-dimension verbs, which live in `pdfcer_gui_measure::actions`.

use pdfcer_core::edit::EditError;
use pdfcer_gui_measure::funnel::Funnel;

use crate::app::state::OpenDoc;

pub use pdfcer_gui_measure::actions::DimensionAction;

/// The application's funnel, as the dimension verbs call it.
const FUNNEL: Funnel<EditError> = super::funnel::funnel();

/// Apply one ce-dimension verb to the open document.
pub(super) fn apply(doc: &mut OpenDoc, action: DimensionAction) {
    pdfcer_gui_measure::actions::apply(doc, FUNNEL, action);
}
