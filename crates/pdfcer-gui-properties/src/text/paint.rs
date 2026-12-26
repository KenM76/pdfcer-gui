//! # `text::paint` — this crate's `paint` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-properties/text/paint.md`.

pub use pdfcer_gui_base::text::paint::*;

/// The stroke channel.
#[must_use]
pub fn stroke_label() -> String {
    "Line".to_owned()
}

/// **Named inks inside a selection that will still be recoloured** — drawn
/// above a live swatch, never instead of one.
#[must_use]
pub fn mixed_named_inks(inks: &[Option<String>], total: usize) -> String {
    const SHOWN: usize = 3;
    let named: Vec<&str> = inks
        .iter()
        .filter_map(|i| i.as_deref())
        .take(SHOWN)
        .collect();
    let count = inks.len();
    if named.is_empty() {
        return format!(
            "{count} of these {total} are painted in a colour space pdfcer does not convert, and will be left exactly as they are."
        );
    }
    let list = named.join(", ");
    let more = inks
        .iter()
        .filter(|i| i.is_some())
        .count()
        .saturating_sub(named.len());
    if more == 0 {
        format!(
            "{count} of these {total} are painted in named inks ({list}) and will be left exactly as they are — pdfcer will not overwrite an ink with a screen colour, because that would look right here and change what prints."
        )
    } else {
        format!(
            "{count} of these {total} are painted in named inks ({list} and {more} more) and will be left exactly as they are — pdfcer will not overwrite an ink with a screen colour, because that would look right here and change what prints."
        )
    }
}

/// Drawn where a swatch cannot go because **every** member of the selection
/// carries an ink pdfcer will not overwrite.
#[must_use]
pub fn undecoded_across(ink: Option<String>, total: usize) -> String {
    if total <= 1 {
        return undecoded(ink);
    }
    match ink {
        Some(name) => format!(
            "All {total} are painted in named inks ({name} among them). pdfcer will not overwrite an ink with a screen colour, because that would look right here and change what prints."
        ),
        None => format!(
            "All {total} are set in colour spaces pdfcer does not convert, so they are left exactly as they are."
        ),
    }
}
