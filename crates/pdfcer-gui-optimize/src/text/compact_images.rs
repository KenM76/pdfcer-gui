//! # `text::compact_images` — this crate's share of the `compact_images` wording, over the shared catalog.

pub use pdfcer_gui_base::text::compact_images::*;

/// The resolution row's label.
#[must_use]
pub const fn resolution_label() -> &'static str {
    "Resolution"
}

/// Hover on the resolution row.
#[must_use]
pub const fn resolution_tooltip() -> &'static str {
    "Pictures sharper than this, at the largest size they are drawn on any page, are \
     scaled down to it. Pictures already at or below it are left their size."
}

/// The format row's label.
#[must_use]
pub const fn format_label() -> &'static str {
    "Store as"
}

/// Hover on a choice, saying what it is for.
#[must_use]
pub const fn format_tooltip(word: FormatWord) -> &'static str {
    match word {
        FormatWord::Keep => "Each picture stays in the kind of storage it has now.",
        FormatWord::Lossless => "Exact; the usual choice when nothing may change.",
        FormatWord::Smallest => {
            "Exact. Each picture is stored every exact way that suits it (Lossless, run \
             length, and for black-and-white pictures CCITT Group 4 and JBIG2), and the \
             smallest is kept. A JPEG picture stays JPEG, and nothing raises the PDF \
             version."
        }
        FormatWord::Jpeg => "Much smaller for photographs; detail around edges is lost.",
        FormatWord::Lzw => {
            "Exact, usually larger than Lossless; for programs that expect LZW. A PDF/A \
             document's pictures are left as they are, since PDF/A forbids it."
        }
        FormatWord::RunLength => "Exact; small only for pictures with large areas of one colour.",
        FormatWord::Ccitt => {
            "Exact, and the smallest storage for black-and-white pictures such as \
             scanned drawings. Other pictures are left as they are; choose Black and white \
             under Colours to convert them first."
        }
        FormatWord::Jbig2 => {
            "Exact, and often smaller than CCITT Group 4 for black-and-white scans. Other \
             pictures are left as they are. A document older than PDF 1.4 is raised to \
             1.4, which JBIG2 needs, and the report says so."
        }
    }
}

/// Hover on a choice the colour setting rules out.
#[must_use]
pub const fn format_ruled_out(word: FormatWord) -> &'static str {
    match word {
        FormatWord::Ccitt | FormatWord::Jbig2 => {
            "This stores black-and-white pictures only. Choose Black and white or Keep \
             their colours to use it."
        }
        _ => {
            "JPEG cannot store black-and-white or reduced-colour pictures. Choose another \
             colour setting to use JPEG."
        }
    }
}

/// Hover on JPEG among the black-and-white settings.
#[must_use]
pub const fn format_one_bit_ruled_out() -> &'static str {
    "JPEG cannot store black-and-white pictures; they would be left as they are."
}

/// Hover on the quality row.
#[must_use]
pub const fn quality_tooltip() -> &'static str {
    "Lower quality makes a smaller file and shows more blur and blockiness around edges and \
     text in the pictures."
}

/// Hover on a colour choice the chosen storage rules out.
#[must_use]
pub const fn colour_ruled_out(word: FormatWord) -> &'static str {
    match word {
        FormatWord::Ccitt | FormatWord::Jbig2 => {
            "The chosen storage keeps black-and-white pictures only. Choose another \
             storage to use this."
        }
        _ => "JPEG cannot store this. Choose Lossless or Keep how each is stored to use it.",
    }
}

/// The palette-size row's label.
#[must_use]
pub const fn colors_label() -> &'static str {
    "At most"
}

/// The full-size line said when the copy's pictures lose detail.
#[must_use]
pub const fn lossy_line() -> &'static str {
    "The pictures in the copy will look different from the original: they lose detail that \
     cannot be got back. Your open document and its file are not changed."
}

/// The closeness row's label.
#[must_use]
pub const fn target_label() -> &'static str {
    "Match the original"
}

/// Hover on the closeness row.
#[must_use]
pub const fn target_tooltip() -> &'static str {
    "Stores each picture at the lowest JPEG quality that still looks this close to the \
     original, measured by structural similarity (SSIM), and never above the JPEG quality \
     chosen above. Busy photographs keep more quality and plain ones shrink further. \
     Each picture is encoded several times to find its quality, so this takes longer."
}

/// Report lines for pictures stored as CCITT Group 4, JBIG2, LZW and run length.
#[must_use]
pub fn stored_exact(counts: [usize; 4]) -> Vec<String> {
    ["CCITT Group 4", "JBIG2", "LZW", "run length"]
        .into_iter()
        .zip(counts)
        .filter(|(_, n)| *n > 0)
        .map(|(name, n)| format!("{n} picture(s) were stored as {name}."))
        .collect()
}

/// Format ▸ Make pictures smaller: the window's title.
#[must_use]
pub const fn shrink_title() -> &'static str {
    "Make pictures smaller"
}

/// The window's opening line, naming how many pictures it changes.
#[must_use]
pub fn shrink_intro(pictures: usize) -> String {
    if pictures == 1 {
        "Change the selected picture:".to_owned()
    } else {
        format!("Change the {pictures} selected pictures:")
    }
}

/// Said before Apply: a picture is one stored object, however often drawn.
#[must_use]
pub const fn shrink_everywhere() -> &'static str {
    "A picture drawn in more than one place changes everywhere it is drawn. Undo puts it back."
}

/// The button that applies.
#[must_use]
pub const fn shrink_button() -> &'static str {
    "Apply"
}

/// The button that closes without changing anything.
#[must_use]
pub const fn shrink_cancel() -> &'static str {
    "Cancel"
}
