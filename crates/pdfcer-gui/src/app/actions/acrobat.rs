//! The app's side of handing the document to Acrobat (O122): [`HandoverHost`]
//! over the resolved viewer, the question's slot, the save verb and close.

use pdfcer_gui_acrobat::handover::{self, HandoverHost};
use pdfcer_gui_acrobat::prompt::Outcome;
use pdfcer_gui_acrobat::viewer::{Prompt, Viewer};
use pdfcer_gui_shelldialogs::dirty;

use crate::app::PdfcerApp;
use crate::app::state::{OpenDoc, Status};

impl PdfcerApp {
    /// `Action::OpenInAcrobat` — ask, and do nothing else.
    pub(super) fn apply_open_in_acrobat(&mut self) {
        handover::ask(self);
    }

    /// Drain the Open-in-Acrobat answer and carry it out.
    pub(crate) fn resume_after_open_in_acrobat(&mut self) {
        handover::resume(self);
    }
}

impl HandoverHost for PdfcerApp {
    fn viewer(&self) -> Option<Viewer> {
        self.acrobat.clone()
    }
    fn status(&self) -> &Status {
        &self.status
    }
    fn ask(&mut self, prompt: Prompt, viewer: Viewer, edits: u64, file: String) {
        self.dialogs
            .ask_open_in_acrobat(prompt, viewer, edits, file);
    }
    fn take_cancelled(&mut self) -> bool {
        self.dialogs.take_open_in_acrobat_cancelled()
    }
    fn take_answer(&mut self) -> Option<(Outcome, Viewer)> {
        self.dialogs.take_open_in_acrobat_answer()
    }
    fn has_a_file(&self, doc: &OpenDoc) -> bool {
        dirty::has_a_file(doc)
    }
    fn has_unsaved_edits(&self, doc: &OpenDoc) -> bool {
        dirty::has_unsaved_edits(doc)
    }
    fn unsaved_edit_count(&self, doc: &OpenDoc) -> u64 {
        dirty::unsaved_edit_count(doc)
    }
    fn save_in_place(&self, doc: &OpenDoc) -> bool {
        crate::app::save::save_in_place(doc)
    }
    fn close_document(&mut self) {
        Self::close_document(self);
    }
}
