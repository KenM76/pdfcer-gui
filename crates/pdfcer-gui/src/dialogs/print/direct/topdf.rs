//! Save the Print window's layout (Multiple, Booklet, Poster) as a new PDF
//! instead of printing it: `file.imposition` and the window's Save as PDF
//! button. The sheets are composed exactly as the PDF-direct print route
//! composes them, from the print-ready copy, so they stay vector. The open
//! document is never written.

use egui::Ui;

use super::super::PrintDialog;
use super::compose;
use crate::app::state::OpenDoc;
use crate::dialogs::print::spooler::Job;
use crate::text::print::impose as ti;

/// The Save as PDF button's region.
pub(in crate::dialogs::print) const REGION_SAVE_PDF: &str = "print.save-pdf";

impl PrintDialog {
    /// Whether a layout that composes sheets is chosen.
    pub(in crate::dialogs::print) fn imposes(&self) -> bool {
        self.impose.on() || self.poster.on
    }

    /// Choose Booklet when no layout is chosen; the Imposition command's start.
    #[cfg(not(target_os = "android"))]
    pub(crate) fn start_imposing(&mut self) {
        if !self.imposes() {
            self.poster.on = false;
            self.impose.prefs.mode = crate::app::prefs::print_impose::ImposeMode::Booklet;
        }
    }

    /// The Save as PDF button, while a layout is chosen.
    pub(in crate::dialogs::print) fn save_pdf_button(&mut self, ui: &mut Ui) {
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
    pub(in crate::dialogs::print) fn save_imposed(
        &self,
        doc: &OpenDoc,
        job: &Job,
        page_sizes: &[(f64, f64)],
    ) {
        let suggested = doc.path.with_extension("imposed.pdf");
        let path = match crate::app::files::pick_save_path(&suggested, ti::save_pdf_title()) {
            crate::app::files::Picked::Path(path) => path,
            _ => return,
        };
        let layout = self.direct_layout(job, page_sizes, doc.view.page_index);
        let written = doc
            .print_ready_copy()
            .map_err(|e| e.to_string())
            .and_then(|copy| {
                compose::sheets(
                    doc,
                    &copy.bytes,
                    &layout,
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
        crate::app::actions::record_notes(doc.edit_epoch, notes);
    }
}
