//! **The print job itself** — everything from the moment the operator presses
//! **Print** until the receipt is on screen.
//!
//!
//! # What is here
//!
//! | Item | Role |
//! |---|---|
//! | [`PrintDialog::commit_notes`] | The receipt: which outcome closes the window, and which sentences travel with it. Pure logic, deliberately, so it can be asserted without spooling a real job. |
//! | [`PrintDialog::commit`] | The spool. The **only** path in this crate that reaches `StartDoc`, and it is reached only from a control an operator deliberately clicked. |
//! | [`PrintDialog::trace_plan`] | The `print-plan` diagnostic line, emitted every frame, which is what `ui-verify` reads to assert the relationships a screenshot cannot show. |
//! | [`render_options`] | The single builder shared by the preview and the spool, so that what is previewed is what is printed. |
//!
//! # What is deliberately NOT here
//!
//! [`super::remembered`] — the projection of this dialog into the preferences
//! file. `commit` calls it, but *which* controls describe the operator rather
//! than the document is a separate judgement and lives beside its own argument.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-printdialog/print/commit.md`.

use crate::print::spooler::{self, Job, PageBitmap, SettingsSource, SpoolReport};
use crate::text::print as t;
use pdfcer_gui_base::opendoc::OpenDoc;

use super::{PrintDialog, US_LETTER_PORTRAIT_PT, autopaper, permission, verdicts};

impl PrintDialog {
    /// **What a finished commit owes the operator, and whether the window is
    /// done** — as a pure function, so it can be tested without a printer.
    pub(super) fn commit_notes(outcome: Result<&SpoolReport, &String>) -> Option<Vec<String>> {
        let report = outcome.ok()?;
        if let Some(sent) = &report.direct {
            let mut notes = vec![crate::text::print::direct::sent(
                &sent.uri,
                sent.receipt.job_id,
                &sent.receipt.ignored,
            )];
            notes.extend(sent.notes.iter().cloned());
            return Some(notes);
        }
        if let Some(handed) = &report.handed {
            let mut notes = vec![t::service_handed(report.pages)];
            notes.extend(handed.iter().cloned());
            return Some(notes);
        }
        let mut notes = vec![t::sent(report.pages)];
        // The only one of the four `SettingsSource` values that is disclosed,
        // and the operator could not learn it any other way: the job printed,
        // and everything the driver held that pdfcer does not model was
        // silently absent from it. See `SettingsSource::Synthesised`.
        if report.settings_source == SettingsSource::Synthesised {
            notes.push(t::settings_synthesised().to_owned());
        }
        if report.fell_back > 0 {
            notes.push(t::route::fell_back(
                report.fell_back,
                report.pages,
                &report.image_reasons,
            ));
        }
        if report.tally.text_outlined > 0 {
            notes.push(t::route::text_outlined(
                report.tally.text_outlined,
                report.tally.text_runs + report.tally.text_outlined,
            ));
        }
        if report.tally.patches > 0 {
            notes.push(t::route::patched(report.tally.patches));
        }
        if report.plates.pages > 0 {
            notes.push(crate::text::print::colour::plates_sent(
                report.plates.pages,
                report.plates.plates,
                &report.plates.inks,
            ));
        }
        if report.plates.refused > 0 {
            notes.push(crate::text::print::colour::plates_refused(
                report.plates.refused,
            ));
        }
        if report.tally.profiles_unused > 0 {
            notes.push(t::route::profiles_unused(
                report.tally.profiles_unused,
                &report.tally.profile_reasons,
            ));
        }
        // Both sentences in ONE call. `record_notes`' own doc comment records
        // why: the slot holds a single disclosure, so a second `record_note`
        // REPLACES the first rather than joining it, and which one survived
        // would be decided by statement order.
        Some(notes)
    }
    /// Render every planned sheet and hand them to the spooler.
    pub(super) fn commit(
        &self,
        printer: &str,
        doc: &OpenDoc,
        job: &Job,
        page_sizes: &[(f64, f64)],
    ) -> Result<SpoolReport, String> {
        if let permission::Permission::Forbidden = self.permission {
            return Err(t::printing_forbidden().to_owned());
        }
        if let Some(why) = self.icc.refusal() {
            return Err(why);
        }
        if spooler::service::is_service(printer) {
            return self.commit_service(doc, job, page_sizes);
        }
        if let Some(sent) = self.commit_direct(doc, job, page_sizes) {
            return sent;
        }
        // Lent to the spooler until `spool` returns, at the end of this scope.
        let mut fonts = super::route::JobFonts::for_route(self.vector_offered());
        let (mut bitmaps, plated, plates) = self.render_sheets(doc, job, page_sizes, &mut fonts)?;
        // The orientation page is the FIRST PLANNED page — the one `plan`
        // resolved orientation from. Not `pages[0]`: the sequence may be
        // reversed or range-filtered. Not the first bitmap either: a poster
        // sheet's bitmap is a tile, not the page.
        let first_page_pt = job
            .plans
            .first()
            .and_then(|plan| page_sizes.get(plan.index).copied())
            .unwrap_or(US_LETTER_PORTRAIT_PT);
        // A plate is an ink's density, not a colour: no profile, no recolour.
        for (sheet, _) in bitmaps.iter_mut().zip(&plated).filter(|(_, p)| !**p) {
            self.icc.sheet(&mut sheet.rgba);
            super::colour::recolour(&mut sheet.rgba, self.output_color, "sheet"); // ui-text-exempt: trace token
        }
        let config = self.finishing.config(printer, self.config.as_ref())?;
        spooler::spool(
            printer,
            &bitmaps,
            // The RESOLVED device, never `self.device`. `AutoFromPages` is
            // not a value `pdfcer-print` can act on, and handing it over would
            // silently print on whatever the machine was standing on while the
            // disclosure line above claimed a matched sheet.
            self.effective_device(),
            config.as_ref(),
            first_page_pt,
        )
        .map(|report| SpoolReport { plates, ..report })
        .map_err(|error| error.to_string())
    }

