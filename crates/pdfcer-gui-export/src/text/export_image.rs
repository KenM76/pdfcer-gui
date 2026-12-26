//! # `text::export_image` — this crate's share of the `export_image` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-export/text/export_image.md`.

use pdfcer_gui_base::imageexport::ImageFormat;
pub use pdfcer_gui_base::text::export_image::*;

/// The heading over the format radios.
#[must_use]
pub const fn format_heading() -> &'static str {
    "Format"
}

/// What each format is FOR, in one line under its radio.
#[must_use]
pub const fn format_hint(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => {
            "Every pixel exactly as pdfcer drew it, and it can keep a clear \
             background. The safe answer for a drawing."
        }
        ImageFormat::Jpeg => {
            "Smaller files, and photographs survive it well. Line art and text \
             pick up smudges around the edges, and it cannot hold a clear \
             background at all."
        }
        ImageFormat::Jxl => {
            "Smaller than PNG with every pixel kept at quality 100, and it can \
             keep a clear background. Newer programs open it; Word, older \
             Windows viewers and many web services do not yet."
        }
        // Both vector hints name PROGRAMS rather than properties, because
        // the choice between these two is not a choice about fidelity — it is
        // a choice about which program is going to open the file, and an
        // operator who has just been told "SVG keeps lines as lines" has no
        // way to know that their copy of LibreOffice will refuse it.
        ImageFormat::Svg => {
            "Lines stay lines, so it can be scaled up without going blocky and \
             edited in a drawing program or Illustrator. Text arrives as outlines \
             rather than as words, unless you keep it as text below."
        }
        ImageFormat::Emf => {
            "Also lines rather than pixels, for the programs that will not \
             open an SVG — LibreOffice 24, Visio, CorelDRAW, and Word's Paste \
             Special. Most see-through things in the page become a picture; a \
             highlight over plain ink stays lines."
        }
    }
}

/// The heading over the resolution control.
#[must_use]
pub const fn dpi_heading() -> &'static str {
    "Resolution"
}

/// What the number means, and it means two different things.
#[must_use]
pub const fn dpi_hint(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Jxl => {
            "How large the picture is, and it is written into the file so Word \
             and its like place it at the page's real size. 300 is print \
             grade; 96 is screen grade."
        }
        ImageFormat::Svg => {
            "Lines and curves are exact at any value. This only governs the \
             parts that have to be embedded as a picture — shadings with no \
             gradient form, soft masks, and pictures the PDF already carried."
        }
        // Worded separately from SVG rather than sharing its arm, because
        // the list of things that "have to be embedded as a picture" is much
        // longer here — every gradient and everything see-through, not just
        // the awkward cases — so the same sentence would understate it by a
        // long way on exactly the pages where the number matters.
        ImageFormat::Emf => {
            "Lines and curves are exact at any value. This governs everything \
             that has to become a picture instead, which in a metafile is \
             more: every gradient, and anything see-through."
        }
    }
}

/// The pixel size this resolution will produce, before anything is written.
#[must_use]
pub fn dpi_pixels(width: u32, height: u32) -> String {
    format!("The largest page comes out {width} by {height} pixels.")
}

/// The requested resolution cannot be rendered at all.
#[must_use]
pub fn dpi_too_large(width: u32, height: u32, limit: u32) -> String {
    format!(
        "At that resolution the largest page would be {width} by {height} \
         pixels, and pdfcer cannot draw a picture with a side longer than \
         {limit}. Lower the resolution."
    )
}

/// The heading over the background controls.
#[must_use]
pub const fn background_heading() -> &'static str {
    "Background"
}

/// The keep-transparency checkbox.
#[must_use]
pub const fn keep_transparency() -> &'static str {
    "Keep transparency"
}

/// What keeping it does, for the format that can.
#[must_use]
pub const fn keep_transparency_hint() -> &'static str {
    "Anywhere the page is blank stays clear instead of becoming white, so the \
     drawing sits on whatever it is placed over."
}

/// What clearing it does.
#[must_use]
pub const fn flatten_hint() -> &'static str {
    "The page is written onto solid white, the way it looks on screen."
}

