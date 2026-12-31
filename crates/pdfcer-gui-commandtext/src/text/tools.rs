//! The Tools tab's command copy.

use super::CommandText;

// ===========================================================================
// TOOLS TAB
// ===========================================================================

/// `tools.merge_files`
#[must_use]
pub const fn tools_merge_files() -> CommandText {
    CommandText::new(
        "Merge files…",
        "Combine several PDFs into one new file. This document is not changed — to add pages \
         to it instead, use Pages > Merge into this document.",
    )
}

/// `tools.bates_files`
#[must_use]
pub const fn tools_bates_files() -> CommandText {
    CommandText::new(
        "Bates number files…",
        "Number every page of several PDFs in order, carrying the count from file to file, and write each as a numbered copy. The originals are not changed.",
    )
}

/// `tools.batch_print`
#[must_use]
pub const fn tools_batch_print() -> CommandText {
    CommandText::new(
        "Batch print…",
        "Print several PDFs, one after another, with one print setup. The files are not changed.",
    )
}

/// `tools.split_files`
#[must_use]
pub const fn tools_split_files() -> CommandText {
    CommandText::new(
        "Split files…",
        "Split one or more PDFs into separate files. The originals are not changed.",
    )
}

/// `tools.font_folders`
#[must_use]
pub const fn tools_font_folders() -> CommandText {
    CommandText::new(
        "Font folders…",
        "Point pdfcer at folders of your own font files (.ttf/.otf) so it can draw a document's \
         missing text with the real typeface instead of a bundled substitute. This changes how \
         missing fonts look, not where text sits on the page.",
    )
}

/// `tools.embed_fonts`
#[must_use]
pub const fn tools_embed_fonts() -> CommandText {
    CommandText::new(
        "Embed fonts",
        "Copy the font programs this document relies on into the file itself, so it draws the \
         same on a machine that does not have them.",
    )
}

/// `tools.unembed_fonts`
#[must_use]
pub const fn tools_unembed_fonts() -> CommandText {
    CommandText::new(
        "Unembed fonts",
        "Remove embedded font programs from the file. The document gets smaller and starts \
         depending on the reader having those fonts.",
    )
}

/// `tools.render_diagnostics`
#[must_use]
pub const fn tools_render_diagnostics() -> CommandText {
    CommandText::new(
        "Render diagnostics",
        "Show what the renderer did with the last page — how long it took, at what raster \
         size, and anything it could not draw.",
    )
}

/// `tools.compare`
#[must_use]
pub const fn tools_compare() -> CommandText {
    CommandText::new(
        "Compare documents…",
        "Compare this document with an older version of it: list what changed and \
         mark the changes as comments.",
    )
}

/// `tools.ink_picker`
#[must_use]
pub const fn tools_ink_picker() -> CommandText {
    CommandText::new(
        "Ink picker",
        "Click a point on the page to read the cyan, magenta, yellow, black and spot ink a \
         press would put there.",
    )
}