    /// Render every planned page (or poster tile, or imposed sheet) as one
    /// sheet bitmap, or a plain page as one per ink under separations. The
    /// second vector marks which sheets are plates.
    pub(super) fn render_sheets(
        &self,
        doc: &OpenDoc,
        job: &Job,
        page_sizes: &[(f64, f64)],
        fonts: &mut super::route::JobFonts,
    ) -> Result<(Vec<PageBitmap>, Vec<bool>, spooler::PlateTally), String> {
        // The SAME builder the preview calls. See `render_options` for the
        // choices it encodes and why a second copy of them here would defeat
        // the preview's purpose.
        // The stamped copy when a print-only header or footer is set.
        let copy = self.running.copy();
        let source = super::running::Source::of(doc, copy.as_deref());
        let options = render_options(source.scope(self.scope), doc)
            .with_edge_antialiasing(self.edges.at_dpi(job.resolution.dpi));
        crate::diag::trace(|| {
            format!(
                "print-edges choice={} dpi={} smoothed={} seamless={}", // ui-text-exempt: diagnostic trace
                self.edges.key(),
                job.resolution.dpi,
                options.edge_antialiasing != pdfcer_render::EdgeAntialiasing::Off,
                options.edge_antialiasing == pdfcer_render::EdgeAntialiasing::Supersampled
            )
        });
        let lines_pt = super::lines::paper_pt(self.lines, job.resolution.dpi);
        let view = source.session.view();
        let name = super::poster::document_name(doc);
        let vector = self.vector_offered();

        let mut bitmaps = Vec::with_capacity(job.plans.len());
        let mut plated = Vec::with_capacity(job.plans.len());
        let mut plates = spooler::PlateTally::default();
        for (i, plan) in job.plans.iter().enumerate() {
            plated.resize(bitmaps.len(), false);
            if let Some(sheet) = self.impose.out.get(i) {
                bitmaps.push(super::impose::render_sheet(
                    source, sheet, job, &options, lines_pt,
                )?);
                continue;
            }
            let (Some(page), Some(&size)) =
                (source.pages.get(plan.index), page_sizes.get(plan.index))
            else {
                // A plan naming a page the document no longer has. Skipped
                // rather than refused, matching `plan_job`'s own posture: *"a
                // job that refuses wholesale because one index is stale is
                // worse than one that prints what it can and reports the
                // count."*
                continue;
            };
            let mut options = options.clone();
            super::lines::apply(
                &mut options,
                lines_pt,
                plan.render_scale,
                plan.placement.scale,
            );
            if let Some(tile) = plan.tile {
                bitmaps.push(render_tile(&view, page, plan, &tile, &options, &name)?);
                continue;
            }
            if self.separations {
                for (sheet, plate) in
                    super::plates::sheets(&view, page, plan, size, &options, &mut plates)?
                {
                    bitmaps.push(sheet);
                    plated.push(plate);
                }
                continue;
            }
            bitmaps.push(super::route::plain_sheet(
                &view, page, plan, size, &options, vector, fonts,
            )?);
        }
        plated.resize(bitmaps.len(), false);
        Ok((bitmaps, plated, plates))
    }