/// **The refusal, drawn beside the control that would offer the
/// impossible combination.**
#[must_use]
pub const fn jpeg_has_no_alpha() -> &'static str {
    "A JPEG cannot be transparent — the format has no way to store one, so \
     anything clear on this page would come out on a solid background. Choose \
     PNG or SVG if you need it to stay clear."
}

/// The heading over the JPEG quality control.
#[must_use]
pub const fn quality_heading() -> &'static str {
    "Quality"
}

/// What quality costs, in the terms this operator's files are in.
#[must_use]
pub const fn quality_hint(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jxl => {
            "100 keeps every pixel exactly. Lower makes a smaller file that is \
             no longer exact; 90 still looks the same to the eye."
        }
        _ => {
            "Lower makes a smaller file and smudges the edges of lines and letters. \
             Drawings need it high; 90 is a good place to stay."
        }
    }
}

/// How several pages are named, said BEFORE the save dialog opens.
#[must_use]
pub fn multi_page_naming(count: usize, example: &str) -> String {
    format!(
        "{count} files will be written, one per page, beside the name you \
         choose — {example}."
    )
}

/// A raster export succeeded.
#[must_use]
pub fn wrote_raster(path: &str, page_number: usize, width: u32, height: u32, dpi: f32) -> String {
    format!(
        "Page {page_number} written to {path} — {width} by {height} pixels, \
         and {dpi:.0} dots per inch is recorded in the file so it is placed \
         at the page's real size."
    )
}

/// An SVG export succeeded.
#[must_use]
pub fn wrote_svg(path: &str, page_number: usize, ops: usize) -> String {
    format!("Page {page_number} written to {path} — {ops} drawing operations.")
}

/// An EMF export succeeded.
#[must_use]
pub fn wrote_emf(path: &str, page_number: usize, ops: usize, rasters: usize) -> String {
    if rasters == 0 {
        format!(
            "Page {page_number} written to {path} — {ops} drawing operations, \
             all of them real lines."
        )
    } else {
        format!(
            "Page {page_number} written to {path} — {ops} drawing operations, \
             plus {rasters} part(s) that had to go in as pictures."
        )
    }
}

/// Several files were written; this replaces the per-file line.
#[must_use]
pub fn wrote_many(count: usize, first: &str, last: &str) -> String {
    format!("{count} files written, from {first} to {last}.")
}

/// The transparency the operator asked for was kept.
#[must_use]
pub const fn transparency_kept() -> &'static str {
    "The blank parts of the page are clear rather than white, so it can be \
     placed over something."
}

/// The page was written onto white because that is what was asked for.
#[must_use]
pub const fn flattened_to_white() -> &'static str {
    "The page is on solid white, as you asked."
}

/// The page was written onto the colour the operator typed, `hex` as `#rrggbb`.
#[must_use]
pub fn flattened_to(hex: &str) -> String {
    format!("The page is on solid {hex}, as you asked.")
}

/// The background-colour field's label.
#[must_use]
pub const fn background_colour_label() -> &'static str {
    "Colour:"
}

/// Under the field when what is typed is not a colour; Export waits for one.
#[must_use]
pub const fn background_colour_refused() -> &'static str {
    "That is not a colour. Type six hex digits, like #ffffff for white, or \
     pick one with the swatch."
}

