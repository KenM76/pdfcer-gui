//! # `image::writers` — one page's bytes in each image format, and what each discloses

use pdfcer_gui_base::imageexport::ImagePlan;

/// The receipt's background sentence: kept clear, or the colour flattened onto.
fn background_note(plan: &ImagePlan) -> String {
    match plan.flatten_colour() {
        None => pdfcer_gui_base::text::export_image::transparency_kept().to_owned(),
        Some(pdfcer_render::export::Rgb::WHITE) => {
            pdfcer_gui_base::text::export_image::flattened_to_white().to_owned()
        }
        Some(colour) => pdfcer_gui_base::text::export_image::flattened_to(&colour.to_hex()),
    }
}

/// What one page's writer produced: the bytes, the shape of its receipt line,
/// and whatever it has to disclose.
pub(super) struct Output {
    pub bytes: Vec<u8>,
    pub kind: Produced,
    pub notes: Vec<String>,
}

/// Why a page's writer failed, kept apart because the two failures ask
/// different things of the operator.
pub(super) enum Failed {
    /// The page could not be rasterised or recorded.
    Render(String),
    /// The bytes existed and the encoder would not take them.
    Encode(String),
}

/// Which receipt line a page's output earns.
pub(super) enum Produced {
    /// Pixels — the line names the pixel count and the resolution recorded in
    /// the file.
    Raster { width: u32, height: u32 },
    /// Geometry — the line names the drawing operations, which is the only
    /// honest size measure a vector file has.
    Vector { ops: usize },
    /// Geometry **and** pictures, which is what a metafile always is.
    ///
    /// A separate variant rather than reusing [`Self::Vector`], because the
    /// receipt has a second number to give: `ops` is only the part that
    /// stayed lines, and a metafile that is half `EMR_ALPHABLEND` would
    /// otherwise be described in exactly the same words as one that is all
    /// geometry. See `pdfcer_gui_base::text::export_image::wrote_emf`.
    Metafile { ops: usize, rasters: usize },
}

/// One page, encoded as PNG or JPEG.
///
/// A JPEG XL file. `background: None` keeps the alpha channel, which is what
/// a transparent plan asks for.
#[cfg(feature = "jxl-write")]
fn jxl_bytes(
    pixmap: &pdfcer_render::tiny_skia::Pixmap,
    plan: &ImagePlan,
) -> Result<Vec<u8>, pdfcer_render::export::ExportError> {
    let mut jxl = pdfcer_render::export::JxlOptions::default();
    jxl.distance = pdfcer_gui_base::imageexport::jxl_distance(plan.quality);
    jxl.background = plan.flatten_colour();
    pdfcer_render::export::encode_jxl(pixmap, &jxl).map(|e| e.bytes)
}

/// A build without the encoder never offers the format
/// (`ImageFormat::is_offered`); a plan naming it anyway writes the lossless
/// PNG rather than nothing.
#[cfg(not(feature = "jxl-write"))]
fn jxl_bytes(
    pixmap: &pdfcer_render::tiny_skia::Pixmap,
    plan: &ImagePlan,
) -> Result<Vec<u8>, pdfcer_render::export::ExportError> {
    pdfcer_render::export::encode_png(pixmap, Some(plan.dpi))
}

