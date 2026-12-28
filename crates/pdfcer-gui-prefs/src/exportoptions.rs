//! # `exportoptions` — the choices a text or image export is made of, as plain data

/// How one page is separated from the next in the written file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PageSeparator {
    /// U+000C, the form feed.
    ///
    /// The engine's own choice, and its `plain_text()` doc gives the reason it
    /// is the right character rather than merely the traditional one: U+000C is
    /// Unicode line-break class **BK**, a mandatory break, so a conforming text
    /// renderer starts a new line at it while a caller that wants page
    /// boundaries can still split on it unambiguously. *"A newline would be
    /// indistinguishable from a derived line break; a blank line would be two
    /// more invented characters."*
    #[default]
    FormFeed,
    /// A visible line naming the page that follows — `crate::text::export_text::page_marker`.
    ///
    /// **Text pdfcer wrote, which the document does not contain.** Offered
    /// because a form feed is invisible in several editors and an operator
    /// reading a forty-page export needs to know where they are; disclosed in
    /// the window *and* in the receipt, because the window is gone by the time
    /// anyone else reads the file.
    Marker,
}

/// How lines end in the written file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineEndings {
    /// Exactly as extracted — a bare `\n` wherever the engine derived a line
    /// break. The clipboard's own bytes.
    #[default]
    AsExtracted,
    /// `\r\n`, for a Windows tool that would otherwise show the file as one
    /// long line.
    Windows,
}

/// In what order a page's words are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextOrder {
    /// The engine's `plain_text()`: lines top to bottom as drawn, so two
    /// columns interleave a line at a time. The clipboard's own bytes.
    #[default]
    AsDrawn,
    /// `pdfcer_text::block_layout` reading order: one block per line, a blank
    /// line between blocks, columns read one after the other, and running
    /// headers, footers and page numbers left out. Every kind decision is an
    /// inference and the receipt counts them.
    Reading,
}

/// Which writer an export goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// Every pixel as rendered, with an alpha channel and a `pHYs` resolution.
    Png,
    /// Every pixel as rendered, composited onto an opaque colour first because
    /// the format has nowhere else to put them.
    Jpeg,
    /// The renderer's own recording, replayed as vector geometry.
    Svg,
    /// **The same recording, written as a Windows Enhanced Metafile**
    /// ([MS-EMF]) — `pdfcer_emf::export_emf`.
    ///
    /// # Why a fourth format, when SVG already carries vectors
    ///
    /// Because one large family of programs on this desktop cannot read the
    /// SVG. The engine's note is specific about which and why:
    /// **LibreOffice 24.x has no route to a foreign SVG clipboard entry
    /// before 25.2**, so EMF is its *only* vector import on Windows. The same
    /// is true of Office's *Paste Special ▸ Picture (Enhanced Metafile)*, of
    /// Visio, CorelDRAW and most CAD importers, and of anything that predates
    /// the SVG-on-the-clipboard convention entirely.
    ///
    /// ⇒ So this is not "SVG for Windows". It is the format that reaches a
    /// second, disjoint set of programs, and an operator who has been handed
    /// an SVG their copy of LibreOffice will not open has been handed
    /// nothing.
    ///
    /// # What it costs, which is why `pdfcer_gui_export::text::export_image` has a
    /// whole disclosure for it
    ///
    /// EMF has **no per-primitive alpha**. Opaque geometry goes out as real
    /// GDI path records and is exact; everything else — a translucent solid,
    /// a blend mode, a gradient, an image the PDF already carried, a
    /// transparency group — is replayed as an `EMR_ALPHABLEND` bitmap at the
    /// chosen resolution. `EmfOutcome` counts each of those five separately,
    /// and the receipt names them, because a metafile that is half geometry
    /// and half pictures looks identical to one that is all geometry until
    /// somebody scales it up.
    Emf,
    /// Every pixel as rendered, as JPEG XL (ISO/IEC 18181) through
    /// `pdfcer_render::export::encode_jxl`: lossless at quality 100, lossy
    /// below it, and decoded back by the engine before it is returned.
    /// Offered only in a build with the `jxl-write` feature.
    Jxl,
}

impl ImageFormat {
    /// Every format, offered or not.
    pub const ALL: [Self; 5] = [Self::Png, Self::Jpeg, Self::Jxl, Self::Svg, Self::Emf];

    /// The formats this build can write, in the order the window offers them.
    #[must_use]
    pub fn offered() -> Vec<Self> {
        Self::ALL.into_iter().filter(|f| f.is_offered()).collect()
    }

    /// Whether this build can write the format.
    #[must_use]
    pub const fn is_offered(self) -> bool {
        match self {
            Self::Jxl => cfg!(feature = "jxl-write"),
            Self::Png | Self::Jpeg | Self::Svg | Self::Emf => true,
        }
    }

    /// Whether the quality setting governs this format.
    #[must_use]
    pub const fn takes_quality(self) -> bool {
        matches!(self, Self::Jpeg | Self::Jxl)
    }

    /// The file extension, lower case, without a dot.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            // ui-text-exempt: file extensions, written to disk and matched, never
            // displayed as prose. The format's DISPLAY name is
            // `pdfcer_gui_export::text::export_image::format_name`.
            Self::Png => "png",
            // `jpg` rather than `jpeg`: it is what every camera, every Windows
            // dialog and every operator on this desktop writes, and the
            // decoder does not care. The catalog still calls the FORMAT
            // "JPEG", which is its name; this is only what the file is called.
            Self::Jpeg => "jpg",
            Self::Svg => "svg",
            // ui-text-exempt: file extension. [MS-EMF] names no other one, and
            // Windows associates `.emf` with the metafile picture handler.
            Self::Emf => "emf",
            Self::Jxl => "jxl",
        }
    }

    /// Whether this format can carry transparency at all.
    #[must_use]
    pub const fn can_be_transparent(self) -> bool {
        match self {
            Self::Png | Self::Jxl | Self::Svg | Self::Emf => true,
            Self::Jpeg => false,
        }
    }

    /// Whether the output is geometry rather than pixels.
    #[must_use]
    pub const fn is_vector(self) -> bool {
        matches!(self, Self::Svg | Self::Emf)
    }
}

/// Which pages the window is currently offering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageScope {
    /// The page on screen when the window opened, and only that one.
    CurrentPage,
    /// Every page in the document, in document order.
    AllPages,
    /// Whatever the operator typed, parsed by the print dialog's own parser.
    Typed,
}
