//! # `sheettext` — print text and lines into a composed sheet's bitmap
//!
//! Poster labels and booklet instructions are words the engine places but
//! leaves to the caller to draw. They are filled here from pdfcer's bundled
//! standard-14 faces, advanced by the Adobe Core-14 widths, so a raster
//! sheet reads like the engine's composed PDF of the same job.
//!
//! Coordinates are device pixels, top-left origin, `+y` down.

use std::collections::HashMap;
use std::sync::OnceLock;

use pdfcer_fonts::fontdata::Std14;
use pdfcer_render::tiny_skia;

/// The face a line is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// Courier: every glyph one width.
    Fixed,
    /// Helvetica: the engine's face for printed instructions.
    Sans,
}

impl Face {
    fn keys(self) -> (pdfcer_render::FallbackKey, Std14) {
        match self {
            Self::Fixed => (pdfcer_render::FallbackKey::Fixed, Std14::Courier),
            Self::Sans => (pdfcer_render::FallbackKey::Sans, Std14::Helvetica),
        }
    }
}

/// Black, anti-aliased: the ink every mark and line is drawn in.
#[must_use]
pub fn ink() -> tiny_skia::Paint<'static> {
    let mut ink = tiny_skia::Paint::default();
    ink.set_color(tiny_skia::Color::BLACK);
    ink.anti_alias = true;
    ink
}

/// Stroke the segment `from`–`to` (device pixels) `width` pixels wide.
pub fn line(
    sheet: &mut tiny_skia::Pixmap,
    from: (f64, f64),
    to: (f64, f64),
    width: f64,
    ink: &tiny_skia::Paint<'_>,
) {
    let mut path = tiny_skia::PathBuilder::new();
    path.move_to(from.0 as f32, from.1 as f32);
    path.line_to(to.0 as f32, to.1 as f32);
    let stroke = tiny_skia::Stroke {
        width: width.max(1.0) as f32,
        ..tiny_skia::Stroke::default()
    };
    if let Some(path) = path.finish() {
        sheet.stroke_path(&path, ink, &stroke, tiny_skia::Transform::identity(), None);
    }
}

/// Fill `text` in `face`, baseline starting at `(x, y)` device pixels,
/// `size` device pixels per em.
///
/// Characters outside `WinAnsiEncoding` print as `?`: the faces are
/// addressed by glyph name, and WinAnsi is the name table the engine exposes.
pub fn draw(
    sheet: &mut tiny_skia::Pixmap,
    text: &str,
    (x, y): (f64, f64),
    size: f64,
    face: Face,
    ink: &tiny_skia::Paint<'_>,
) {
    let (key, metrics) = face.keys();
    let faces = pdfcer_render::font::bundled::faces();
    let Some(data) = faces.get(&key) else {
        return;
    };
    let Ok(font) = pdfcer_render::font::program::FontProgram::parse(data.bytes()) else {
        return;
    };
    let em = f64::from(font.upem());
    if em <= 0.0 {
        return;
    }
    let s = size / em;
    let names = glyph_names();
    let mut pen = x;
    for ch in text.chars() {
        let name = names.get(&ch).copied().unwrap_or("question");
        if let Some(gid) = font.glyph_for_name(name)
            && let Ok(Some(path)) = font.outline(gid)
        {
            let at =
                tiny_skia::Transform::from_row(s as f32, 0.0, 0.0, -s as f32, pen as f32, y as f32);
            sheet.fill_path(&path, ink, tiny_skia::FillRule::Winding, at, None);
        }
        let advance = pdfcer_fonts::fontdata::std14_width(metrics, name).unwrap_or(500);
        pen += f64::from(advance) / 1000.0 * size;
    }
}

/// Character → glyph name, over `WinAnsiEncoding`.
fn glyph_names() -> &'static HashMap<char, &'static str> {
    static NAMES: OnceLock<HashMap<char, &'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        use pdfcer_fonts::fontdata::{BaseEncoding, encoding_glyph_name, glyph_name_to_unicode};
        (0..=u8::MAX)
            .filter_map(|code| encoding_glyph_name(BaseEncoding::WinAnsi, code))
            .filter_map(|name| glyph_name_to_unicode(name).map(|ch| (ch, name)))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inked(face: Face) -> usize {
        let mut sheet = tiny_skia::Pixmap::new(200, 40).expect("pixmap");
        sheet.fill(tiny_skia::Color::WHITE);
        draw(&mut sheet, "Cut here", (4.0, 30.0), 20.0, face, &ink());
        sheet.pixels().iter().filter(|p| p.red() < 128).count()
    }

    #[test]
    fn both_faces_put_ink_on_the_sheet() {
        assert!(inked(Face::Fixed) > 0);
        assert!(inked(Face::Sans) > 0);
    }
}
