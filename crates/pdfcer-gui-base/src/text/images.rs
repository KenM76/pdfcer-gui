//! # `text::images` — the words the Insert-image window shows
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/images.md`.

use pdfcer_import::image_import::{ImageFormat, RecompressReason};

/// The raster formats this build reads, as a sentence's list: JPEG XL only
/// when the `jxl` feature brought the engine's decoder in.
#[must_use]
pub const fn raster_formats() -> &'static str {
    if cfg!(feature = "jxl") {
        "PNG, JPEG, BMP, GIF, TIFF or JPEG XL"
    } else {
        "PNG, JPEG, BMP, GIF or TIFF"
    }
}

/// The window's title.
#[must_use]
pub const fn window_title() -> &'static str {
    "Insert image"
}

/// The paragraph under the title.
#[must_use]
pub const fn intro() -> &'static str {
    "The picture is added to the page as content — not as a comment — so it \
     prints and it is part of the drawing. Undo removes it."
}

/// The label on the source-file row.
#[must_use]
pub const fn source_label() -> &'static str {
    "File"
}

/// A raster format's name — **the engine's own**, never a local table.
#[must_use]
pub const fn format_name(format: ImageFormat) -> &'static str {
    format.name()
}

/// The heading over the placement controls.
#[must_use]
pub const fn placement_heading() -> &'static str {
    "Where it goes"
}

/// The cancel button.
#[must_use]
pub const fn cancel_button() -> &'static str {
    "Cancel"
}

/// A box with no area.
#[must_use]
pub const fn no_area() -> &'static str {
    "Give the box a width and a height."
}

/// **Why pdfcer re-encoded the picture instead of storing the file's bytes.**
#[must_use]
pub const fn recompress_reason(reason: RecompressReason) -> &'static str {
    match reason {
        RecompressReason::AlphaSplit => {
            "the picture carries transparency, which PDF stores as a separate \
             mask"
        }
        RecompressReason::NoCompressedSource => {
            "the file was not compressed, so pdfcer compressed it"
        }
        RecompressReason::SourceCodecNotReusable => {
            "the file was compressed in a way PDF cannot carry unchanged. The \
             pixels are exactly the file's"
        }
        RecompressReason::LosslessRequested => {
            "you asked for lossless storage and the file was in a lossy format"
        }
        RecompressReason::JpegRequested => "you asked for JPEG storage",
        // ui-text-exempt: forced by `#[non_exhaustive]`; says what happened without inventing why
        _ => "PDF could not carry the file's own bytes unchanged",
    }
}

/// The file could not be read as an image, in the engine's own words.
#[must_use]
pub fn import_failed(detail: &str) -> String {
    format!("That file was not inserted. {detail}")
}

// ---------------------------------------------------------------------------
// After the fact — what the placement did that the operator cannot see
// ---------------------------------------------------------------------------

/// **The disclosures image placement owes**, assembled into the sentences the
/// status bar shows.
#[must_use]
pub fn placement_disclosures(
    effective_dpi: (f64, f64),
    below_screen_resolution: bool,
    letterboxed: bool,
    aspect_distorted: bool,
    recompressed: Option<RecompressReason>,
    source_bytes: usize,
    stored_bytes: usize,
) -> Vec<String> {
    let mut out = Vec::new();

    let (dx, dy) = effective_dpi;
    let dpi = if (dx - dy).abs() < 0.5 {
        format!("{dx:.0} dpi")
    } else {
        format!("{dx:.0} × {dy:.0} dpi")
    };
    if below_screen_resolution {
        out.push(format!(
            "At this size the picture is {dpi} — below one pixel per point, so \
             it will look soft in print. It looks fine on screen either way."
        ));
    } else {
        out.push(format!("At this size the picture is {dpi}."));
    }

    if aspect_distorted {
        out.push(
            "The picture was stretched to fill the box, so its shape has \
             changed."
                .to_owned(),
        );
    } else if letterboxed {
        out.push(
            "The picture kept its shape, so it does not fill the box you gave \
             it."
            .to_owned(),
        );
    }

    if let Some(reason) = recompressed {
        out.push(format!(
            "pdfcer re-encoded the picture rather than storing the file's own \
             bytes — {}. {}",
            recompress_reason(reason),
            byte_change(source_bytes, stored_bytes)
        ));
    }
    out
}

