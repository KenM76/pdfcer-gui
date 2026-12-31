//! Save a layout (Multiple, Booklet, Poster) as a new PDF instead of printing
//! it: the Print window's Save as PDF button and the Imposition window
//! (`print::imposer`). The sheets are composed exactly as the
//! PDF-direct print route composes them, from the print-ready copy, so they
//! stay vector. The open document is never written.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use egui::Ui;

use super::super::PrintDialog;
use super::compose;
use crate::print::spooler::Job;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_printlayout::text::print::impose as ti;

/// Asks where to write a new PDF, from the suggested path and the dialog's
/// title; `None` when the operator cancelled or the build cannot ask.
pub type SavePicker = fn(&Path, &str) -> Option<PathBuf>;

static SAVE_PICKER: OnceLock<SavePicker> = OnceLock::new();

/// Name the picker Save as PDF asks through. The application calls it before
/// either window shows; the first call wins. Unset, every save is cancelled.
pub fn set_save_picker(pick: SavePicker) {
    let _ = SAVE_PICKER.set(pick);
}

/// The Save as PDF button's region.
pub(in crate::print) const REGION_SAVE_PDF: &str = "print.save-pdf";

impl PrintDialog {
    /// Whether a layout that composes sheets is chosen.
    pub(in crate::print) fn imposes(&self) -> bool {
        self.impose.on() || self.poster.on
    }

    /// The Save as PDF button, while a layout is chosen.
    pub(in crate::print) fn save_pdf_button(&mut self, ui: &mut Ui) {
        if !self.imposes() {
            return;
        }
        let r = ui
            .button(ti::save_pdf())
            .on_hover_text(ti::save_pdf_hover());
        crate::diag::ui_rect(REGION_SAVE_PDF, r.rect);
        if r.clicked() {
            self.save_pdf_requested = true;
        }
    }

    /// Ask where, compose, write; the outcome goes to the edit notes.
    pub(in crate::print) fn save_imposed(
        &self,
        doc: &OpenDoc,
        job: &Job,
        page_sizes: &[(f64, f64)],
    ) {
        save_layout(
            doc,
            &self.direct_layout(job, page_sizes, doc.view.page_index),
        );
    }
}

/// Ask where, compose `layout` from the print-ready copy, write it; the
/// outcome and the engine's notes go to the edit notes. False when the
/// operator cancelled the save dialog.
pub(in crate::print) fn save_layout(doc: &OpenDoc, layout: &compose::Layout) -> bool {
    let suggested = doc.path.with_extension("imposed.pdf");
    let Some(path) = SAVE_PICKER
        .get()
        .and_then(|pick| pick(&suggested, ti::save_pdf_title()))
    else {
        return false;
    };
    let written = doc
        .print_ready_copy()
        .map_err(|e| e.to_string())
        .and_then(|copy| {
            compose::sheets(
                doc,
                &copy.bytes,
                layout,
                &super::super::poster::document_name(doc),
            )
        })
        .and_then(|composed| {
            std::fs::write(&path, &composed.pdf).map_err(|e| e.to_string())?;
            Ok(composed)
        });
    let notes = match written {
        Ok(composed) => {
            let (w, h) = compose::mm(layout.paper.physical_pt);
            let mut notes = vec![ti::saved_pdf(
                composed.pages,
                w,
                h,
                &path.display().to_string(),
            )];
            notes.extend(composed.notes);
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "print-save-pdf sides={} bytes={}",
                    composed.pages,
                    composed.pdf.len()
                )
            });
            notes
        }
        Err(why) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("print-save-pdf-refused reason={why}")
            });
            vec![ti::save_pdf_failed(&why)]
        }
    };
    pdfcer_gui_base::editdisclosure::record_notes(doc.edit_epoch, notes);
    true
}