pub(super) fn raster_bytes(
    view: &pdfcer_render::DocumentView<'_>,
    page: &pdfcer_model::page_tree::Page,
    scale: f32,
    options: &pdfcer_render::RenderOptions,
    plan: &ImagePlan,
) -> Result<Output, Failed> {
    use pdfcer_gui_base::imageexport::ImageFormat;

    let rendered = pdfcer_render::render_page_with_view(view, page, scale, options)
        .map_err(|error| Failed::Render(error.to_string()))?;
    // A PNG asked for a colour other than white was rendered clear and is
    // composited here; a JPEG and a JPEG XL composite through their encoder's
    // `background`.
    let pixmap = match (plan.format, plan.flatten_colour()) {
        (ImageFormat::Png, Some(colour)) => {
            pdfcer_render::export::flatten_over(&rendered.pixmap, colour)
        }
        _ => std::borrow::Cow::Borrowed(&rendered.pixmap),
    };
    let pixmap = pixmap.as_ref();
    let (width, height) = (pixmap.width(), pixmap.height());

    // `Some(dpi)`, never `None`. The engine's note is unambiguous about
    // what leaving it out costs: *"without `pHYs` Word places a 300 DPI page
    // four times too large."* That is not a metadata nicety — it is the
    // difference between a paste the size of the page and one four times it,
    // and there is no case in which pdfcer knows the resolution and should
    // decline to write it down.
    let bytes = match plan.format {
        ImageFormat::Png => pdfcer_render::export::encode_png(pixmap, Some(plan.dpi)),
        ImageFormat::Jpeg => {
            // `#[non_exhaustive]`: default, then assign. A struct literal will
            // not compile from outside the crate, and that is the engine
            // reserving the right to add a field — which this call site should
            // inherit rather than have to be told about.
            let mut jpeg = pdfcer_render::export::JpegOptions::default();
            jpeg.quality = plan.quality;
            jpeg.dpi = Some(plan.dpi);
            // A transparent JPEG was refused before the picker opened, so the
            // plan carries a flatten colour here; a non-white one was rendered
            // clear and is composited by the encoder.
            jpeg.background = plan
                .flatten_colour()
                .unwrap_or(pdfcer_render::export::Rgb::WHITE);
            pdfcer_render::export::encode_jpeg(pixmap, &jpeg)
        }
        ImageFormat::Jxl => jxl_bytes(pixmap, plan),
        // Unreachable — the caller matches on the format and sends these two
        // to `svg_bytes` and `emf_bytes`. Written as arms returning the
        // lossless format rather than as `unreachable!`, because a panic
        // inside an export is never the right answer to a fifth variant
        // arriving, and because a PNG on disk under a wrong extension is a
        // file the operator can still open.
        //
        // Note that these arms cost nothing in safety: the caller's own
        // `match` is exhaustive, so a fifth format is a compile error THERE —
        // at the routing decision, which is where it can be answered — and
        // never silently lands here.
        ImageFormat::Svg | ImageFormat::Emf => {
            pdfcer_render::export::encode_png(pixmap, Some(plan.dpi))
        }
    }
    .map_err(|error| Failed::Encode(error.to_string()))?;

    let notes = vec![background_note(plan)];
    Ok(Output {
        bytes,
        kind: Produced::Raster { width, height },
        notes,
    })
}

/// One page, recorded as SVG.
pub(super) fn svg_bytes(
    view: &pdfcer_render::DocumentView<'_>,
    page: &pdfcer_model::page_tree::Page,
    options: &pdfcer_render::RenderOptions,
    plan: &ImagePlan,
) -> Result<Output, Failed> {
    // The BACKGROUND, not the backdrop. `export_svg_view`'s own doc: *"The
    // backdrop field of `render` is ignored: an SVG's background is
    // `SvgOptions::background`."* Setting one and expecting the other is
    // precisely the shape of mistake that ships a window promising transparency
    // and a file that is opaque — so both are set, from the same flag, and this
    // comment is why the apparent duplication is not one.
    let svg_options = pdfcer_render::svg::SvgOptions::default()
        .with_raster_dpi(plan.dpi)
        .with_background(plan.flatten_colour())
        .with_text(if plan.keep_text {
            pdfcer_render::svg::SvgText::KeepText
        } else {
            pdfcer_render::svg::SvgText::Outlines
        });
    let export = pdfcer_render::svg::export_svg_view(view, page, options, &svg_options)
        .map_err(|error| Failed::Render(error.to_string()))?;

    let mut notes = vec![background_note(plan)];
    // Rule 4's content. The text sentences lead — outlines, or what keep-text
    // kept and why the rest fell back — then every counter the recording had
    // to raise. See `pdfcer_gui_base::text::export_image` and `export_keeptext`.
    let text = if plan.keep_text {
        trace_svg_text(&export.outcome.text);
        pdfcer_gui_base::text::export_keeptext::svg_kept(&export.outcome.text)
    } else {
        vec![pdfcer_gui_base::text::export_image::svg_text_is_outlines().to_owned()]
    };
    notes.extend(pdfcer_gui_base::text::export_image::svg_fidelity_with(
        text,
        &export.outcome.tally,
        export.outcome.dashed_strokes_pre_applied,
        export.outcome.blend_modes_used,
    ));
    let ops = export.outcome.ops;
    Ok(Output {
        bytes: export.svg.into_bytes(),
        kind: Produced::Vector { ops },
        notes,
    })
}

