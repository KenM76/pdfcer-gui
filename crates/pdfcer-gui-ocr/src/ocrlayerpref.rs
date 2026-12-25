//! # `ocrlayerpref` — the colour the recognised text is drawn in
//!
//! One preference, `OPERATOR_REQUESTS.md` **O229**: *"we should be able to
//! change the editing colour of the ocr text layer just for editing, and
//! remember the user's setting."* This file holds the notation the preferences
//! file uses for it, in the shape [`super::fonts`] holds its own.
//! It also holds the colour's live copy for the running program ([`colour`],
//! [`sync`]) and the overlay slider's paint fraction ([`painted_fraction`]);
//! the canvas's `ocrlayer` draws with them.
//!
//! ## Why the default is magenta
//!
//! [`DEFAULT_COLOUR`] is a colour a scanned drawing is unlikely to
//! contain, so recognised text drawn in it cannot be mistaken for ink.
//!
//! ## Why hex, and why a bad value is reported rather than replaced
//!
//! `#CC0099` is what a colour is called everywhere an operator has met one,
//! and it round-trips through a text file with no separator question. Three
//! comma-separated numbers would need a rule for whitespace, a rule for a
//! fourth number, and a rule for `300`.
//!
//! A value this cannot read keeps the operator's **previous** colour and
//! raises a note naming the line, which is [`super::file`]'s standing posture:
//! someone who hand-edited a colour and typed it wrongly was trying to change
//! it, and silently substituting the default would be the one outcome they did
//! not ask for.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-ocr/ocrlayerpref.md`.

/// Read a colour out of the preferences file.
#[must_use]
pub fn parse(value: &str) -> Option<[u8; 3]> {
    let digits = value.trim().trim_start_matches('#');
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let pair = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    match digits.len() {
        6 => Some([pair(0)?, pair(2)?, pair(4)?]),
        // Doubled, not shifted: `#F80` is `#FF8800`, so the shorthand's
        // brightest digit stays the brightest byte. A shift would map `F` to
        // `F0` and quietly darken every colour written this way.
        3 => {
            let nibble = |at: usize| {
                u8::from_str_radix(&digits[at..=at], 16)
                    .ok()
                    .map(|n| n * 17)
            };
            Some([nibble(0)?, nibble(1)?, nibble(2)?])
        }
        _ => None,
    }
}

/// Write a colour for the preferences file, in the notation [`parse`] reads.
///
/// Upper case, because the file is read by eye and `#CC0099` is easier to
/// compare against a swatch than `#cc0099`.
#[must_use]
pub fn format(rgb: [u8; 3]) -> String {
    let [r, g, b] = rgb;
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// The colour the overlay is drawn in until the operator chooses another.
pub const DEFAULT_COLOUR: [u8; 3] = [204, 0, 153];

/// Where the overlay's colour lives while the program runs. Memory key.
const COLOUR_KEY: &str = "pdfcer.ocr-layer.colour"; // ui-text-exempt: a memory key, never displayed

/// The colour the overlay is drawn in, as the operator left it.
#[must_use]
pub fn colour(ctx: &egui::Context) -> [u8; 3] {
    ctx.data(|d| d.get_temp::<[u8; 3]>(egui::Id::new(COLOUR_KEY)))
        .unwrap_or(DEFAULT_COLOUR)
}

/// Mirror the persisted colour into the live one, once per frame.
pub fn sync(ctx: &egui::Context, rgb: [u8; 3]) {
    if colour(ctx) != rgb {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new(COLOUR_KEY), rgb));
    }
}

/// [`colour`] as egui sees it.
#[must_use]
pub fn colour32(ctx: &egui::Context) -> egui::Color32 {
    let [r, g, b] = colour(ctx);
    // NOT A THEME COLOUR: the operator's own, set through `OPERATOR_REQUESTS.md`
    // O229 and persisted. A theme must never move it — restyling the
    // application would change a colour chosen to contrast with a particular
    // scan, which the theme has no knowledge of.
    egui::Color32::from_rgb(r, g, b)
}

/// **Is this run part of the OCR layer?**
#[must_use]
pub fn is_ocr_run(run: &pdfcer_text::text_extract::TextRun) -> bool {
    run.glyphs.iter().any(|glyph| glyph.invisible)
}

/// **How much paint, from a slider position** — the one answer, and the one
/// the status bar must quote.
#[must_use]
pub fn painted_fraction(raw: f32) -> f32 {
    if raw.is_finite() {
        raw.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// How opaque the paper veil over the raster is, out of 255.
///
/// Rises with the slider: at the right-hand stop the veil is opaque and the
/// scan is gone, which is the design's *blank field behind the text*.
#[must_use]
pub fn veil_alpha(strength: f32) -> u8 {
    // `round` rather than a truncating cast: 1.0 must reach 255 exactly, or
    // the right-hand stop leaves one part in 255 of the scan showing through
    // and the "only the text layer is visible" end of O226 is not reached.
    (painted_fraction(strength) * 255.0).round() as u8
}

/// How opaque the overlay text is, out of 255.
#[must_use]
pub fn text_alpha(strength: f32) -> u8 {
    veil_alpha(strength)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Both stops, and the fact that they are the two ends.**
    #[test]
    fn the_slider_stops_are_no_paint_and_full_paint() {
        assert_eq!(veil_alpha(0.0), 0, "the left stop must not veil the scan");
        assert_eq!(veil_alpha(1.0), 255, "the right stop must blank the scan");
        assert_eq!(text_alpha(0.0), 0, "the left stop must draw no text");
        assert_eq!(text_alpha(1.0), 255, "the right stop must draw text fully");
    }

    /// Out-of-range and corrupt positions paint nothing rather than paint
    /// wrongly — the argument is on [`painted_fraction`].
    #[test]
    fn a_position_outside_the_range_is_clamped_and_a_corrupt_one_paints_nothing() {
        assert_eq!(veil_alpha(-1.0), 0);
        assert_eq!(veil_alpha(2.0), 255);
        assert_eq!(veil_alpha(f32::NAN), 0);
        assert_eq!(veil_alpha(f32::INFINITY), 0);
    }

    /// The midpoint is genuinely between the two, not at one of them.
    ///
    /// A cast that truncated, or a scale that used 256, would still pass the
    /// stops test above; this is what tells them apart.
    #[test]
    fn the_middle_of_the_slider_is_half_of_each() {
        let mid = veil_alpha(0.5);
        assert!(
            (120..=135).contains(&mid),
            "half the slider should be about half the paint, got {mid}"
        );
    }
}
