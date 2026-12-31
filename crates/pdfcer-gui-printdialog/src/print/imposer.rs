//! # `print::imposer` — the Imposition window
//!
//! Lays the open document out as Multiple, Booklet or Poster sheets and saves
//! them as a new PDF. No printer is involved, so it works where there is no
//! spooler. The sheet is a size from the engine's table
//! ([`PaperSize`]) or the first page's own; the margin is left blank on every
//! edge. Saving is the Print window's Save as PDF route
//! ([`super::direct::topdf::save_layout`]); the engine's notes go to the edit
//! notes.
//!
//! # Contract
//!
//! - Opens on the remembered layout, Booklet when none was chosen. Size (no
//!   layout) is not offered.
//! - The sheet starts as the first page's size, named from the table when it
//!   is one.
//! - While the orientation is Auto, a Multiple or Booklet sheet turns as the
//!   Print window turns it ([`super::impose::State::forced`]).

use egui::Ui;
use pdfcer_gui_base::entry;
use pdfcer_model::paper::PaperSize;
use pdfcer_print::compose::Paper;

use super::direct::{compose, topdf};
use super::impose;
use super::spooler::{DeviceSettings, Orientation};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_prefs::prefs::print_impose::ImposeMode;
use pdfcer_gui_prefs::prefs::printing::{PosterPrefs, PrintPrefs};
use pdfcer_gui_printlayout::text::print as t;
use pdfcer_gui_printlayout::text::print::impose as ti;

/// The published region of the Save as PDF button.
const REGION_SAVE: &str = "impose.save";
/// The margin's range, millimetres.
const MARGIN_MM: std::ops::RangeInclusive<f64> = 0.0..=100.0;

/// The Imposition window.
pub struct ImposerDialog {
    poster: PosterPrefs,
    impose: impose::State,
    /// `None` is the first page's own size.
    sheet: Option<PaperSize>,
    orientation: Orientation,
    margin_mm: f64,
    /// The typed page range; blank is every page.
    pages: String,
    /// The document's page sizes, points.
    page_sizes: Vec<(f64, f64)>,
}

