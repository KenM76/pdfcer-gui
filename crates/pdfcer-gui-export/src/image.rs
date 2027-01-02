//! # `image` — pages written out as PNG, JPEG, JPEG XL, SVG or EMF
//!
//! `OPERATOR_REQUESTS.md` O120. The plan is checked before the picker; each
//! page is drawn through the settings funnel with the document's annotation
//! stance and layer overrides, so the file is a picture of what the operator
//! sees; the first failure stops the run and names its page.

mod plates;
mod writers;

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use crate::text::export_image as t;
use pdfcer_gui_base::diag::trace;
use pdfcer_gui_base::editdisclosure;
use pdfcer_gui_base::imageexport::{self, ImagePlan};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::settings::SettingsExt;
use pdfcer_gui_prefs::exportoptions::ImageFormat;
use pdfcer_settings::Settings;
use pdfcer_settings::presets::{PresetKey, RenderPreset, RenderStandard};

use crate::ExportDoc;
use plates::Target;
use writers::{Failed, Output, Produced};

/// What a run has written so far, and what its receipt owes.
#[derive(Default)]
struct Run {
    written: Vec<PathBuf>,
    notes: Vec<String>,
    /// The first file's own receipt line.
    first_line: Option<String>,
}

/// **Write one or more pages out as an image per page**, or one EMF per
/// separation plate when the plan asks for plates.
pub fn image(doc: &mut ExportDoc<'_>, plan: &ImagePlan) {
    if let Some(why) = plan.impossible() {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("export-image-refused reason={why:?}")
        });
        editdisclosure::record_note(doc.edit_epoch, t::refused(why).to_owned());
        return;
    }
    if plan.pages.is_empty() {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-image-declined reason=no-pages".to_owned()
        });
        editdisclosure::record_note(doc.edit_epoch, t::no_pages().to_owned());
        return;
    }

    let suggested = imageexport::suggested_path(&doc.path, plan.format);
    let Some(chosen) = doc.save_path(&suggested, t::save_dialog_title()) else {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-image-cancelled".to_owned()
        });
        return;
    };

    // A rendering standard is applied over a COPY, the engine CLI's own
    // `--standard` rule: the export is drawn as the standard says and the
    // operator's settings are never written.
    let standard = plan.standard.map(|s| standard_settings(&doc.settings, s));
    let settings = standard.as_ref().map_or(&doc.settings, |(copy, _)| copy);
    let options = render_options(doc, settings, plan);
    let run = write_pages(doc, plan, &chosen, &options);
    let changed = standard.as_ref().map(|(_, changed)| changed.len());
    finish(doc.edit_epoch, plan, changed, run);
}

/// The render options for an export, through the settings funnel and never
/// `RenderOptions::default()`.
///
/// The funnel applies the settings that decide what the picture LOOKS like
/// (CMYK intent, mask resampling, minification, JPEG polarity, missing
/// appearance state), so an export that skipped it would disagree with the
/// canvas. The annotation stance and layer overrides come from the document:
/// an operator who has hidden a layer asked for a picture of the drawing they
/// see. Neither is a control of the export window; both are on the ribbon.
fn render_options(
    doc: &OpenDoc,
    settings: &Settings,
    plan: &ImagePlan,
) -> pdfcer_render::RenderOptions {
    let mut options = drawing_options(settings).with_backdrop(if plan.renders_transparent() {
        pdfcer_render::PageBackdrop::Transparent
    } else {
        pdfcer_render::PageBackdrop::White
    });
    options.annotations = doc.annotations_visible();
    options.layers = doc.layer_visibility();
    options
}

/// The settings' options with letters filled from their outlines
/// (`GlyphRaster::Exact`) unless the operator chose another way: a written
/// picture is kept, so it does not take the screen's quarter-pixel placement by
/// default.
fn drawing_options(settings: &Settings) -> pdfcer_render::RenderOptions {
    settings
        .render_options()
        .with_glyph_raster(pdfcer_render::GlyphRaster::Exact)
        .with_raster_choices(&settings.raster_choices)
}

