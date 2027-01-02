//! How a page becomes the raster a recogniser reads: the render options it is
//! drawn with, its size, and the optional enlargement before reading.
//!
//! Recognition reads the raster rather than showing it, so images drawn larger
//! than their own pixels are smoothed (`MagnifyFilter::Smooth`, the engine
//! CLI's OCR default) where the display keeps point sampling; PaddleOCR-VL
//! excepted (see [`magnify`]). How edges, outlines, tiny shapes and letters are
//! drawn is fixed here; every other render option comes from the operator's
//! settings through the funnel.

use pdfcer_model::page_tree::Page;
use pdfcer_ocr::upscale::Upscale;
use pdfcer_render::RenderOptions;
use pdfcer_settings::MagnifyFilter;

/// The magnification filter `model`'s rasters are drawn with: smooth, except
/// for PaddleOCR-VL, which reads the display's point sampling. On a smoothed
/// scan VL falls into repeating one line and the engine's loop stop ends the
/// page minutes later with part of it read; point-sampled it reads the page in
/// seconds. It resizes every region itself, so smoothing first buys it
/// nothing.
#[must_use]
pub fn magnify(model: &pdfcer_ocr::addons::OcrModel) -> MagnifyFilter {
    // ui-text-exempt: an engine token, never displayed.
    if model.engine == "paddle-vl" {
        MagnifyFilter::PointSample
    } else {
        MagnifyFilter::Smooth
    }
}

/// `configured` (the settings funnel's options) as `model`'s raster draws them.
/// Letters are filled from their outlines (`GlyphRaster::Exact`) and the other
/// drawing choices are the renderer's own, so what a model reads does not depend
/// on how the operator likes pages to look.
#[must_use]
pub fn raster_options(
    configured: RenderOptions,
    model: &pdfcer_ocr::addons::OcrModel,
) -> RenderOptions {
    configured
        .with_image_magnify(magnify(model))
        .with_image_edges(pdfcer_render::ImageEdges::default())
        .with_text_stroke_width(pdfcer_render::TextStrokeWidth::default())
        .with_sub_pixel_fill(pdfcer_render::SubPixelFill::default())
        .with_glyph_raster(pdfcer_render::GlyphRaster::Exact)
}

/// The pixel size `page` is rasterised at for recognition, `(width, height)`;
/// `None` for a page with no area.
#[must_use]
pub fn raster_size(page: &Page) -> Option<(u32, u32)> {
    let b = page.crop_box;
    let (w, h) = (b.urx - b.llx, b.ury - b.lly);
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let scale = super::raster_scale(super::fitted_dpi(w, h));
    let (pw, ph, _) = pdfcer_render::page_device_geometry(page, scale);
    Some((pw, ph))
}

/// Whether `model` may be read through an enlargement: all but PaddleOCR-VL,
/// which resizes every region to its own model's size. Restates the rule
/// `OcrRunner::load` enforces with `RunnerError::UpscaleUnsupported`.
#[must_use]
pub fn can_upscale(model: &pdfcer_ocr::addons::OcrModel) -> bool {
    // ui-text-exempt: an engine token, never displayed.
    model.engine != "paddle-vl"
}

/// An enlargement a run applied, for the off-canvas report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Enlarged {
    /// What was asked of the engine.
    pub upscale: Upscale,
    /// The last page's raster, as rendered.
    pub from: (u32, u32),
    /// The same raster as the engine read it.
    pub to: (u32, u32),
}

impl Enlarged {
    /// The enlargement of a `from` raster, or `None` when `upscale` changes
    /// nothing.
    #[must_use]
    pub fn of(upscale: Option<Upscale>, from: (u32, u32)) -> Option<Self> {
        let upscale = upscale.filter(|u| !u.is_identity())?;
        Some(Self {
            upscale,
            from,
            to: upscale.output_size(from.0, from.1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_ocr::upscale::UpscaleFilter;

    #[test]
    fn identity_is_no_enlargement() {
        let one = Upscale::new(1.0, UpscaleFilter::Bicubic).unwrap();
        assert_eq!(Enlarged::of(Some(one), (10, 20)), None);
        assert_eq!(Enlarged::of(None, (10, 20)), None);
    }

    #[test]
    fn enlargement_reports_both_sizes() {
        let three = Upscale::new(3.0, UpscaleFilter::Lanczos).unwrap();
        let e = Enlarged::of(Some(three), (100, 50)).unwrap();
        assert_eq!((e.from, e.to), ((100, 50), (300, 150)));
    }

    fn model(engine: &str) -> pdfcer_ocr::addons::OcrModel {
        pdfcer_ocr::addons::OcrModel {
            name: engine.to_owned(),
            engine: engine.to_owned(),
            folder: std::path::PathBuf::new(),
            root: std::path::PathBuf::new(),
            manifest: None,
        }
    }

    /// How the operator likes pages drawn does not change what a model reads.
    #[test]
    fn the_drawing_choices_do_not_reach_recognition() {
        use pdfcer_render::{GlyphRaster, ImageEdges, SubPixelFill, TextStrokeWidth};
        let looks = RenderOptions::default()
            .with_image_edges(ImageEdges::Antialiased)
            .with_text_stroke_width(TextStrokeWidth::OnePixelFloor)
            .with_sub_pixel_fill(SubPixelFill::Coverage)
            .with_glyph_raster(GlyphRaster::Fast);
        let read = raster_options(looks, &model("ocrs"));
        assert_eq!(read.image_edges, ImageEdges::default());
        assert_eq!(read.text_stroke_width, TextStrokeWidth::default());
        assert_eq!(read.sub_pixel_fill, SubPixelFill::default());
        assert_eq!(read.glyph_raster, GlyphRaster::Exact);
    }

    #[test]
    fn ocr_rasters_magnify_smoothly_but_for_vl() {
        assert_eq!(magnify(&model("ocrs")), MagnifyFilter::Smooth);
        assert_eq!(magnify(&model("paddle")), MagnifyFilter::Smooth);
        assert_eq!(magnify(&model("paddle-vl")), MagnifyFilter::PointSample);
    }
}
