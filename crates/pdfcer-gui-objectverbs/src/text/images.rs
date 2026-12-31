//! # `text::images` — this crate's `images` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/text/images.md`.

pub use pdfcer_gui_base::text::images::*;

use pdfcer_import::image_author::ImageFit;

use pdfcer_import::image_import::ImageFormat;

/// The label on the picture's own size row.
#[must_use]
pub const fn source_size_label() -> &'static str {
    "Picture"
}

/// The picture's format and pixel dimensions.
#[must_use]
pub fn source_size(format: ImageFormat, width_px: u32, height_px: u32) -> String {
    format!("{} · {width_px} × {height_px} pixels", format_name(format))
}

/// The picture's natural size on paper, and where that number came from.
#[must_use]
pub fn natural_size(width_mm: f64, height_mm: f64, declared_dpi: Option<(f64, f64)>) -> String {
    // Whole millimetres, half away from zero, like every other length. The dpi
    // values keep `{:.0}`: a resolution is not a length, nothing converted it
    // from points, and `units` holds no opinion about how one reads.
    let width_mm = pdfcer_gui_base::units::whole(width_mm);
    let height_mm = pdfcer_gui_base::units::whole(height_mm);
    match declared_dpi {
        Some((x, y)) if (x - y).abs() < 0.5 => {
            format!("{width_mm} × {height_mm} mm at the {x:.0} dpi the file declares")
        }
        Some((x, y)) => {
            format!("{width_mm} × {height_mm} mm at the {x:.0} × {y:.0} dpi the file declares")
        }
        None => format!(
            "{width_mm} × {height_mm} mm — the file declares no resolution, so pdfcer \
             reads one pixel as one point"
        ),
    }
}

/// The page-number label.
#[must_use]
pub fn placement_page(page_number: usize) -> String {
    format!("On page {page_number}")
}

/// Why the page is stated and not chosen.
#[must_use]
pub const fn placement_page_hint() -> &'static str {
    "Page the canvas is showing. Close this, go to another page, and open it \
     again to place there."
}

/// The label on the left-edge field.
#[must_use]
pub const fn placement_x() -> &'static str {
    "From the left"
}

/// The label on the bottom-edge field.
#[must_use]
pub const fn placement_y() -> &'static str {
    "From the bottom"
}

/// The label on the width field.
#[must_use]
pub const fn placement_width() -> &'static str {
    "Width"
}

/// The label on the height field.
#[must_use]
pub const fn placement_height() -> &'static str {
    "Height"
}

/// The heading over the fit choice.
#[must_use]
pub const fn fit_heading() -> &'static str {
    "If the shapes differ"
}

/// A fit mode's name.
#[must_use]
pub const fn fit_name(fit: ImageFit) -> &'static str {
    match fit {
        ImageFit::Contain => "Keep the picture's shape",
        ImageFit::Stretch => "Fill the box exactly",
        // `ImageFit` is `#[non_exhaustive]`, so this arm is FORCED rather than
        // chosen — see `D:/dev/rag/rust/`'s finding of the same name. A third
        // mode pdfcer gains renders as the engine's own debug name rather than
        // as a blank radio nobody can pick knowingly.
        // ui-text-exempt: a fallback naming an engine variant this build has no word for
        _ => "Another way",
    }
}

/// What each fit mode costs.
#[must_use]
pub const fn fit_hint(fit: ImageFit) -> &'static str {
    match fit {
        ImageFit::Contain => {
            "The picture is centred in the box and one side may be smaller than \
             you asked for."
        }
        ImageFit::Stretch => {
            "The box is honoured exactly and the picture is distorted if its \
             shape differs. Right when the box came from a measurement."
        }
        _ => "",
    }
}

/// **What resolution this placement will be**, before it is committed.
#[must_use]
pub fn dpi_preview(effective_dpi: (f64, f64), below_screen_resolution: bool) -> String {
    let (dx, dy) = effective_dpi;
    let dpi = if (dx - dy).abs() < 0.5 {
        format!("{dx:.0} dpi")
    } else {
        format!("{dx:.0} × {dy:.0} dpi")
    };
    if below_screen_resolution {
        format!("At this size the picture is {dpi} — it will look soft in print.")
    } else {
        format!("At this size the picture is {dpi}.")
    }
}

