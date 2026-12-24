//! Wiring for the OCR-layer verbs, which live in `pdfcer_gui_ocrdialog::ocrlayers`.

use pdfcer_core::ocr::OcrPage;
use pdfcer_core::ocr::editable::OcrOutput;
use pdfcer_gui_ocrdialog::funnel::Funnel;
use pdfcer_gui_ocrdialog::ocrlayers::{RemoveError, WriteError};

use crate::app::state::OpenDoc;
use crate::app::unlock::Refusal;

impl Refusal for WriteError {
    fn encrypted(&self) -> bool {
        match self {
            Self::Group(e) => e.encrypted(),
            Self::Layer(e) => e.encrypted(),
        }
    }
}

impl Refusal for RemoveError {
    fn encrypted(&self) -> bool {
        matches!(self, Self::Layer(e) if e.encrypted())
    }
}

const WRITE: Funnel<WriteError> = super::funnel::scan_funnel();
const REMOVE: Funnel<RemoveError> = super::funnel::scan_funnel();

/// `Action::ApplyOcr`: write a completed recognition as one undo step.
pub(super) fn apply(
    doc: &mut OpenDoc,
    pages: &[(usize, OcrPage)],
    engine: &str,
    output: OcrOutput,
) {
    pdfcer_gui_ocrdialog::ocrlayers::apply(doc, WRITE, pages, engine, output);
}

/// `Action::RemoveOcrLayers`: File ▸ Remove OCR text, as one undo step.
pub(super) fn remove(
    doc: &mut OpenDoc,
    pages: Option<&[usize]>,
    engines: Option<&[Option<String>]>,
) {
    pdfcer_gui_ocrdialog::ocrlayers::remove(doc, REMOVE, pages, engines);
}