    /// One trace line describing the job the dialog is currently showing.
    pub(super) fn trace_plan(
        &self,
        printer: Option<&str>,
        job: Option<&Job>,
        claim: verdicts::ClipClaim,
    ) {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "print-plan printer={printer:?} pending={} driver={:?} port={:?} sheets={:?} clipped={:?} \
                 claim={}:{} \
                 dpi={:?} capped={:?} uncapped_mb={:?} orientation={:?} duplex={:?} \
                 paper={:?} pick={} auto={} sheet={} largest={} mixed={} config={} \
                 scale={:?} tab={:?} {} {}",
                self.device_pending,
                self.printers.get(self.selected).map(|p| &p.driver),
                self.printers.get(self.selected).map(|p| &p.port),
                job.map(|j| j.plans.len()),
                job.map(Job::clipped),
                claim.trace_word(),
                claim.count(),
                job.map(|j| j.resolution.dpi),
                job.map(|j| j.resolution.capped),
                job.map(|j| j.resolution.uncapped_page_mb),
                self.device.orientation,
                self.device.duplex,
                // `paper=` and `sheet=` are on this line TOGETHER, and the
                // pairing is the assertion. `paper=` is what was asked for;
                // `sheet=` is the physical sheet the geometry came back with.
                // A build that took the request and planned against the
                // device's default anyway would show `paper=Form(8)` beside an
                // unchanged `sheet=` — the 77 %-scale defect in a second
                // dimension, and invisible in any other evidence.
                // The RESOLVED paper — what the driver was actually asked
                // for — beside `pick=`, which is what the operator chose, and
                // `auto=`, which is how the choice came out.
                //
                // Three fields because they are three claims: a build that
                // resolved `AutoFromPages` to the wrong sheet and one that
                // never resolved it at all are indistinguishable from `paper=`
                // alone, and a driven check needs to tell them apart.
                //
                // ⚠ `pick=` and `auto=` are deliberately NOT `{:?}`. A machine
                // reads these, and this project has already shipped a driven
                // check that reported the opposite of the truth because it was
                // parsing a `Debug` tuple. Both are stable tokens with their
                // own function and their own test.
                self.effective_device().paper,
                autopaper::pick_token(self.device.paper),
                autopaper::outcome_token(&self.auto_paper),
                autopaper::size_token(job.map(|j| j.device.physical_pt)),
                // `largest=` and `mixed=`, added for O167's driven check.
                //
                // `largest=` is the page the auto decision was made FOR, in the
                // same vocabulary as `sheet=` beside it — deliberately, so the
                // two can be compared literally rather than through a second
                // spelling free to drift. The pairing is the assertion, exactly
                // as `paper=`/`sheet=` is one field along: `auto=matched` with a
                // `largest=` that does not fit `sheet=` is a decision that ran
                // and got the wrong answer, and no other field on this line can
                // tell that from a decision that got the right one.
                //
                // ⚠ They are BOTH `none`/`off` when auto is not the operator's
                // choice, rather than absent. A missing field on a success line
                // is a parse bug by the harness's own contract, never a zero.
                autopaper::largest_token(&self.auto_paper),
                autopaper::mixed_token(&self.auto_paper),
                self.config.is_some(),
                job.and_then(|j| j.plans.first()).map(|p| p.placement.scale),
                self.active_tab,
                super::poster::trace_fields(job),
                super::impose::trace_fields(&self.impose, self.effective_device().duplex),
            )
        });
    }
}

