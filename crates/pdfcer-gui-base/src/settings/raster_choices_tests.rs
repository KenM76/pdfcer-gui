//! The operator's four drawing choices reach the renderer through
//! `SettingsExt::render_options`, the one funnel every render route takes.

use super::SettingsExt;
use pdfcer_render::{GlyphRaster, ImageEdges, RenderOptions, SubPixelFill, TextStrokeWidth};
use pdfcer_settings::{RASTER_CHOICE_KEYS, Settings, raster_choice_values};

type Drawn = (ImageEdges, TextStrokeWidth, SubPixelFill, GlyphRaster);

fn drawn(options: &RenderOptions) -> Drawn {
    (
        options.image_edges,
        options.text_stroke_width,
        options.sub_pixel_fill,
        options.glyph_raster,
    )
}

fn with(key: &str, value: &str) -> Settings {
    let mut settings = Settings::default();
    settings
        .raster_choices
        .set(key, value)
        .expect("a known choice");
    settings
}

#[test]
fn every_choice_reaches_the_renderers_options_and_no_other() {
    let normal = drawn(&RenderOptions::default());
    assert_eq!(drawn(&Settings::default().render_options()), normal);
    let moved = |key, value| drawn(&with(key, value).render_options());
    let (edges, stroke, fill, glyphs) = normal;
    for (key, value, want) in [
        (
            "image_edges",
            "snapped",
            (ImageEdges::Snapped, stroke, fill, glyphs),
        ),
        (
            "image_edges",
            "antialiased",
            (ImageEdges::Antialiased, stroke, fill, glyphs),
        ),
        (
            "text_stroke_width",
            "true_width",
            (edges, TextStrokeWidth::TrueWidth, fill, glyphs),
        ),
        (
            "text_stroke_width",
            "one_pixel_floor",
            (edges, TextStrokeWidth::OnePixelFloor, fill, glyphs),
        ),
        (
            "sub_pixel_fill",
            "touched",
            (edges, stroke, SubPixelFill::Touched, glyphs),
        ),
        (
            "sub_pixel_fill",
            "coverage",
            (edges, stroke, SubPixelFill::Coverage, glyphs),
        ),
        (
            "glyph_raster",
            "fast",
            (edges, stroke, fill, GlyphRaster::Fast),
        ),
        (
            "glyph_raster",
            "area",
            (edges, stroke, fill, GlyphRaster::Area),
        ),
        (
            "glyph_raster",
            "exact",
            (edges, stroke, fill, GlyphRaster::Exact),
        ),
    ] {
        assert_eq!(moved(key, value), want, "{key} = {value}");
    }
}

/// A choice survives a save and a reload, including one another program put in
/// the file.
#[test]
fn every_choice_survives_a_save_and_a_reload() {
    for key in RASTER_CHOICE_KEYS {
        for value in raster_choice_values(key).expect("a known key") {
            let mut notes = Vec::new();
            let read = Settings::parse(&format!("{key} = {value}\n"), &mut notes);
            assert!(notes.is_empty(), "{notes:?}");
            assert_eq!(
                read.raster_choices.get(key),
                with(key, value).raster_choices.get(key)
            );
            let again = Settings::parse(&read.write_to_string(), &mut notes);
            assert!(notes.is_empty(), "{notes:?}");
            assert_eq!(again.raster_choices, read.raster_choices, "{key} = {value}");
        }
    }
}