/// One page, recorded as a Windows Enhanced Metafile ([MS-EMF]).
pub(super) fn emf_bytes(
    view: &pdfcer_render::DocumentView<'_>,
    page: &pdfcer_model::page_tree::Page,
    options: &pdfcer_render::RenderOptions,
    plan: &ImagePlan,
) -> Result<Output, Failed> {
    let emf_options = pdfcer_emf::EmfOptions::default()
        .with_raster_dpi(plan.dpi)
        .with_background(plan.flatten_colour())
        .with_text(if plan.keep_text {
            pdfcer_emf::EmfText::KeepText
        } else {
            pdfcer_emf::EmfText::Outlines
        });
    let export = pdfcer_emf::export_emf_view(view, page, options, &emf_options)
        .map_err(|error| Failed::Render(error.to_string()))?;

    let mut notes = vec![background_note(plan)];
    // Rule 4's content, through the shell's own `EmfCounts` rather than
    // the engine's `EmfOutcome`. The reason is testability and it is argued in
    // full on `EmfCounts` itself: `EmfOutcome` is `#[non_exhaustive]` with no
    // `Default`, so no test in this crate could ever build one, and the
    // counters-to-sentences mapping is the part of this path most worth
    // testing.
    let counts = pdfcer_gui_base::imageexport::EmfCounts::from(&export.outcome);
    let text = if plan.keep_text {
        trace_emf_text(&export.outcome.text);
        pdfcer_gui_base::text::export_keeptext::emf_kept(&export.outcome.text)
    } else {
        vec![pdfcer_gui_base::text::export_image::emf_text_is_outlines().to_owned()]
    };
    notes.extend(pdfcer_gui_base::text::export_image::emf_fidelity_with(
        text, &counts,
    ));
    Ok(Output {
        bytes: export.emf,
        kind: Produced::Metafile {
            ops: counts.ops,
            rasters: counts.rasters_embedded,
        },
        notes,
    })
}

/// Trace an SVG keep-text outcome, in the engine CLI's `svg-text:` vocabulary.
fn trace_svg_text(o: &pdfcer_render::svg::SvgTextOutcome) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "export-image-svg-text kept={} outlines={} fonts={} not_sfnt={} paint={} \
             unmapped={} conflict={} geometry={} font_build={} restricted={}",
            o.runs_as_text,
            o.runs_as_outlines(),
            o.fonts_embedded,
            o.fallback_not_sfnt,
            o.fallback_paint,
            o.fallback_unmapped,
            o.fallback_conflict,
            o.fallback_geometry,
            o.fallback_font_build,
            o.fallback_restricted,
        )
    });
}

/// Trace an EMF keep-text outcome, in the engine CLI's `emf-text:` vocabulary.
fn trace_emf_text(o: &pdfcer_emf::EmfTextOutcome) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed
        format!(
            "export-image-emf-text kept={} outlines={} paint={} unmapped={} \
             geometry={} symbol_face={}",
            o.runs_as_text,
            o.runs_as_outlines(),
            o.fallback_paint,
            o.fallback_unmapped,
            o.fallback_geometry,
            o.fallback_symbol_face,
        )
    });
}