/// The render options a print job — and its preview — are drawn with.
fn render_tile(
    view: &pdfcer_render::DocumentView<'_>,
    page: &pdfcer_model::page_tree::Page,
    plan: &spooler::PagePlan,
    tile: &pdfcer_gui_base::poster::Tile,
    options: &pdfcer_render::RenderOptions,
    name: &str,
) -> Result<PageBitmap, String> {
    // `source_pt` is physical points; the region is box units.
    let (s, u) = (tile.source_pt, page.user_unit);
    let region = pdfcer_gui_base::rasterregion::exact_region(
        (s.x / u, s.y / u, s.right() / u, s.bottom() / u),
        pdfcer_gui_base::rasterregion::PageFrame::of(page),
    );
    let rendered =
        pdfcer_render::render_page_region(view, page, plan.render_scale as f32, region, options)
            .map_err(|e| e.to_string())?;
    trace_ink(&rendered.diagnostics);
    if !tile.has_band() {
        return Ok(PageBitmap {
            width: rendered.pixmap.width(),
            height: rendered.pixmap.height(),
            rgba: rendered.pixmap.data().to_vec(),
            placement: spooler::Placement {
                scale: tile.tile_scale,
                offset_x_pt: tile.content_pt.x,
                offset_y_pt: tile.content_pt.y,
                clipped: false,
            },
            page_pt: (s.width, s.height),
            metafile: None,
            image_reason: None,
            tally: spooler::VectorTally::default(),
        });
    }
    let label = tile.labels.then(|| tile.label(name));
    let sheet = pdfcer_gui_base::poster::compose(
        &rendered.pixmap,
        tile,
        plan.render_scale / tile.tile_scale,
        label.as_deref(),
    )
    .ok_or_else(|| t::poster_sheet_too_large().to_owned())?;
    Ok(PageBitmap {
        width: sheet.width(),
        height: sheet.height(),
        rgba: sheet.data().to_vec(),
        placement: spooler::Placement {
            scale: 1.0,
            offset_x_pt: 0.0,
            offset_y_pt: 0.0,
            clipped: false,
        },
        page_pt: tile.extent_pt(),
        metafile: None,
        image_reason: None,
        tally: spooler::VectorTally::default(),
    })
}

/// The `print-ink` line for one rendered sheet: whether its page composited in
/// ink, and in how many row bands (`Diagnostics::cmyk_bands`, 0 = one pass).
/// A page over the ink buffer ceiling bands rather than falling back to sRGB;
/// only `refused` is the fallback.
pub(super) fn trace_ink(d: &pdfcer_render::Diagnostics) {
    crate::diag::trace(|| {
        format!(
            "print-ink engaged={} bands={} refused={}", // ui-text-exempt: diagnostic trace
            d.cmyk_buffer_engaged, d.cmyk_bands, d.cmyk_buffer_refused
        )
    });
}

