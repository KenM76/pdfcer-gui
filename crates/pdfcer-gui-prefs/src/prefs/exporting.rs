//! # `prefs::exporting` — what the three export windows remember
//!
//! Operator request **O196**, 2026-09-13: *"the export windows forget every
//! setting."* Three windows, one complaint, and it is the same complaint
//! **O166** made about the Print window three days earlier — so this module is
//! deliberately a port of [`super::printing`] rather than a fresh design, down
//! to the shape of its token functions and the position of its `remember` call.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-prefs/prefs/exporting.md`.

use pdfcer_core::export::dxf::{DxfText, DxfUnits, DxfVersion};

use crate::exportoptions::{ImageFormat, PageScope};
use crate::exportoptions::{LineEndings, PageSeparator, TextOrder};
use crate::tableexport::{NumberReading, SheetGrouping, TableFormat};
use pdfcer_render::export::Rgb;

use super::printing::KeyOutcome;

// ---------------------------------------------------------------------------
// Bounds — the controls' own, deliberately
// ---------------------------------------------------------------------------

/// The lowest resolution the Export-image window's own `DragValue` accepts.
pub const MIN_EXPORT_DPI: f32 = 1.0;
/// The highest resolution the Export-image window's own `DragValue` accepts.
///
/// Generous on purpose: the real ceiling is the **pixel count**, which depends
/// on the page size and is disclosed in the window rather than enforced here.
pub const MAX_EXPORT_DPI: f32 = 4800.0;
/// The lowest JPEG quality the Export-image window's own `DragValue` accepts.
pub const MIN_JPEG_QUALITY: u8 = 1;
/// The highest JPEG quality the Export-image window's own `DragValue` accepts.
pub const MAX_JPEG_QUALITY: u8 = 100;

// ---------------------------------------------------------------------------
// The three groups
// ---------------------------------------------------------------------------

/// What the **Export image** window opens with.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportImagePrefs {
    /// Which of the four writers the export goes through.
    ///
    /// The single most valuable thing in this module. An operator whose
    /// colleague's LibreOffice cannot read an SVG exports EMF **every time**,
    /// and before O196 re-picked it every time.
    pub format: ImageFormat,
    /// This page, or all of them — as a policy.
    ///
    /// [`PageScope::Typed`] is reduced to [`PageScope::CurrentPage`] on the way
    /// out; see the module header.
    pub scope: PageScope,
    /// Dots per inch for the raster formats.
    ///
    /// Clamped to [`MIN_EXPORT_DPI`]..=[`MAX_EXPORT_DPI`] on read, never
    /// refused: see [`parse_key`].
    pub dpi: f32,
    /// Whether the background is left transparent where the format supports it.
    pub transparent: bool,
    /// JPEG quality.
    ///
    /// Remembered even though the control is only drawn for JPEG. The window
    /// already carries the value across a format switch for the same reason: a
    /// setting that survives being hidden is one the operator does not have to
    /// re-find when they come back to the format it belongs to.
    pub quality: u8,
    /// SVG and EMF: keep text as text instead of outlines. Off by default,
    /// because outlines look the same in every program.
    pub keep_text: bool,
    /// The colour a page that is not kept transparent is flattened onto.
    pub background: Rgb,
}

impl Default for ExportImagePrefs {
    /// Exactly what `ExportImageDialog::open` hard-coded before this existed.
    fn default() -> Self {
        Self {
            format: ImageFormat::Png,
            scope: PageScope::CurrentPage,
            // 300, print grade. The same default the engine's `SvgOptions`
            // takes and for the reason it states: *an embedded raster cannot
            // be re-sampled later*. A screen-grade default would make the
            // common case — a drawing going into a document that
            // will be printed — the case the operator has to
            // remember to fix.
            dpi: 300.0,
            // Transparency ON, and that is the operator's own
            // instruction rather than a taste: *there had better be full
            // support (including transparency where supported!)*. A default
            // of white would make the feature he asked for the one he has to
            // find.
            transparent: true,
            // `JpegOptions::default()`'s own 90, and the engine states why:
            // it is where `jpeg-encoder` stops subsampling chroma, which for
            // line art and text is the difference between crisp and smeared
            // colour edges. Mirrored rather than read because `JpegOptions`
            // is `#[non_exhaustive]` and this is a `u8` in a window, not an
            // options struct.
            quality: 90,
            keep_text: false,
            background: Rgb::WHITE,
        }
    }
}

