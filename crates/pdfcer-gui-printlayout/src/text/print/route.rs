//! # `text::print::route` — the words for how pages travel to the printer

/// The switch on the Pages tab.
#[must_use]
pub const fn as_image() -> &'static str {
    "Print as image"
}

/// Hover on the switch.
#[must_use]
pub const fn as_image_hover() -> &'static str {
    "pdfcer sends text and lines to the printer as vector graphics, so they \
     print sharp at the printer's own resolution. Tick this to send each page \
     as a picture at the resolution above instead: slower and larger, for a \
     printer that draws a page wrongly."
}

/// The switch keeping gradients vector.
#[must_use]
pub const fn vector_gradients() -> &'static str {
    "Gradients as vector graphics"
}

/// Hover on it.
#[must_use]
pub const fn vector_gradients_hover() -> &'static str {
    "Send smooth colour gradients as fine vector triangles, which print sharp \
     and match the screen to within a shade. Untick it if this printer draws \
     gradients wrongly: a page with a gradient is then sent as a picture."
}

/// The switch keeping transparency vector.
#[must_use]
pub const fn vector_transparency() -> &'static str {
    "Transparency as vector graphics"
}

/// Hover on it.
#[must_use]
pub const fn vector_transparency_hover() -> &'static str {
    "Send see-through, blended and overprinted artwork as vector graphics, \
     already combined with what lies under it. Where it sits over a photo, a \
     gradient or a soft edge, that small area goes as a picture inside the \
     page. Untick it to send any page with transparency as a picture."
}

/// The switch sending text as characters.
#[must_use]
pub const fn text_as_text() -> &'static str {
    "Text as text"
}

/// Hover on it.
#[must_use]
pub const fn text_as_text_hover() -> &'static str {
    "Send text as real characters in the document's own fonts, lent to the \
     printer for this job only, so a PDF printer keeps it searchable and the \
     printer draws it at its own resolution. Text a font cannot carry goes as \
     shapes, and the receipt says how much. Untick it to send every letter as \
     a shape."
}

/// After a job whose text-as-text pages sent some text as shapes.
#[must_use]
pub fn text_outlined(runs: usize, of: usize) -> String {
    format!(
        "{runs} of {of} pieces of text were sent as shapes rather than characters: \
         their font could not be lent to the printer, or the text is drawn in a \
         way characters cannot reproduce."
    )
}

/// The switch shrinking those picture areas.
#[must_use]
pub const fn tight_patches() -> &'static str {
    "Smaller picture areas"
}

/// Hover on it.
#[must_use]
pub const fn tight_patches_hover() -> &'static str {
    "Cut those picture areas down to where a soft edge actually shows. Text \
     taken out of a picture area is drawn by the printer driver, which does \
     not smooth it, so at the resolution above it can look rougher."
}

/// After a job whose vector pages held picture areas.
#[must_use]
pub fn patched(areas: usize) -> String {
    if areas == 1 {
        "1 area that could not be drawn as vector graphics was sent as a picture \
         inside its page."
            .to_owned()
    } else {
        format!(
            "{areas} areas that could not be drawn as vector graphics were sent as \
             pictures inside their pages."
        )
    }
}

/// After a job some of whose pages hold a colour profile that could not be
/// used, with each reason the engine gave and the pages it applied to.
#[must_use]
pub fn profiles_unused(
    pages: usize,
    reasons: &pdfcer_gui_print::printspooler::ProfileReasons,
) -> String {
    let head = if pages == 1 {
        "On 1 page a colour profile could not be used, so its colours printed from the fallback colours the document names."
            .to_owned()
    } else {
        format!(
            "On {pages} pages a colour profile could not be used, so their colours printed from the fallback colours the document names."
        )
    };
    let named: Vec<String> = [
        (reasons.unreadable, "the profile is damaged"),
        (
            reasons.output_intent_unreadable,
            "the document's printing-condition profile is damaged",
        ),
        (
            reasons.no_conversion,
            "the profile cannot be converted to the printer's colours",
        ),
        (
            reasons.wrong_channels,
            "the profile has the wrong number of colour channels",
        ),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, why)| match n {
        1 => format!("{why} (1 page)"),
        _ => format!("{why} ({n} pages)"),
    })
    .collect();
    if named.is_empty() {
        head
    } else {
        format!("{head} Why: {}.", named.join("; "))
    }
}

/// Why the switch makes no difference to this job: separations.
#[must_use]
pub const fn forced_separations() -> &'static str {
    "Separations send every page as an image."
}

/// Why the switch makes no difference to this job: grey or black only.
#[must_use]
pub const fn forced_colour() -> &'static str {
    "Grey and black-only printing send every page as an image."
}

/// Why the switch makes no difference to this job: n-up or booklet.
#[must_use]
pub const fn forced_impose() -> &'static str {
    "N-up and booklet sheets are sent as images."
}

/// Why the switch makes no difference to some sheets: a poster.
#[must_use]
pub const fn forced_poster() -> &'static str {
    "Poster sheets are sent as images."
}

/// After a job some of whose pages could not go as vector graphics.
#[must_use]
pub fn fell_back(images: usize, pages: usize, reasons: &[String]) -> String {
    let why = reasons.join(", ");
    if images == pages {
        format!("Every page was sent as an image, because of {why}.")
    } else if images == 1 {
        format!("1 of {pages} pages was sent as an image, because of {why}.")
    } else {
        format!("{images} of {pages} pages were sent as images, because of {why}.")
    }
}
