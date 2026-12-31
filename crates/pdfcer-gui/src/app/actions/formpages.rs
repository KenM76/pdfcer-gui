//! # `app::actions::formpages` — XFA pages and fills bound to the funnel
//!
//! The verbs are `pdfcer_gui_formdialogs::actions::formpages`; this binds them to
//! the application's edit funnel and carries their document-level tests.

use pdfcer_edit_error::EditError;
use pdfcer_gui_base::formpreview::ReadingChoices;
use pdfcer_gui_formdialogs::actions::formpages::{self as verbs, UseError};
use pdfcer_gui_funnel::Funnel;

use crate::app::state::OpenDoc;

const PAGES: Funnel<UseError> = super::funnel::funnel();
const FILL: Funnel<EditError> = super::funnel::funnel();

impl crate::app::unlock::Refusal for UseError {
    fn encrypted(&self) -> bool {
        self.engine()
            .is_some_and(crate::app::unlock::Refusal::encrypted)
    }
}

pub(super) fn apply(doc: &mut OpenDoc, choices: ReadingChoices, fillable: bool) {
    verbs::apply(doc, PAGES, choices, fillable);
}

pub(super) fn fill(
    doc: &mut OpenDoc,
    path: &[usize],
    page_instance: Option<usize>,
    value: &str,
    name: Option<&str>,
    choices: ReadingChoices,
) {
    verbs::fill(doc, FILL, path, page_instance, value, name, choices);
}

#[cfg(test)]
mod tests;
