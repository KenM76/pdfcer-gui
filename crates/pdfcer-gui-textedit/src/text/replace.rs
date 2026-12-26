//! # `text::replace` — this crate's share of the `replace` wording, over the shared catalog.

pub use pdfcer_gui_base::text::replace::*;

fn runs(n: usize) -> &'static str {
    if n == 1 { "runs" } else { "run" }
}

fn them(n: usize) -> &'static str {
    if n == 1 { "it" } else { "them" }
}

/// Hits left because no single line holds them.
#[must_use]
pub fn left_not_on_one_line(n: usize) -> String {
    format!(
        "Left unchanged: {n} {} that {} across two lines.",
        hits(n),
        runs(n)
    )
}

/// Hits left because they cross a change of font, size or colour.
#[must_use]
pub fn left_crosses_styles(n: usize) -> String {
    format!(
        "Left unchanged: {n} {} that {} across a change of font, size or colour. Edit {} \
         with the Edit text tool.",
        hits(n),
        runs(n),
        them(n)
    )
}

/// Hits left because the text drawing them also draws another line.
#[must_use]
pub fn left_shared_operator(n: usize) -> String {
    format!(
        "Left unchanged: {n} {} drawn by text that also draws another line. Edit {} with \
         the Edit text tool.",
        hits(n),
        them(n)
    )
}

/// Hits the engine declined to rewrite.
#[must_use]
pub fn left_refused(n: usize) -> String {
    format!(
        "Left unchanged: {n} {} in text that cannot be rewritten, often because its font \
         lacks a character of the replacement.",
        hits(n)
    )
}
