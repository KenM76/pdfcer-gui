//! # `linespacing` — a paragraph's line spacing as the operator chooses it
//!
//! [`LineSpacing`] is either a multiple of single spacing or an exact distance
//! between baselines in points. Single spacing is [`SINGLE`] times the font
//! size, the distance the engine lays new text out at, so "Single" is what an
//! untouched text box already has. [`ParagraphChange`] is what one press asks
//! of whole paragraphs.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-foundation/linespacing.md`.

use pdfcer_core::text_edit::BlockAlignment;

/// Single spacing, as a multiple of the font size.
pub const SINGLE: f64 = 1.2;

/// The multiples of single spacing a control offers, in menu order.
pub const PRESETS: [f64; 4] = [1.0, 1.15, 1.5, 2.0];

/// The smallest exact distance between baselines a control offers, in points.
pub const MIN_EXACT_PT: f64 = 1.0;

/// The largest.
pub const MAX_EXACT_PT: f64 = 1440.0;

/// How near a measured spacing must be to a preset to be named by it, as a
/// fraction of single spacing. A file writes coordinates to a few decimals.
const PRESET_TOLERANCE: f64 = 0.005;

/// The distance between a paragraph's baselines, as chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineSpacing {
    /// This many times single spacing at the paragraph's own font size.
    Multiple(f64),
    /// Exactly this many points.
    Exact(f64),
}

impl Default for LineSpacing {
    fn default() -> Self {
        Self::Multiple(1.0)
    }
}

impl LineSpacing {
    /// The distance between baselines in points for text of `size` points.
    #[must_use]
    pub fn points(self, size: f64) -> f64 {
        match self {
            Self::Multiple(times) => times * SINGLE * size,
            Self::Exact(points) => points.clamp(MIN_EXACT_PT, MAX_EXACT_PT),
        }
    }

    /// The choice that describes baselines `leading` points apart in text of
    /// `size` points: the preset it matches, else the exact distance.
    #[must_use]
    pub fn describing(leading: f64, size: f64) -> Self {
        let times = leading / (SINGLE * size);
        PRESETS
            .into_iter()
            .find(|preset| (times - preset).abs() <= PRESET_TOLERANCE)
            .map_or(Self::Exact(leading), Self::Multiple)
    }

    /// The choice as one trace token: `x1.5` or `18pt`.
    #[must_use]
    pub fn token(self) -> String {
        match self {
            Self::Multiple(times) => format!("x{times}"), // ui-text-exempt: trace token, never displayed
            Self::Exact(points) => format!("{points}pt"), // ui-text-exempt: trace token, never displayed
        }
    }
}

/// What one press changes about whole paragraphs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParagraphChange {
    /// Lay the lines out to this alignment.
    Align(BlockAlignment),
    /// Set the baselines this far apart.
    Spacing(LineSpacing),
}

/// An alignment as one trace token.
#[must_use]
pub const fn alignment_token(alignment: BlockAlignment) -> &'static str {
    // ui-text-exempt: trace tokens, never displayed
    match alignment {
        BlockAlignment::Left => "left",
        BlockAlignment::Center => "centre",
        BlockAlignment::Right => "right",
        BlockAlignment::Justified => "justified",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A multiple scales with the font; an exact distance does not.
    #[test]
    fn a_multiple_follows_the_font_size_and_an_exact_value_does_not() {
        assert!((LineSpacing::Multiple(1.5).points(10.0) - 18.0).abs() < 1e-9);
        assert!((LineSpacing::Multiple(1.5).points(20.0) - 36.0).abs() < 1e-9);
        assert!((LineSpacing::Exact(18.0).points(20.0) - 18.0).abs() < 1e-9);
    }

    /// Every preset read back at its own distance is named as that preset,
    /// through the rounding a saved file gives it.
    #[test]
    fn a_measured_distance_names_the_preset_it_matches() {
        for size in [7.0, 12.0, 36.0] {
            for preset in PRESETS {
                let written = LineSpacing::Multiple(preset).points(size) + 0.01;
                assert_eq!(
                    LineSpacing::describing(written, size),
                    LineSpacing::Multiple(preset)
                );
            }
        }
        assert_eq!(
            LineSpacing::describing(17.0, 12.0),
            LineSpacing::Exact(17.0)
        );
    }

    /// The traces' tokens.
    #[test]
    fn the_trace_tokens_are_plain_words() {
        assert_eq!(LineSpacing::Multiple(1.15).token(), "x1.15");
        assert_eq!(LineSpacing::Exact(18.5).token(), "18.5pt");
        assert_eq!(alignment_token(BlockAlignment::Center), "centre");
    }
}