/// What the **Export tables** window opens with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportTablePrefs {
    /// Which pages, as a policy; a typed range is never remembered.
    pub scope: PageScope,
    /// CSV, Excel or OpenDocument.
    pub format: TableFormat,
    /// Which tables share a workbook sheet.
    pub sheets: SheetGrouping,
    /// How a workbook reads a cell as a number.
    pub numbers: NumberReading,
}

impl Default for ExportTablePrefs {
    fn default() -> Self {
        Self {
            scope: PageScope::AllPages,
            format: TableFormat::Csv,
            sheets: SheetGrouping::default(),
            numbers: NumberReading::default(),
        }
    }
}

/// What the **Export text** window opens with.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportTextPrefs {
    /// This page, or all of them — as a policy. See the module header on why
    /// this is a separate key from the image window's.
    pub scope: PageScope,
    /// Form feed, or a visible line naming the page that follows.
    pub separator: PageSeparator,
    /// As drawn, or in inferred reading order.
    pub order: TextOrder,
    /// The engine's own line breaks, or `\r\n` for a Windows tool.
    pub line_endings: LineEndings,
    /// Whether a UTF-8 byte-order mark is written.
    pub byte_order_mark: bool,
}

impl Default for ExportTextPrefs {
    /// Exactly what `ExportTextDialog::open` hard-coded before this existed.
    fn default() -> Self {
        Self {
            // `AllPages`, where the image window defaults to `CurrentPage`.
            // The divergence is argued in `pdfcer-gui-export`'s
            // `dialogs/export_text.rs` and is the reason these are two keys
            // and not one.
            scope: PageScope::AllPages,
            separator: PageSeparator::FormFeed,
            order: TextOrder::AsDrawn,
            line_endings: LineEndings::AsExtracted,
            byte_order_mark: false,
        }
    }
}

/// What the **Export to DXF** window opens with.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportDxfPrefs {
    /// Inches or millimetres — the operator's habit.
    ///
    /// ⚠ **Overruled by a calibrated ce dimension group on the page.** See the
    /// module header's ordering rule; getting it backwards is wrong by 25.4×
    /// and silent.
    pub units: DxfUnits,
    /// Whether curves are written as true DXF arcs where they fit one.
    pub fit_arcs: bool,
    /// Whether text is written as entities or omitted.
    pub text: DxfText,
    /// The DXF version written — what the operator's CAD program reads.
    pub version: DxfVersion,
}

impl Default for ExportDxfPrefs {
    /// Exactly what `DxfOptions::default()` gave `ExportDxfDialog::open`
    /// before this existed — read off the engine at pin `5e17017` and written
    /// here as literals rather than delegated to `DxfOptions::default()`.
    fn default() -> Self {
        Self {
            units: DxfUnits::Inches,
            fit_arcs: true,
            text: DxfText::Entities,
            version: DxfVersion::R2000,
        }
    }
}

// ---------------------------------------------------------------------------
// Token functions — value <-> file token, one pair per enum
// ---------------------------------------------------------------------------

/// The file token for an image format.
#[must_use]
pub const fn image_format_key(value: ImageFormat) -> &'static str {
    match value {
        // ui-text-exempt: file VALUES, written into preferences.txt and parsed
        // back out of it. Never displayed — the display name of a format is
        // `pdfcer_gui_export::text::export_image::format_name`.
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpeg",
        ImageFormat::Svg => "svg",
        ImageFormat::Emf => "emf",
        ImageFormat::Jxl => "jxl",
    }
}