/// What decoding a GIF, TIFF or BMP left out, reinterpreted or repaired, one
/// sentence each.
#[must_use]
pub fn source_decoding_notes(
    d: &pdfcer_import::image_author::ImageAuthorDisclosures,
) -> Vec<String> {
    let mut out = Vec::new();
    if d.gif_frames_ignored > 0 {
        out.push(format!(
            "The GIF is animated; only its first frame was placed, and {} {} left out.",
            d.gif_frames_ignored,
            if d.gif_frames_ignored == 1 {
                "frame was"
            } else {
                "frames were"
            }
        ));
    }
    if d.tiff_pages_ignored > 0 {
        out.push(format!(
            "The TIFF has {} more {}; only the first was placed.",
            d.tiff_pages_ignored,
            if d.tiff_pages_ignored == 1 {
                "page"
            } else {
                "pages"
            }
        ));
    }
    if d.tiff_extra_samples_dropped > 0 {
        out.push(format!(
            "The TIFF carried {} extra {} with no stated meaning; {} left out rather than read as transparency.",
            d.tiff_extra_samples_dropped,
            if d.tiff_extra_samples_dropped == 1 { "channel" } else { "channels" },
            if d.tiff_extra_samples_dropped == 1 { "it was" } else { "they were" }
        ));
    }
    if d.tiff_associated_alpha_unpremultiplied {
        out.push(
            "The TIFF's transparency was converted for PDF; the faintest edges may differ slightly."
                .to_owned(),
        );
    }
    if d.tiff_white_is_zero_inverted {
        out.push(
            "The TIFF stores white as zero, so its tones were flipped to print as it looks."
                .to_owned(),
        );
    }
    if d.tiff_palette_assumed_8bit {
        out.push(
            "The TIFF's colour table was read as 8-bit because every value fits; if its colours look wrong, that guess is why."
                .to_owned(),
        );
    }
    if let Some((declared, used)) = d.bmp_pixel_offset_repaired {
        out.push(format!(
            "The BMP said its pixels start at byte {declared}, which overlaps its header or colour table, so pdfcer read them from byte {used}, where those end."
        ));
    }
    out
}

/// How the stored size compares with the source file's.
#[must_use]
fn byte_change(source: usize, stored: usize) -> String {
    let from = crate::text::panels::byte_size(source);
    let to = crate::text::panels::byte_size(stored);
    if stored > source {
        format!("{from} in the file became {to} in the document.")
    } else {
        format!("{from} in the file became {to} in the document — smaller.")
    }
}

// ---------------------------------------------------------------------------
// Drawings — an SVG or EMF placed as vector artwork
// ---------------------------------------------------------------------------

/// Format ▸ Replace image refused a drawing: the engine replaces an image with
/// an image, and an SVG or EMF is placed as vector content instead.
#[must_use]
pub fn replace_needs_raster(kind: &str) -> String {
    format!(
        "A {} drawing cannot replace an image. Choose a {} file.",
        kind.to_uppercase(),
        raster_formats()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A soft placement says so, and a fine one still states the number.
    #[test]
    fn the_resolution_is_always_stated_and_a_soft_one_says_why_it_matters() {
        let soft = placement_disclosures((30.0, 30.0), true, false, false, None, 0, 0);
        assert!(soft[0].contains("30 dpi"), "{soft:?}");
        assert!(soft[0].contains("soft in print"), "{soft:?}");

        let fine = placement_disclosures((300.0, 300.0), false, false, false, None, 0, 0);
        assert!(fine[0].contains("300 dpi"), "{fine:?}");
        assert!(!fine[0].contains("soft"), "{fine:?}");
    }

    /// Distortion and letterboxing are different sentences, and never both.
    #[test]
    fn a_placement_is_letterboxed_or_distorted_and_not_both() {
        let boxed = placement_disclosures((72.0, 72.0), false, true, false, None, 0, 0);
        assert!(
            boxed.iter().any(|s| s.contains("kept its shape")),
            "{boxed:?}"
        );

        let squashed = placement_disclosures((72.0, 72.0), false, false, true, None, 0, 0);
        assert!(
            squashed.iter().any(|s| s.contains("stretched")),
            "{squashed:?}"
        );
        assert!(
            !squashed.iter().any(|s| s.contains("kept its shape")),
            "{squashed:?}"
        );
    }

    /// A clean placement says one thing.
    #[test]
    fn nothing_worth_saying_produces_exactly_one_sentence() {
        let clean = placement_disclosures((150.0, 150.0), false, false, false, None, 0, 0);
        assert_eq!(clean.len(), 1, "{clean:?}");
    }

    /// A re-encode names the reason and both byte counts.
    #[test]
    fn a_recompression_names_its_reason_and_both_sizes() {
        let note = placement_disclosures(
            (150.0, 150.0),
            false,
            false,
            false,
            Some(RecompressReason::AlphaSplit),
            1024,
            4096,
        );
        let last = note.last().expect("a recompression note");
        assert!(last.contains("transparency"), "{last}");
        assert!(last.contains("1.0 KB"), "{last}");
        assert!(last.contains("4.0 KB"), "{last}");
    }

    /// Every known re-encode reason has its own sentence, and none reaches
    /// the forced fallback.
    #[test]
    fn every_known_recompression_reason_has_its_own_words() {
        let all = [
            RecompressReason::AlphaSplit,
            RecompressReason::NoCompressedSource,
            RecompressReason::SourceCodecNotReusable,
            RecompressReason::LosslessRequested,
            RecompressReason::JpegRequested,
        ];
        let fallback = recompress_reason_fallback();
        let mut seen = std::collections::BTreeSet::new();
        for reason in all {
            let text = recompress_reason(reason);
            assert_ne!(text, fallback, "{reason:?} fell through to the fallback");
            assert!(
                seen.insert(text),
                "{reason:?} shares its wording with another"
            );
        }
    }

    /// The fallback, reachable only through a variant this build does not know.
    fn recompress_reason_fallback() -> &'static str {
        // Constructed by exclusion: the fallback is what the match returns for
        // a variant not listed, and there is no way to name one. Compared
        // against the arm's own text instead.
        "PDF could not carry the file's own bytes unchanged"
    }
}