/// Where the picture will actually land, previewed from the engine's own
/// arithmetic.
#[must_use]
pub fn placed_note(width_mm: f64, height_mm: f64) -> String {
    let width_mm = pdfcer_gui_base::units::whole(width_mm);
    let height_mm = pdfcer_gui_base::units::whole(height_mm);
    format!("It will land {width_mm} × {height_mm} mm, centred in that box.")
}

/// The commit button.
#[must_use]
pub const fn insert_button() -> &'static str {
    "Insert"
}

/// A placement that is not on the page.
#[must_use]
pub const fn off_the_page() -> &'static str {
    "That box is not on the sheet. Reduce the size, or move it back inside."
}

/// What a drawing is, on the window's Picture row; `kind` is
/// `Picture::kind`.
#[must_use]
pub fn drawing_source(kind: &str) -> String {
    format!(
        "{} drawing · placed as lines and fills, not pixels",
        kind.to_ascii_uppercase()
    )
}

/// A drawing's own size on paper.
#[must_use]
pub fn drawing_natural_size(width_mm: f64, height_mm: f64) -> String {
    let width_mm = pdfcer_gui_base::units::whole(width_mm);
    let height_mm = pdfcer_gui_base::units::whole(height_mm);
    format!("{width_mm} × {height_mm} mm at its own size")
}

/// How a drawing meets the box, in place of the raster fit choice.
#[must_use]
pub const fn drawing_fills_the_box() -> &'static str {
    "The drawing fills the box. A box of a different shape stretches it."
}

/// What the import could not carry exactly, before the drawing is placed;
/// `summary` is the engine's operator line.
#[must_use]
pub fn drawing_not_exact(summary: &str) -> String {
    format!("Not everything in the file comes across exactly — {summary}.")
}

/// What a drawing's placement did that the page does not show.
#[must_use]
pub fn drawing_disclosures(distorted: bool, notes: Option<&str>) -> Vec<String> {
    let mut out = vec!["The drawing was placed as vector artwork.".to_owned()];
    if distorted {
        out.push("The drawing was stretched to fill the box, so its shape has changed.".to_owned());
    }
    if let Some(summary) = notes {
        out.push(drawing_not_exact(summary));
    }
    out
}

/// The replacement kept its shape inside the old picture's box.
#[must_use]
pub const fn replace_letterboxed() -> &'static str {
    "The new picture kept its shape, so it does not fill the old picture's box."
}

/// Replacing changes what this placement draws and leaves the old image data
/// in the file: other placements keep drawing it, and an incremental save
/// keeps its bytes.
#[must_use]
pub const fn replace_old_data_kept() -> &'static str {
    "The old picture is no longer drawn here, but its data can remain in the file. Redact \
     removes content from a file."
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The preview and the after-the-fact disclosure say the same number the
    /// same way.
    #[test]
    fn the_preview_and_the_outcome_state_the_resolution_alike() {
        let preview = dpi_preview((150.0, 150.0), false);
        let outcome = placement_disclosures((150.0, 150.0), false, false, false, None, 0, 0);
        assert!(preview.contains("150 dpi"), "{preview}");
        assert!(outcome[0].contains("150 dpi"), "{outcome:?}");

        let soft_preview = dpi_preview((30.0, 30.0), true);
        let soft_outcome = placement_disclosures((30.0, 30.0), true, false, false, None, 0, 0);
        assert!(soft_preview.contains("soft in print"), "{soft_preview}");
        assert!(
            soft_outcome[0].contains("soft in print"),
            "{soft_outcome:?}"
        );
    }

    /// An unresolved resolution is stated as an assumption, not as a fact
    /// about the file.
    #[test]
    fn an_assumed_resolution_says_it_was_assumed() {
        let declared = natural_size(100.0, 50.0, Some((300.0, 300.0)));
        assert!(declared.contains("the file declares"), "{declared}");

        let assumed = natural_size(100.0, 50.0, None);
        assert!(assumed.contains("declares no resolution"), "{assumed}");
        assert!(
            assumed.contains("one pixel as one point"),
            "and says what pdfcer did instead: {assumed}"
        );
    }
}