impl ImposerDialog {
    /// Opened on `doc` with the Print window's remembered layout.
    pub fn open(doc: &OpenDoc, remembered: &PrintPrefs) -> Self {
        let page_sizes = super::plan::page_sizes(doc);
        let (w, h) = page_sizes.first().copied().unwrap_or_default();
        let first = pdfcer_model::page_tree::Rect::from_corners(0.0, 0.0, w, h);
        let sheet = PaperSize::classify(&first, PaperSize::CLASSIFY_TOLERANCE).map(|(s, _)| s);
        let mut impose = impose::State::new(remembered.impose, remembered.poster.on);
        if !remembered.poster.on && !impose.on() {
            impose.prefs.mode = ImposeMode::Booklet;
        }
        let dialog = Self {
            poster: remembered.poster,
            impose,
            sheet,
            orientation: Orientation::Auto,
            margin_mm: 0.0,
            pages: String::new(),
            page_sizes,
        };
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "imposer-open layout={} sheet={}",
                dialog.layout_name(),
                dialog.sheet.map_or("first-page", PaperSize::id)
            )
        });
        dialog
    }

    /// Draw the window; false once it is closed.
    pub fn show(&mut self, ctx: &egui::Context, doc: &OpenDoc) -> bool {
        let (frame, done) = pdfcer_gui_base::dialoghost::Host::new(
            "imposition", // ui-text-exempt: a viewport key, never displayed.
            ti::imposer_title(),
            egui::vec2(460.0, 580.0),
            egui::vec2(320.0, 300.0),
        )
        .show(ctx, |ui| {
            pdfcer_gui_base::dialoghost::Host::scrolled(
                ui,
                self,
                |ui, d| d.body(ui),
                |ui, d| d.footer(ui, doc),
            )
        });
        !frame.closed && !done
    }

    fn layout_name(&self) -> &'static str {
        match (self.poster.on, self.impose.prefs.mode) {
            (true, _) => "poster",
            (false, ImposeMode::Off) => "none",
            (false, ImposeMode::NUp) => "multiple",
            (false, ImposeMode::Booklet) => "booklet",
        }
    }

    fn body(&mut self, ui: &mut Ui) {
        super::poster::layout_row(ui, &mut self.poster, &mut self.impose, None, false);
        ui.separator();
        let (w, h) = compose::mm(self.page_sizes.first().copied().unwrap_or_default());
        let name = |s: Option<PaperSize>| {
            s.map_or_else(
                || ti::imposer_first_page(w, h),
                pdfcer_gui_files::text::new_document::size_name,
            )
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(ti::imposer_sheet());
            egui::ComboBox::from_id_salt("imposer-sheet") // ui-text-exempt: an id salt, never displayed
                .selected_text(name(self.sheet))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.sheet, None, name(None));
                    for size in PaperSize::ALL {
                        ui.selectable_value(&mut self.sheet, Some(*size), name(Some(*size)));
                    }
                });
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(t::orientation_heading());
            for (o, label) in [
                (Orientation::Auto, t::orientation_auto()),
                (Orientation::Portrait, t::orientation_portrait()),
                (Orientation::Landscape, t::orientation_landscape()),
            ] {
                ui.radio_value(&mut self.orientation, o, label);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(ti::imposer_margin())
                .on_hover_text(ti::imposer_margin_hover());
            let (widget, refusal) = entry::drag_value(
                ui,
                &mut self.margin_mm,
                entry::Kind::Length(entry::LengthUnit::Of(pdfcer_dimension::Unit::Millimeter)),
            );
            refusal.show(ui.add(widget.range(MARGIN_MM).speed(0.5).max_decimals(1)));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(ti::imposer_pages()).on_hover_text(t::range_hint());
            ui.text_edit_singleline(&mut self.pages);
        });
        if self.sequence().is_none() {
            ui.colored_label(ui.visuals().error_fg_color, t::range_unparsable());
        }
    }

    /// Save as PDF and Cancel; true once the window is done.
    fn footer(&mut self, ui: &mut Ui, doc: &OpenDoc) -> bool {
        let sequence = self.sequence();
        let mut done = false;
        ui.horizontal_wrapped(|ui| {
            let save = ui
                .add_enabled(sequence.is_some(), egui::Button::new(ti::save_pdf()))
                .on_hover_text(ti::save_pdf_hover())
                .on_disabled_hover_text(t::range_unparsable());
            crate::diag::ui_rect(REGION_SAVE, save.rect);
            if save.clicked()
                && let Some(sequence) = sequence
            {
                done = topdf::save_layout(doc, &self.layout(sequence));
            }
            if ui.button(ti::imposer_cancel()).clicked() {
                done = true;
            }
        });
        done
    }

    /// The pages to lay out, 0-based; `None` when the typed range names none.
    fn sequence(&self) -> Option<Vec<usize>> {
        let n = self.page_sizes.len();
        if self.pages.trim().is_empty() {
            return Some((0..n).collect());
        }
        pdfcer_gui_pagescope::pageselection::parse_page_range(&self.pages, n)
            .filter(|pages| !pages.is_empty())
    }

    fn layout(&mut self, sequence: Vec<usize>) -> compose::Layout {
        let physical = self.sheet.map_or_else(
            || self.page_sizes.first().copied().unwrap_or_default(),
            PaperSize::size_pt,
        );
        let m = crate::units::points_from_mm(self.margin_mm);
        let printable = (
            (physical.0 - 2.0 * m).max(0.0),
            (physical.1 - 2.0 * m).max(0.0),
        );
        self.impose.first_landscape = sequence
            .first()
            .and_then(|&i| self.page_sizes.get(i))
            .is_some_and(|&(w, h)| w > h);
        let device = self.impose.forced(DeviceSettings {
            orientation: self.orientation,
            ..DeviceSettings::default()
        });
        compose::Layout {
            shape: compose::shape(self.poster, &self.impose),
            mode: pdfcer_print::ScaleMode::Fit,
            orientation: compose::engine_orientation(device.orientation),
            paper: Paper::portrait(physical, printable, (m, m)),
            sequence,
            composed: true,
        }
    }
}