/// The rendering-standard choice that leaves the operator's settings alone.
#[must_use]
pub const fn standard_own_settings() -> &'static str {
    "Your settings"
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_gui_base::imageexport::Impossible;

    /// **Asking for a transparent JPEG is refused BY NAME.**
    #[test]
    fn a_transparent_jpeg_is_refused_by_name() {
        let window = jpeg_has_no_alpha();
        assert!(window.contains("JPEG"), "it names the format: {window}");
        assert!(
            window.contains("cannot be transparent"),
            "it names the impossibility: {window}"
        );
        assert!(
            window.contains("PNG") && window.contains("SVG"),
            "it names what to do instead: {window}"
        );

        let receipt = refused(Impossible::TransparentJpeg);
        assert!(
            receipt.starts_with("Nothing was written."),
            "a refusal must say nothing happened, first: {receipt}"
        );
        assert!(
            receipt.contains("will not quietly"),
            "the refusal must say it declined to flatten, not merely that it \
             could not: {receipt}"
        );
    }

    /// **A PNG's receipt states the resolution that went INTO the file.**
    #[test]
    fn a_raster_receipt_says_the_resolution_is_in_the_file() {
        let note = wrote_raster("C:\\d\\a.png", 2, 2550, 3300, 300.0);
        assert!(note.contains("2550 by 3300"), "{note}");
        assert!(note.contains("300 dots per inch"), "{note}");
        assert!(
            note.contains("recorded in the file"),
            "the point is that it TRAVELS, not that it was chosen: {note}"
        );
        assert!(note.contains("real size"), "{note}");
    }

    /// The resolution hint says a DIFFERENT thing for SVG, because the
    /// number means a different thing.
    #[test]
    fn the_resolution_hint_is_not_the_same_sentence_for_a_vector_format() {
        let raster = dpi_hint(ImageFormat::Png);
        let vector = dpi_hint(ImageFormat::Svg);
        assert_ne!(raster, vector);
        assert!(
            raster.contains("written into the file"),
            "the raster case's whole point: {raster}"
        );
        assert!(
            vector.contains("exact at any value"),
            "the vector case must say raising it will not sharpen the lines: {vector}"
        );
        assert_eq!(dpi_hint(ImageFormat::Jpeg), raster);
        // EMF gets its OWN vector sentence rather than sharing SVG's. The
        // list of things that must become a picture is much longer in a
        // metafile — every gradient, everything see-through — so SVG's wording
        // would understate it on exactly the pages where the number matters.
        let metafile = dpi_hint(ImageFormat::Emf);
        assert_ne!(metafile, raster);
        assert_ne!(
            metafile, vector,
            "sharing SVG's arm would tell an EMF operator that only the \
             awkward cases are rasterised, which is false"
        );
        assert!(metafile.contains("exact at any value"), "{metafile}");
    }

    /// **Every format has a name, a hint and a resolution hint, and no
    /// two formats share a name.**
    #[test]
    fn every_format_is_named_and_described_in_its_own_words() {
        let mut names: Vec<&str> = Vec::new();
        for format in ImageFormat::ALL {
            let name = format_name(format);
            assert!(!name.is_empty(), "{format:?} has no name");
            assert!(
                !format_hint(format).is_empty(),
                "{format:?} has no hint under its radio"
            );
            assert!(
                !dpi_hint(format).is_empty(),
                "{format:?} has no resolution hint"
            );
            names.push(name);
        }
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            names.len(),
            count,
            "two formats share a display name; the radio group would show the \
             same label twice"
        );
        assert_eq!(count, 5, "PNG, JPEG, JPEG XL, SVG, EMF");
    }

    /// **The EMF radio spells out what the acronym means.**
    #[test]
    fn the_metafile_radio_does_not_read_as_a_bare_acronym() {
        let name = format_name(ImageFormat::Emf);
        assert!(name.contains("EMF"), "{name}");
        assert!(
            name.contains("metafile"),
            "the acronym alone teaches nothing: {name}"
        );
        // The hint names the PROGRAMS, which is the actual question being
        // answered by the choice between SVG and EMF.
        let hint = format_hint(ImageFormat::Emf);
        assert!(hint.contains("LibreOffice"), "{hint}");
        assert!(hint.contains("Paste Special"), "{hint}");
    }

    /// **The EMF receipt gives the geometry AND the picture count.**
    #[test]
    fn the_metafile_receipt_reports_what_stayed_lines_and_what_did_not() {
        let mixed = wrote_emf("C:\\d\\a.emf", 3, 400, 12);
        assert!(mixed.contains("400 drawing operations"), "{mixed}");
        assert!(
            mixed.contains("12 part(s) that had to go in as pictures"),
            "{mixed}"
        );

        let clean = wrote_emf("C:\\d\\a.emf", 3, 400, 0);
        assert!(
            clean.contains("all of them real lines"),
            "a metafile with nothing rasterised should say so rather than \
             report a zero: {clean}"
        );
        assert!(!clean.contains("pictures"), "{clean}");
    }
}