/// An image format from its file token, or `None` if the token is not one of
/// ours.
#[must_use]
pub fn image_format_from_key(token: &str) -> Option<ImageFormat> {
    match token.trim() {
        "png" => Some(ImageFormat::Png),
        "jpeg" => Some(ImageFormat::Jpeg),
        "svg" => Some(ImageFormat::Svg),
        "emf" => Some(ImageFormat::Emf),
        "jxl" if ImageFormat::Jxl.is_offered() => Some(ImageFormat::Jxl),
        _ => None,
    }
}

/// The file token for a table format.
#[must_use]
pub const fn table_format_key(value: TableFormat) -> &'static str {
    value.extension()
}

/// A table format from its file token, or `None` if the token is not one of
/// ours.
#[must_use]
pub fn table_format_from_key(token: &str) -> Option<TableFormat> {
    let token = token.trim();
    TableFormat::ALL
        .into_iter()
        .find(|f| f.extension() == token)
}

/// The file token for a page scope.
#[must_use]
pub const fn page_scope_key(value: PageScope) -> Option<&'static str> {
    match value {
        // ui-text-exempt: file VALUES, as above.
        PageScope::CurrentPage => Some("current"),
        PageScope::AllPages => Some("all"),
        PageScope::Typed => None,
    }
}

/// The file token for a page scope, with the window's own fallback for
/// [`PageScope::Typed`].
#[must_use]
pub fn page_scope_key_or(value: PageScope, fallback: PageScope) -> &'static str {
    page_scope_key(value).unwrap_or_else(|| {
        // ui-text-exempt: a panic message, never operator copy. An
        // `expect` string reaches a crash report, not a window, and this
        // one sits on a branch no caller can reach -- see the `# Panics`
        // note above, which names the contract that would have to be
        // broken first. Putting it in the catalog would offer a
        // translator a sentence no operator can ever be shown.
        page_scope_key(fallback).expect("the fallback scope must have a token of its own")
    })
}

/// A page scope from its file token, or `None` if the token is not one of ours.
#[must_use]
pub fn page_scope_from_key(token: &str) -> Option<PageScope> {
    match token.trim() {
        "current" => Some(PageScope::CurrentPage),
        "all" => Some(PageScope::AllPages),
        _ => None,
    }
}

/// The file token for a page separator.
#[must_use]
pub const fn separator_key(value: PageSeparator) -> &'static str {
    match value {
        // ui-text-exempt: file VALUES, as above.
        PageSeparator::FormFeed => "form-feed",
        PageSeparator::Marker => "marker",
    }
}

/// A page separator from its file token, or `None`.
#[must_use]
pub fn separator_from_key(token: &str) -> Option<PageSeparator> {
    match token.trim() {
        "form-feed" => Some(PageSeparator::FormFeed),
        "marker" => Some(PageSeparator::Marker),
        _ => None,
    }
}

/// The file token for a text order.
#[must_use]
pub const fn text_order_key(value: TextOrder) -> &'static str {
    match value {
        // ui-text-exempt: file VALUES, as above.
        TextOrder::AsDrawn => "as-drawn",
        TextOrder::Reading => "reading",
    }
}

/// A text order from its file token, or `None`.
#[must_use]
pub fn text_order_from_key(token: &str) -> Option<TextOrder> {
    match token.trim() {
        "as-drawn" => Some(TextOrder::AsDrawn),
        "reading" => Some(TextOrder::Reading),
        _ => None,
    }
}

/// The file token for a line-ending choice.
#[must_use]
pub const fn line_endings_key(value: LineEndings) -> &'static str {
    match value {
        // ui-text-exempt: file VALUES, as above.
        LineEndings::AsExtracted => "as-extracted",
        LineEndings::Windows => "windows",
    }
}

/// A line-ending choice from its file token, or `None`.
#[must_use]
pub fn line_endings_from_key(token: &str) -> Option<LineEndings> {
    match token.trim() {
        "as-extracted" => Some(LineEndings::AsExtracted),
        "windows" => Some(LineEndings::Windows),
        _ => None,
    }
}

