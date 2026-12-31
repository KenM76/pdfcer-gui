//! A job for the print-service device (`spooler::service`): one PDF, handed to
//! the operating system's print service. Sheets stay vector, composed by the
//! engine on the chosen paper, unless an option only pdfcer's own drawing can
//! print is on ([`PrintDialog::direct_blocker`], greyscale, never finishing);
//! then the rendered sheets are written as images.

use crate::print::spooler::{Job, PlateTally, SettingsSource, SpoolReport, VectorTally};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_print::printspooler::{Duplex, service};
use pdfcer_gui_printlayout::text::print as t;
use pdfcer_print::output_color::OutputColor;

use super::PrintDialog;
use super::direct::compose;

impl PrintDialog {
    /// Whether the selected device is the print service.
    pub(super) fn on_service(&self) -> bool {
        self.printers
            .get(self.selected)
            .is_some_and(|p| service::is_service(&p.name))
    }

    /// The option that makes the service's sheets images, if one is on.
    fn service_blocker(&self) -> Option<&'static str> {
        if self.output_color == OutputColor::Grayscale {
            return Some(t::direct::needs::greyscale());
        }
        self.direct_blocker()
            .filter(|why| *why != t::direct::needs::finishing())
    }

    /// Build the job's PDF and hand it to the print service.
    pub(super) fn commit_service(
        &self,
        doc: &OpenDoc,
        job: &Job,
        page_sizes: &[(f64, f64)],
    ) -> Result<SpoolReport, String> {
        let (pdf, sheets, plates, mut notes) = match self.service_blocker() {
            None => self.service_vector(doc, job, page_sizes)?,
            Some(why) => self.service_raster(doc, job, page_sizes, why)?,
        };
        match self.effective_device().duplex {
            Duplex::Simplex => {}
            Duplex::ShortEdge => notes.push(t::service_sides(true).to_owned()),
            Duplex::LongEdge => notes.push(t::service_sides(false).to_owned()),
        }
        hand(pdf, super::poster::document_name(doc))?;
        Ok(SpoolReport {
            pages: sheets,
            printed: true,
            dpi: (0, 0),
            clipped_pages: 0,
            job_id: None,
            settings_source: SettingsSource::DeviceDefault,
            vector_sheets: 0,
            fell_back: 0,
            image_reasons: Vec::new(),
            tally: VectorTally::default(),
            plates,
            direct: None,
            handed: Some(notes),
        })
    }

    /// The job composed by the engine from the print-ready copy: vector.
    fn service_vector(
        &self,
        doc: &OpenDoc,
        job: &Job,
        page_sizes: &[(f64, f64)],
    ) -> Result<(Vec<u8>, usize, PlateTally, Vec<String>), String> {
        let layout = self.direct_layout(job, page_sizes, doc.view.page_index);
        let copy = doc.print_ready_copy().map_err(|e| e.to_string())?;
        let composed = compose::sheets(
            doc,
            &copy.bytes,
            &layout,
            &super::poster::document_name(doc),
        )?;
        let mut notes = copy.report.disclosures;
        notes.extend(composed.notes);
        Ok((composed.pdf, composed.pages, PlateTally::default(), notes))
    }

    /// The job's rendered sheets written as images, because `why` is on.
    fn service_raster(
        &self,
        doc: &OpenDoc,
        job: &Job,
        page_sizes: &[(f64, f64)],
        why: &str,
    ) -> Result<(Vec<u8>, usize, PlateTally, Vec<String>), String> {
        let mut fonts = super::route::JobFonts::for_route(None);
        let (mut bitmaps, plated, plates) = self.render_sheets(doc, job, page_sizes, &mut fonts)?;
        for (sheet, _) in bitmaps.iter_mut().zip(&plated).filter(|(_, p)| !**p) {
            self.icc.sheet(&mut sheet.rgba);
            super::colour::recolour(&mut sheet.rgba, self.output_color, "sheet"); // ui-text-exempt: trace token
        }
        let pdf = service::raster_pdf(&bitmaps, &plated, &job.device, job.resolution.dpi)?;
        Ok((pdf, bitmaps.len(), plates, vec![t::service_images(why)]))
    }
}

/// Hands `pdf` to the print service, or to the diagnostic file.
fn hand(pdf: Vec<u8>, name: String) -> Result<(), String> {
    if let Some(written) = service::diag_write(&pdf) {
        return written;
    }
    #[cfg(target_os = "android")]
    {
        crate::filedialog::print_later(
            pdf,
            name,
            pdfcer_gui_printlayout::text::print::phone_print_refused().to_owned(),
        );
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        drop((pdf, name));
        Err(t::service_absent().to_owned())
    }
}
