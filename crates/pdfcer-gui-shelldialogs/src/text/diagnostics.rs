//! # `text::diagnostics` — this crate's share of the `diagnostics` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-shelldialogs/text/diagnostics.md`.

pub use pdfcer_gui_base::text::diagnostics::*;
use pdfcer_render::interpret::BlendSpaceFrom;

/// **What colour space this page was BLENDED in** - one short line, beside the
/// other two measurements.
#[must_use]
pub const fn blended_in(composites_in_ink: bool) -> &'static str {
    if composites_in_ink {
        "Blended in CMYK ink"
    } else {
        "Blended in screen colour (RGB)"
    }
}

/// **Where that blending space was decided**, which is a different fact from
/// what it is, and the only one of the two an operator can act on.
#[must_use]
pub const fn blend_space_from(source: BlendSpaceFrom) -> &'static str {
    match source {
        BlendSpaceFrom::PageGroup => "The page declares that space itself",
        BlendSpaceFrom::DeviceNative => {
            "The page declares no space, so the screen's own colour stands"
        }
        BlendSpaceFrom::OutputIntent => {
            "The page declares no space, so the file's print output intent decided it - Settings > Colour is where that rule lives"
        }
    }
}

/// Hover text for the measurement group.
///
/// Carries the one fact that stops the duration being misread, in the
/// operator's terms rather than as a percentage.
#[must_use]
pub fn raster_tooltip() -> &'static str {
    "On a dense drawing almost all of the cost is in the content rather than \
     in the pixel count, so a smaller raster is usually not a faster one."
}

/// Heading above the list of findings.
#[must_use]
pub fn findings_heading() -> &'static str {
    "What the renderer had to substitute or leave out"
}

/// Shown when there is no raster to describe.
#[must_use]
pub fn nothing_drawn() -> &'static str {
    "This page has not been drawn yet, so there is nothing to report. The \
     canvas says so in its own words if a render failed."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The three blend-space origins are three different sentences**, and the
    /// falsification is per-variant rather than one combined assertion.
    #[test]
    fn every_blend_space_origin_says_something_different() {
        let all = [
            BlendSpaceFrom::PageGroup,
            BlendSpaceFrom::DeviceNative,
            BlendSpaceFrom::OutputIntent,
        ];
        for (i, a) in all.iter().enumerate() {
            assert!(
                !blend_space_from(*a).is_empty(),
                "an origin with no sentence is a silence, not a short answer"
            );
            for b in &all[i + 1..] {
                assert_ne!(
                    blend_space_from(*a),
                    blend_space_from(*b),
                    "two origins share one sentence, so one of them is wrong"
                );
            }
        }
    }

    /// **Only the output-intent origin points at a setting**, because it is the
    /// only one a setting can change.
    #[test]
    fn only_the_output_intent_origin_names_the_setting() {
        assert!(
            blend_space_from(BlendSpaceFrom::OutputIntent).contains("Settings"),
            "the one origin a control governs must name that control"
        );
        for quiet in [BlendSpaceFrom::PageGroup, BlendSpaceFrom::DeviceNative] {
            let line = blend_space_from(quiet);
            assert!(
                !line.contains("Settings"),
                "this origin cannot be changed by a setting, so naming one sends \
                 the operator somewhere that will not help: {line}"
            );
        }
    }

    /// **Ink and screen are different sentences, and neither is a bare word.**
    #[test]
    fn the_blend_line_says_what_was_blended_and_not_just_a_colour_model() {
        let ink = blended_in(true);
        let screen = blended_in(false);
        assert_ne!(ink, screen);
        assert!(
            ink.contains("CMYK"),
            "the operator's word, not 'subtractive'"
        );
        assert!(
            ink.to_lowercase().contains("blend") && screen.to_lowercase().contains("blend"),
            "the line must name the operation, or the colour model has no subject"
        );
    }
}