/// The file token for DXF output units.
#[must_use]
pub const fn dxf_units_key(value: DxfUnits) -> &'static str {
    match value {
        // ui-text-exempt: file VALUES, as above.
        DxfUnits::Inches => "inches",
        DxfUnits::Millimetres => "millimetres",
    }
}

/// DXF output units from a file token, or `None`.
#[must_use]
pub fn dxf_units_from_key(token: &str) -> Option<DxfUnits> {
    match token.trim() {
        "inches" => Some(DxfUnits::Inches),
        "millimetres" | "millimeters" | "mm" => Some(DxfUnits::Millimetres),
        _ => None,
    }
}

/// The file token for whether DXF text is written.
#[must_use]
pub const fn dxf_text_key(value: DxfText) -> &'static str {
    match value {
        // ui-text-exempt: file VALUES, as above.
        DxfText::Entities => "entities",
        DxfText::Omit => "omit",
    }
}

/// The file token for a DXF version, or `None` for a version added upstream
/// that this shell does not offer: the window cannot select one, so the writer
/// never meets it.
#[must_use]
pub const fn dxf_version_key(value: DxfVersion) -> Option<&'static str> {
    match value {
        // ui-text-exempt: file VALUES, as above.
        DxfVersion::R12 => Some("r12"),
        DxfVersion::R2000 => Some("r2000"),
        DxfVersion::R2004 => Some("r2004"),
        _ => None,
    }
}

/// A DXF version from a file token, or `None`.
#[must_use]
pub fn dxf_version_from_key(token: &str) -> Option<DxfVersion> {
    match token.trim() {
        "r12" => Some(DxfVersion::R12),
        "r2000" => Some(DxfVersion::R2000),
        "r2004" => Some(DxfVersion::R2004),
        _ => None,
    }
}