/// Write every page of `plan`, stopping at the first failure.
fn write_pages(
    doc: &OpenDoc,
    plan: &ImagePlan,
    chosen: &Path,
    options: &pdfcer_render::RenderOptions,
) -> Run {
    let multi = plan.is_multi_file();
    let scale = imageexport::scale_for(plan.dpi);
    // `session.view()`, NOT `session.document()`: the view composes the
    // overlay and the staging buffer, so unsaved edits are what gets exported.
    let view = doc.session.view();
    let mut run = Run::default();
    for &page_index in &plan.pages {
        let Some(page) = doc.pages.get(page_index) else {
            continue;
        };
        let at = Target {
            chosen,
            page_index,
            multi,
        };
        let step = if plan.plates {
            plates_page(&view, page, options, plan, &at, &mut run)
        } else {
            one_page(&view, page, scale, options, plan, &at, &mut run)
        };
        if step.is_break() {
            break;
        }
    }
    run
}

/// One page as one EMF per separation plate.
fn plates_page(
    view: &pdfcer_render::DocumentView<'_>,
    page: &pdfcer_model::page_tree::Page,
    options: &pdfcer_render::RenderOptions,
    plan: &ImagePlan,
    at: &Target<'_>,
    run: &mut Run,
) -> ControlFlow<()> {
    match plates::page(view, page, options, plan, at) {
        Ok(done) => {
            if run.written.is_empty() {
                // One file: its line leads; many: `wrote_many` does.
                let lead = usize::from(done.files.len() == 1);
                run.first_line = done.notes.first().cloned();
                run.notes.extend(done.notes.into_iter().skip(lead));
            }
            run.written.extend(done.files);
            ControlFlow::Continue(())
        }
        Err(stop) => {
            run.notes.push(stop);
            ControlFlow::Break(())
        }
    }
}

/// One page as one file in the plan's format.
fn one_page(
    view: &pdfcer_render::DocumentView<'_>,
    page: &pdfcer_model::page_tree::Page,
    scale: f32,
    options: &pdfcer_render::RenderOptions,
    plan: &ImagePlan,
    at: &Target<'_>,
    run: &mut Run,
) -> ControlFlow<()> {
    let page_index = at.page_index;
    let target = imageexport::output_path(at.chosen, plan.format, page_index, at.multi);
    let produced = match page_bytes(view, page, scale, options, plan) {
        Ok(produced) => produced,
        Err(failed) => {
            run.notes.push(failed_note(page_index, failed));
            return ControlFlow::Break(());
        }
    };
    if let Err(error) = std::fs::write(&target, &produced.bytes) {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("export-image-write-failed page={page_index} detail={error}")
        });
        run.notes.push(t::write_failed(&error.to_string()));
        return ControlFlow::Break(());
    }
    trace_written(page_index, plan, produced.bytes.len());

    // Only the FIRST page's fidelity notes are kept: what differs between
    // pages is the counters, and fifty copies of "text is written as
    // outlines" in one status line is a disclosure nobody reads.
    if run.written.is_empty() {
        let number = page_index.saturating_add(1);
        run.first_line = Some(receipt_line(&produced.kind, &target, number, plan.dpi));
        run.notes.extend(produced.notes);
    }
    run.written.push(target);
    ControlFlow::Continue(())
}

/// One page's bytes in the plan's format.
///
/// A `match` on the format, never `plan.format.is_vector()`: that predicate
/// answers "does the resolution mean a recording scale", and with two vector
/// writers it no longer says which writer. A sixth format is a compile error
/// here rather than a silent routing.
fn page_bytes(
    view: &pdfcer_render::DocumentView<'_>,
    page: &pdfcer_model::page_tree::Page,
    scale: f32,
    options: &pdfcer_render::RenderOptions,
    plan: &ImagePlan,
) -> Result<Output, Failed> {
    match plan.format {
        ImageFormat::Svg => writers::svg_bytes(view, page, options, plan),
        ImageFormat::Emf => writers::emf_bytes(view, page, options, plan),
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Jxl => {
            writers::raster_bytes(view, page, scale, options, plan)
        }
    }
}

