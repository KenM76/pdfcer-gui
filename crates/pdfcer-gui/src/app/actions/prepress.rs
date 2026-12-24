//! Wiring for the prepress and Preflight-fix verbs, which live in
//! `pdfcer_gui_printdialog::{prepress::apply, preflightfix}`.

use pdfcer_core::edit::EditError;
use pdfcer_gui_base::preflightfix::PreflightFix;
use pdfcer_gui_base::prepress::PrepressRun;
use pdfcer_gui_ocrdialog::funnel::Funnel;

use crate::app::state::OpenDoc;

const FUNNEL: Funnel<EditError> = super::funnel::scan_funnel();

/// `Action::Prepress`: a prepress window's Apply, as one undo step.
pub(super) fn apply(doc: &mut OpenDoc, run: &PrepressRun) {
    pdfcer_gui_printdialog::prepress::apply::apply(doc, FUNNEL, run);
}

/// `Action::PreflightFix`: a Preflight panel Fix or Fix all, as one undo step.
pub(super) fn fix(doc: &mut OpenDoc, fix: &PreflightFix) {
    pdfcer_gui_printdialog::preflightfix::apply(doc, FUNNEL, fix);
}