/// Whether DXF text is written, from a file token, or `None`.
#[must_use]
pub fn dxf_text_from_key(token: &str) -> Option<DxfText> {
    match token.trim() {
        "entities" => Some(DxfText::Entities),
        "omit" => Some(DxfText::Omit),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The file format for this group — the parser and the writer, together
// ---------------------------------------------------------------------------

/// Every field of all three groups, in one place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExportPrefs {
    /// The Export-image window's group.
    pub image: ExportImagePrefs,
    /// The Export-text window's group.
    pub text: ExportTextPrefs,
    /// The Export-to-DXF window's group.
    pub dxf: ExportDxfPrefs,
    /// The Export-tables window's group.
    pub tables: ExportTablePrefs,
}

/// Read one `key = value` line into [`ExportPrefs`], if it belongs to this
/// group.
pub(super) fn parse_key(prefs: &mut ExportPrefs, key: &str, value: &str) -> KeyOutcome {
    /// Store a parsed value, or report the line — the shape every arm below
    /// shares, written once so twelve arms cannot drift from each other.
    macro_rules! store {
        ($parsed:expr, $field:expr) => {
            match $parsed {
                Some(v) => {
                    $field = v;
                    KeyOutcome::Accepted
                }
                None => KeyOutcome::BadValue,
            }
        };
    }

    match key {
        // --- Export image ---------------------------------------------------
        // ui-text-exempt: file KEYS, parsed out of preferences.txt.
        "export_image_format" => store!(image_format_from_key(value), prefs.image.format),
        "export_image_pages" => store!(page_scope_from_key(value), prefs.image.scope),
        // Parsed as `f32` rather than as an integer, because the control is a
        // float `DragValue` and a hand-editor who writes `150.5` has written
        // something the window can hold. `is_finite` rather than a bare `ok()`:
        // `"inf"` and `"NaN"` both parse successfully as `f32` and neither is a
        // resolution, and a NaN would survive `clamp` unchanged.
        "export_image_dpi" => store!(
            value
                .parse::<f32>()
                .ok()
                .filter(|n| n.is_finite())
                .map(|n| n.clamp(MIN_EXPORT_DPI, MAX_EXPORT_DPI)),
            prefs.image.dpi
        ),
        "export_image_transparent" => store!(
            super::opening::bool_from_key(value),
            prefs.image.transparent
        ),
        "export_image_quality" => store!(
            value
                .parse::<u8>()
                .ok()
                .map(|n| n.clamp(MIN_JPEG_QUALITY, MAX_JPEG_QUALITY)),
            prefs.image.quality
        ),
        "export_image_keep_text" => {
            store!(super::opening::bool_from_key(value), prefs.image.keep_text)
        }
        "export_image_background" => {
            store!(Rgb::parse_hex(value).ok(), prefs.image.background)
        }

        // --- Export text ----------------------------------------------------
        "export_text_pages" => store!(page_scope_from_key(value), prefs.text.scope),
        "export_text_separator" => store!(separator_from_key(value), prefs.text.separator),
        "export_text_order" => store!(text_order_from_key(value), prefs.text.order),
        "export_text_line_endings" => {
            store!(line_endings_from_key(value), prefs.text.line_endings)
        }
        "export_text_byte_order_mark" => store!(
            super::opening::bool_from_key(value),
            prefs.text.byte_order_mark
        ),

        // --- Export to DXF --------------------------------------------------
        "export_dxf_units" => store!(dxf_units_from_key(value), prefs.dxf.units),
        "export_dxf_fit_arcs" => store!(super::opening::bool_from_key(value), prefs.dxf.fit_arcs),
        "export_dxf_text" => store!(dxf_text_from_key(value), prefs.dxf.text),
        "export_dxf_version" => store!(dxf_version_from_key(value), prefs.dxf.version),

        // --- Export tables --------------------------------------------------
        "export_tables_pages" => store!(page_scope_from_key(value), prefs.tables.scope),
        "export_tables_format" => store!(table_format_from_key(value), prefs.tables.format),
        "export_tables_sheets" => store!(SheetGrouping::from_key(value), prefs.tables.sheets),
        "export_tables_numbers" => store!(NumberReading::from_key(value), prefs.tables.numbers),

        _ => KeyOutcome::NotMine,
    }
}

/// Write this group's commented block into the file.
pub(super) fn write_block(prefs: &ExportPrefs, out: &mut String) {
    write_block_1(prefs, out);
    write_block_2(prefs, out);
    write_block_3(prefs, out);
    write_block_4(prefs, out);
}

fn write_block_1(prefs: &ExportPrefs, out: &mut String) {
    out.push_str(
        "\n\
         # What the three Export windows open with. These are the answers you\n\
         # gave the last time you exported -- pdfcer remembers how you export,\n\
         # not what you exported. The page range you typed, and the page you\n\
         # happened to be looking at, are deliberately NOT here: those are about\n\
         # one document and would be wrong for the next one.\n",
    );

    // --- Export image -------------------------------------------------------
    out.push_str(
        "\n\
         # export_image_format: png | jpeg | svg | emf\n\
         # png is every pixel as rendered, with transparency.\n\
         # jpeg is every pixel, no transparency, smaller file.\n\
         # svg is vector geometry, for a program that can read it.\n\
         # emf is the same vectors as a Windows metafile -- the format that\n\
         # LibreOffice, Word, Visio and most CAD importers will take.\n",
    );
    // ui-text-exempt: a file KEY, written into preferences.txt and parsed back
    // out of it. Never displayed.
    out.push_str("export_image_format = ");
    out.push_str(image_format_key(prefs.image.format));
    out.push('\n');

    out.push_str(
        "\n\
         # export_image_pages: current | all\n\
         # Which pages the window offers when it opens. Typing a page range in\n\
         # the window is not remembered -- a range names pages of one document,\n\
         # so it would be wrong for the next one -- and a window restored into\n\
         # a range with nothing typed in it could not export anything.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_image_pages = ");
    out.push_str(page_scope_key_or(
        prefs.image.scope,
        ExportImagePrefs::default().scope,
    ));
    out.push('\n');

    out.push_str(
        "\n\
         # export_image_dpi: 1 to 4800\n\
         # Dots per inch for png and jpeg. 300 is print grade. svg and emf are\n\
         # vectors and use it only for any picture the page already contained.\n\
         # A number outside the range is pulled back to the nearest end rather\n\
         # than rejected; a number that is not a number is reported.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_image_dpi = ");
    out.push_str(&prefs.image.dpi.to_string());
    out.push('\n');

    out.push_str(
        "\n\
         # export_image_transparent: true | false\n\
         # Leave the paper clear instead of filling it white. png and emf can\n\
         # do this; jpeg cannot, and the window says so when you pick it.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_image_transparent = ");
    out.push_str(super::opening::bool_key(prefs.image.transparent));
    out.push('\n');
}

fn write_block_2(prefs: &ExportPrefs, out: &mut String) {
    out.push_str(
        "\n\
         # export_image_quality: 1 to 100\n\
         # jpeg only. 90 is where the encoder stops smearing colour edges,\n\
         # which for line work and text is the difference that shows.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_image_quality = ");
    out.push_str(&prefs.image.quality.to_string());
    out.push('\n');

    out.push_str(
        "\n\
         # export_image_keep_text: true | false\n\
         # svg and emf only. true writes text as words that can be selected\n\
         # and searched; false writes it as outlines, which look the same in\n\
         # every program. An svg carries its fonts; an emf cannot, so its\n\
         # words are drawn in whatever font of that name is installed.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_image_keep_text = ");
    out.push_str(super::opening::bool_key(prefs.image.keep_text));
    out.push('\n');

    out.push_str(
        "\n\
         # export_image_background: #rrggbb\n\
         # The colour a page is written onto when transparency is not kept.\n\
         # #ffffff is white.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_image_background = ");
    out.push_str(&prefs.image.background.to_hex());
    out.push('\n');

    // --- Export text --------------------------------------------------------
    out.push_str(
        "\n\
         # export_text_pages: current | all\n\
         # As above, for the Export text window. It ships as all, where the\n\
         # picture window ships as current: a picture of one sheet is usually\n\
         # what you want, and one page of text out of forty usually is not.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_text_pages = ");
    out.push_str(page_scope_key_or(
        prefs.text.scope,
        ExportTextPrefs::default().scope,
    ));
    out.push('\n');

    out.push_str(
        "\n\
         # export_text_separator: form-feed | marker\n\
         # form-feed is the invisible character a text reader treats as a page\n\
         # break. Nothing is added to your document's words.\n\
         # marker is a visible line naming the page that follows. Useful in an\n\
         # editor that shows nothing for a form feed -- but it is text pdfcer\n\
         # wrote, which the document does not contain, and the receipt says so.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_text_separator = ");
    out.push_str(separator_key(prefs.text.separator));
    out.push('\n');
}

fn write_block_3(prefs: &ExportPrefs, out: &mut String) {
    out.push_str(
        "\n\
         # export_text_order: as-drawn | reading\n\
         # as-drawn writes each line as it sits on the page, so two columns\n\
         # interleave. reading writes one paragraph per line in the order pdfcer\n\
         # infers, and leaves out running headers, footers and page numbers.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_text_order = ");
    out.push_str(text_order_key(prefs.text.order));
    out.push('\n');

    out.push_str(
        "\n\
         # export_text_line_endings: as-extracted | windows\n\
         # as-extracted keeps exactly the breaks the page had. windows writes\n\
         # the pair of characters Notepad and older Windows tools expect.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_text_line_endings = ");
    out.push_str(line_endings_key(prefs.text.line_endings));
    out.push('\n');

    out.push_str(
        "\n\
         # export_text_byte_order_mark: true | false\n\
         # Write the three-byte mark that tells a program the file is UTF-8.\n\
         # Excel wants it; some scripts choke on it.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_text_byte_order_mark = ");
    out.push_str(super::opening::bool_key(prefs.text.byte_order_mark));
    out.push('\n');

    // --- Export to DXF ------------------------------------------------------
    out.push_str(
        "\n\
         # export_dxf_units: inches | millimetres\n\
         # The units the DXF declares. millimeters and mm are accepted too.\n\
         #\n\
         # IMPORTANT: this is only your usual answer. If the page carries a\n\
         # measured dimension group, pdfcer uses THAT group's units and its\n\
         # scale instead, because a group is a measurement of the drawing and\n\
         # this is only a habit. The window shows you which it used.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_dxf_units = ");
    out.push_str(dxf_units_key(prefs.dxf.units));
    out.push('\n');

    out.push_str(
        "\n\
         # The DXF SCALE is deliberately not remembered, and this is the one\n\
         # omission worth explaining. A DXF carries no scale of its own, so the\n\
         # number in that box is the only thing between you and a drawing that\n\
         # imports at the wrong size. pdfcer works it out from the page every\n\
         # time. A remembered scale would put yesterday's number in the box,\n\
         # looking exactly as right as today's would.\n",
    );

    out.push_str(
        "\n\
         # export_dxf_fit_arcs: true | false\n\
         # Write curves as real DXF arcs where one fits, instead of as many\n\
         # short straight segments. Smaller files, and editable curves in CAD.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_dxf_fit_arcs = ");
    out.push_str(super::opening::bool_key(prefs.dxf.fit_arcs));
    out.push('\n');
}

fn write_block_4(prefs: &ExportPrefs, out: &mut String) {
    out.push_str(
        "\n\
         # export_dxf_text: entities | omit\n\
         # entities writes the page's text as DXF text. omit leaves it out,\n\
         # which is what you want when the text is already in the title block\n\
         # of the drawing you are importing into.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_dxf_text = ");
    out.push_str(dxf_text_key(prefs.dxf.text));
    out.push('\n');

    // --- Export tables ------------------------------------------------------
    out.push_str(
        "\n\
         # export_tables_pages: current | all\n\
         # As above, for the Export tables window.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_tables_pages = ");
    out.push_str(page_scope_key_or(
        prefs.tables.scope,
        ExportTablePrefs::default().scope,
    ));
    out.push('\n');
    out.push_str(
        "\n\
         # export_tables_format: csv | xlsx | ods\n\
         # What the Export tables window writes: a CSV per table, or one Excel or\n\
         # LibreOffice workbook with a sheet per table.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_tables_format = ");
    out.push_str(table_format_key(prefs.tables.format));
    out.push('\n');
    out.push_str(
        "\n\
         # export_tables_sheets: table | page | single\n\
         # In a workbook: a sheet for each table, a sheet for each page, or every\n\
         # table on one sheet.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_tables_sheets = ");
    out.push_str(prefs.tables.sheets.key());
    out.push('\n');
    out.push_str(
        "\n\
         # export_tables_numbers: auto | us | european | off\n\
         # How a workbook reads a cell as a number. auto keeps 1.234 as text,\n\
         # since it is a different number in the US and in Europe; us reads\n\
         # 1,234.5, european reads 1.234,5, and off keeps every cell as text.\n",
    );
    // ui-text-exempt: a file KEY, as above.
    out.push_str("export_tables_numbers = ");
    out.push_str(prefs.tables.numbers.key());
    out.push('\n');

    if let Some(token) = dxf_version_key(prefs.dxf.version) {
        out.push_str(
            "\n\
             # export_dxf_version: r12 | r2000 | r2004\n\
             # The DXF version written. r12 opens in anything but flattens\n\
             # curves and cannot record units; r2004 suits AutoCAD LT 2004.\n",
        );
        // ui-text-exempt: a file KEY, as above.
        out.push_str("export_dxf_version = ");
        out.push_str(token);
        out.push('\n');
    }
}

#[cfg(test)]
mod tests;