/// The sentence a failed page stops the run with.
///
/// The two failures are told apart: "could not be drawn" is about the page
/// and recurs in any format; "could not be written as this format" is about
/// the encoder, and its commonest cause (`ExportError::TooLargeForJpeg`, JPEG's
/// 16-bit dimension field, ITU-T T.81 §B.2.2) is fixed by choosing PNG or a
/// lower resolution.
fn failed_note(page_index: usize, failed: Failed) -> String {
    let number = page_index.saturating_add(1);
    match failed {
        Failed::Render(detail) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-image-render-failed page={page_index} detail={detail}")
            });
            t::render_failed(number, &detail)
        }
        Failed::Encode(detail) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-image-encode-failed page={page_index} detail={detail}")
            });
            t::encode_failed(number, &detail)
        }
    }
}

/// One written page's `export-image` line.
fn trace_written(page_index: usize, plan: &ImagePlan, bytes: usize) {
    trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "export-image page={page_index} format={} bytes={bytes} dpi={} transparent={} \
             background={} standard={}",
            // The token, not `{:?}`: the window's `export-image-requested`
            // line and `preferences.txt` spell the format the same way.
            pdfcer_gui_prefs::prefs::exporting::image_format_key(plan.format),
            plan.dpi,
            u8::from(plan.transparent),
            plan.flatten_colour()
                .map_or_else(|| "none".to_owned(), |c| c.to_hex()),
            plan.standard.map_or("none", |s| s.as_str()),
        )
    });
}

/// The first file's receipt line.
fn receipt_line(kind: &Produced, target: &Path, number: usize, dpi: f32) -> String {
    let shown = target.display().to_string();
    match *kind {
        Produced::Raster { width, height } => t::wrote_raster(&shown, number, width, height, dpi),
        Produced::Vector { ops } => t::wrote_svg(&shown, number, ops),
        Produced::Metafile { ops, rasters } => t::wrote_emf(&shown, number, ops, rasters),
    }
}

/// Record the run's receipt: the lead line first (the file's own line, or the
/// count and the range of names), then the notes.
fn finish(epoch: u64, plan: &ImagePlan, changed: Option<usize>, mut run: Run) {
    if run.written.is_empty() {
        // Whatever went wrong has pushed its sentence; the fallback covers a
        // plan whose every page index was out of range.
        if run.notes.is_empty() {
            run.notes.push(t::no_pages().to_owned());
        }
        editdisclosure::record_notes(epoch, run.notes);
        return;
    }
    let lead = match run.written.as_slice() {
        [first, .., last] => t::wrote_many(
            run.written.len(),
            &first.display().to_string(),
            &last.display().to_string(),
        ),
        _ => run.first_line.unwrap_or_else(|| t::no_pages().to_owned()),
    };
    run.notes.insert(0, lead);
    if let (Some(s), Some(changed)) = (plan.standard, changed) {
        run.notes.push(t::drawn_as(s.title(), changed));
    }
    editdisclosure::record_notes(epoch, run.notes);
}

/// `settings` with `standard`'s rendering preset applied, and the keys it
/// changed. The copy is the export's; the operator's settings are untouched.
fn standard_settings(settings: &Settings, standard: RenderStandard) -> (Settings, Vec<PresetKey>) {
    let mut copy = settings.clone();
    let changed = RenderPreset::for_standard(standard).apply(&mut copy);
    trace(|| {
        let keys: Vec<&str> = changed.iter().map(|k| k.as_str()).collect();
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "export-image-standard standard={} changed={}", // ui-text-exempt: diagnostic trace
            standard.as_str(),
            keys.join(",")
        )
    });
    (copy, changed)
}

#[cfg(test)]
mod tests {
    use super::{Settings, drawing_options};
    use pdfcer_render::GlyphRaster;
    use pdfcer_settings::{RASTER_CHOICE_KEYS, raster_choice_values};

    /// A written picture has exact letters by default, and a saved choice of
    /// how letters are drawn wins over that default.
    #[test]
    fn a_picture_has_exact_letters_unless_the_settings_choose() {
        let mut settings = Settings::default();
        assert_eq!(drawing_options(&settings).glyph_raster, GlyphRaster::Exact);
        let key = RASTER_CHOICE_KEYS
            .iter()
            .find(|key| key.contains("glyph"))
            .expect("a letters choice");
        let mut seen = Vec::new();
        for value in raster_choice_values(key).expect("a known key") {
            settings
                .raster_choices
                .set(key, value)
                .expect("its own value");
            seen.push(drawing_options(&settings).glyph_raster);
        }
        assert!(seen.iter().any(|raster| *raster != GlyphRaster::Exact));
    }
}