/// The options of every print render, preview and spool alike: `scope`, paper's
/// annotation rule (`Print` set, `Hidden` clear, `NoView` ignored), and the layers
/// hidden on screen with the file's `Print` usage applied over them. The usage
/// lasts for the print, so it goes on a copy of the hidden set. Letters are
/// filled from their outlines (`GlyphRaster::Exact`), not placed to the
/// screen's quarter pixel.
pub(super) fn render_options(
    scope: pdfcer_render::AnnotationScope,
    doc: &OpenDoc,
) -> pdfcer_render::RenderOptions {
    use pdfcer_gui_base::settings::SettingsExt;
    let mut off = doc.hidden_layers();
    let _usage = pdfcer_annot::annot::apply_print_usage(&doc.session.view(), &mut off);
    let mut options = doc
        .settings
        .render_options()
        .with_annotation_scope(scope)
        .with_print_intent(true)
        .with_glyph_raster(pdfcer_render::GlyphRaster::Exact);
    options.layers = Some(pdfcer_render::LayerVisibility::hiding(off));
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layer hidden on screen stays off paper; the file's own usage adds to it
    /// without changing what the screen hides.
    #[test]
    fn a_print_leaves_out_the_layers_hidden_on_screen() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/print-impose.pdf");
        let document = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
        let pages = pdfcer_model::page_tree::pages(&document).expect("a page tree");
        let session = pdfcer_core::edit::EditSession::new(document);
        let mut doc = OpenDoc::new(path, session, pages);
        let hidden = pdfcer_model::object::ObjId::new(77, 0);
        doc.set_hidden_layers(std::iter::once(hidden).collect());

        let options = render_options(pdfcer_render::AnnotationScope::Document, &doc);

        let layers = options.layers.expect("a print always states its layers");
        assert!(layers.is_hidden(hidden));
        assert_eq!(doc.hidden_layers().len(), 1);
        // Paper takes letters filled from their outlines, not the screen's cache.
        assert_eq!(options.glyph_raster, pdfcer_render::GlyphRaster::Exact);
    }

    /// A spool report with the given page count and settings source.
    fn report(pages: usize, source: SettingsSource) -> SpoolReport {
        SpoolReport {
            plates: crate::print::spooler::PlateTally::default(),
            direct: None,
            handed: None,
            pages,
            printed: true,
            dpi: (300, 300),
            clipped_pages: 0,
            job_id: Some(1),
            settings_source: source,
            vector_sheets: 0,
            fell_back: 0,
            image_reasons: Vec::new(),
            tally: spooler::VectorTally::default(),
        }
    }

    /// **A successful print returns sentences, which is what closes the
    /// window** — the operator's 2026-09-03 report.
    #[test]
    fn a_successful_print_asks_the_dialog_to_close() {
        let ok = report(3, SettingsSource::DriverSupplied);
        assert!(
            PrintDialog::commit_notes(Ok(&ok)).is_some(),
            "a job that reached the spooler must produce a receipt, which is what closes the \
             window. Leaving it open is how one press became a dozen queued jobs."
        );
    }

    /// Pages the engine would not send as vector graphics are disclosed in
    /// the receipt, with the reason.
    #[test]
    fn pages_sent_as_images_are_disclosed() {
        let mut ok = report(4, SettingsSource::DriverSupplied);
        ok.fell_back = 1;
        ok.image_reasons = vec!["shading".to_owned()];
        let notes = PrintDialog::commit_notes(Ok(&ok)).expect("a receipt");
        assert!(
            notes
                .iter()
                .any(|n| n.contains("1 of 4 pages") && n.contains("shading")),
            "{notes:?}"
        );
        let clean = report(4, SettingsSource::DriverSupplied);
        assert_eq!(
            PrintDialog::commit_notes(Ok(&clean)).map(|n| n.len()),
            Some(1)
        );
    }

    /// Picture areas inside vector pages, and pages whose colour profile
    /// could not be used, each add a sentence; a job with neither adds none.
    #[test]
    fn patches_and_unused_profiles_are_disclosed() {
        let mut ok = report(3, SettingsSource::DriverSupplied);
        ok.tally = spooler::VectorTally {
            gradients: 5,
            transparent: 2,
            patches: 2,
            profiles_unused: 1,
            profile_reasons: spooler::ProfileReasons {
                wrong_channels: 1,
                ..spooler::ProfileReasons::default()
            },
            text_runs: 7,
            text_outlined: 3,
        };
        let notes = PrintDialog::commit_notes(Ok(&ok)).expect("a receipt");
        assert!(notes.iter().any(|n| n.starts_with("2 areas")), "{notes:?}");
        assert!(
            notes.iter().any(|n| n.starts_with("3 of 10 pieces")),
            "{notes:?}"
        );
        assert!(
            notes.iter().any(|n| n.starts_with("On 1 page")
                && n.ends_with(
                    "Why: the profile has the wrong number of colour channels (1 page)."
                )),
            "{notes:?}"
        );
        ok.tally.patches = 0;
        ok.tally.profiles_unused = 0;
        ok.tally.text_outlined = 0;
        assert_eq!(PrintDialog::commit_notes(Ok(&ok)).map(|n| n.len()), Some(1));
    }

    /// **A FAILED print leaves the window open**, and the asymmetry is
    /// deliberate rather than an oversight.
    #[test]
    fn a_failed_print_leaves_the_dialog_open() {
        let why = "the device is offline".to_owned();
        assert!(
            PrintDialog::commit_notes(Err(&why)).is_none(),
            "a failed job must NOT close the dialog: the footer's message is the only place the \
             reason appears, and the settings that produced it are still on screen."
        );
    }

    /// **The `Synthesised` disclosure travels WITH the receipt, in one call.**
    #[test]
    fn a_synthesised_settings_source_adds_a_second_sentence_to_the_same_receipt() {
        let plain = PrintDialog::commit_notes(Ok(&report(2, SettingsSource::DriverSupplied)))
            .expect("a success returns notes");
        let synthesised = PrintDialog::commit_notes(Ok(&report(2, SettingsSource::Synthesised)))
            .expect("a success returns notes");

        assert_eq!(plain.len(), 1, "an ordinary print says one thing");
        assert_eq!(
            synthesised.len(),
            2,
            "a job printed from settings pdfcer synthesised owes the operator that fact, and it \
             is the one `SettingsSource` value they could not learn any other way"
        );
        assert_eq!(
            plain[0], synthesised[0],
            "the receipt must be the same sentence and must come FIRST in both cases"
        );
    }
}
