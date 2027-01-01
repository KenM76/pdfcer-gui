//! # `markupkind` — which markup annotation the markup tool draws
//!
//! The kind enum and its gesture predicates; `pdfcer_gui_canvas::markup`
//! turns a kind and a gesture into a `MarkupSpec`.

/// Which markup annotation the markup tool is currently drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupKind {
    /// `/Square` — a rectangle bounded by the drag. *"Drag from one corner to
    /// the other."*
    Rectangle,
    /// `/Circle` — an ellipse inscribed in the drag rectangle. *"Drag out the
    /// box it fits inside."*
    Ellipse,
    /// `/Line` with a head at the far end. *"Drag from the tail to the head."*
    Arrow,
    /// `/PolyLine` — an **open** run of segments. *"Click each corner; double-click
    /// the last."*
    ///
    /// See `pdfcer_gui_canvas::markup::vertex` for the gesture, its two endings, and what "open" costs the
    /// preview.
    PolyLine,
    /// `/Polygon` — the same run of clicks, **closed** back to the first vertex
    /// by the specification rather than by the operator.
    ///
    /// The difference from [`Self::PolyLine`] is *one segment in the file*, which
    /// is why they share a gesture, a state and a commit path and differ only in
    /// `pdfcer_gui_markuptools::markup::spec` and in whether `pdfcer_gui_markuptools::markup::vertex::preview` draws the closing segment.
    Polygon,
    /// A **revision cloud** — the same run of clicks as [`Self::Polygon`], with
    /// the cloudy border effect on it. *"Click each corner; double-click the
    /// last."*
    ///
    /// # It is a `/Polygon` in the file, and that is the specification's doing
    ///
    /// There is no `/Cloud` subtype in ISO 32000. A revision cloud **is** a
    /// polygon whose border is drawn cloudy — Table 181 declares `/BE` on
    /// Polygon and PolyLine with the qualifier *"meaningful only for polygon
    /// annotations"* — so `pdfcer_forms::annot_author::MarkupSpec::Cloud` writes
    /// `/Subtype /Polygon` and differs from `MarkupSpec::Polygon` only by
    /// `/BE << /S /C /I n >>` and by the baked appearance.
    ///
    /// Which is why this is a **seventh kind rather than a Style property of
    /// the sixth**, and the decision is worth stating because the file format
    /// argues the other way. `RIBBON_IA.md` §5.5 gives the revision cloud its
    /// own row in Markup ▸ Shapes, and it is right: an operator drawing a
    /// revision cloud is not drawing a polygon and then styling it, they are
    /// reaching for the one tool this audience names first. A control an
    /// AEC reviewer has to *discover* by styling something else is a control
    /// they will conclude is missing — which is exactly what happened, three
    /// times, in the operator's own words: *"still no revision cloud tool."*
    ///
    /// # What it shares with Polygon, and what it does not
    ///
    /// Everything except `pdfcer_gui_markuptools::markup::spec`: the same `pdfcer_gui_canvas::markup::vertex` gesture, the same
    /// three-vertex floor, the same two endings, the same closing segment in
    /// the preview. [`Self::is_vertex`] answers `true` for it and every reader
    /// of that predicate needed no change, which is the evidence that it is the
    /// same gesture rather than a similar one.
    Cloud,
    /// `/Ink` — a freehand stroke that follows the pointer. *"Press and draw."*
    ///
    /// Drag-shaped like the band kinds, and **not** describable by two points:
    /// see `pdfcer_gui_canvas::markup::ink`, which owns the trail, the simplification and the preview.
    Ink,
    /// `/Highlight` — a translucent band over the drag rectangle. *"Drag across
    /// what you want marked."*
    Highlight,
}

impl MarkupKind {
    /// Every variant, in the order the Markup ribbon tab lists them.
    pub const ALL: &'static [MarkupKind] = &[
        MarkupKind::Rectangle,
        MarkupKind::Ellipse,
        MarkupKind::Arrow,
        MarkupKind::PolyLine,
        MarkupKind::Polygon,
        MarkupKind::Cloud,
        MarkupKind::Ink,
        MarkupKind::Highlight,
    ];

    /// Whether this kind is drawn by dragging a bounding **rectangle**, as
    /// opposed to a pair of endpoints.
    #[must_use]
    pub fn is_rect(self) -> bool {
        matches!(self, Self::Rectangle | Self::Ellipse | Self::Highlight)
    }

    /// Whether this kind is gestured by the **two-point rubber band**.
    #[must_use]
    pub fn is_band(self) -> bool {
        matches!(
            self,
            Self::Rectangle | Self::Ellipse | Self::Arrow | Self::Highlight
        )
    }

    /// Whether this kind is gestured by a **run of clicks** — PolyLine,
    /// Polygon and Cloud.
    #[must_use]
    pub fn is_vertex(self) -> bool {
        // Cloud joins here and NOWHERE ELSE in this impl, which is the
        // property that made it a two-line change rather than a feature: every
        // reader of this predicate — `gesture::press_kind`'s live click,
        // `canvas::interact`'s routing away from the selection, `vertex`'s
        // whole state machine — is asking "is this a run of clicks", and the
        // cloud is one. The difference lives entirely in `spec`.
        matches!(self, Self::PolyLine | Self::Polygon | Self::Cloud)
    }

    /// Whether this kind follows the pointer freehand — Ink, and only Ink.
    #[must_use]
    pub fn is_freehand(self) -> bool {
        matches!(self, Self::Ink)
    }
}

/// **The geometry one completed markup gesture produced**, in PDF user space.
#[derive(Debug, Clone, PartialEq)]
pub enum Geometry {
    /// The two **raw** endpoints of a rubber-band drag, in drag order.
    ///
    /// Un-normalised on purpose: `pdfcer_gui_markuptools::markup::spec` normalises per kind, at the last point
    /// at which the raw pair is still available, because an arrow's head is at
    /// `end` and a normalised rect cannot say which corner the operator started
    /// at. See `pdfcer_gui_markuptools::markup::spec`'s own section.
    Band {
        /// Where the press landed. For [`MarkupKind::Arrow`] this is the **tail**.
        start: (f64, f64),
        /// Where the release landed. For [`MarkupKind::Arrow`] this is the **head**.
        end: (f64, f64),
    },
    /// A run of clicked vertices, in click order — PolyLine and Polygon.
    ///
    /// **Never carries the closing vertex for a polygon.** `/Polygon` closes
    /// back to the first entry of `/Vertices` by §12.5.6.13, so appending the
    /// first point again would author a duplicate vertex and a zero-length
    /// closing segment — visible on a rounded join as a blob, and invisible
    /// everywhere else, which is the worst of both.
    Vertices(Vec<(f64, f64)>),
    /// One or more freehand strokes — Ink, and only Ink.
    ///
    /// A list of lists because `/InkList` is one, even though the shipped
    /// gesture always produces exactly one stroke: `pdfcer_gui_canvas::markup::ink`'s header records that
    /// **one drag is one annotation**, and the outer list is the engine's shape
    /// rather than a promise about a gesture that does not exist yet.
    Strokes(Vec<Vec<(f64, f64)>>),
}
impl Geometry {
    /// Every coordinate this geometry carries, in no particular order.
    pub fn coordinates(&self) -> impl Iterator<Item = f64> + '_ {
        // A boxed iterator rather than three branches at the call site: the arms
        // have three different concrete types and the alternative is repeating
        // the predicate per arm, which is the thing this exists to avoid.
        let it: Box<dyn Iterator<Item = f64> + '_> = match self {
            Self::Band { start, end } => Box::new([start.0, start.1, end.0, end.1].into_iter()),
            Self::Vertices(points) => Box::new(points.iter().flat_map(|&(x, y)| [x, y])),
            Self::Strokes(strokes) => Box::new(
                strokes
                    .iter()
                    .flat_map(|s| s.iter().flat_map(|&(x, y)| [x, y])),
            ),
        };
        it
    }
}
/// Which of the three selection-marking subtypes a command authors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextMarkKind {
    /// `/Highlight` — a translucent wash over each quad.
    ///
    /// The one kind in this enum that is *also* a [`MarkupKind`] — the
    /// armed tool that draws an area highlight by dragging a box.
    ///
    /// That is not a duplication, and the reason is what these two enums
    /// actually encode: **not identity, but GEOMETRY.** `MarkupKind` is *"kinds
    /// whose operand is a shape the pointer draws"*; this one is *"kinds whose
    /// operand is a run of text"*. Highlight is the only kind that is honestly
    /// both, because a highlight over text follows the lines and a highlight
    /// over a scan is an area — and Acrobat's own tool does exactly that.
    ///
    /// ⇒ A kind reachable by two gestures needs an entry in both tables. The
    /// alternative — one enum with a geometry field — would put a branch in
    /// every arm that today cannot be wrong, to express a thing that is true of
    /// one variant.
    ///
    /// It takes the **highlighter**, not the ink, unlike the other three —
    /// see [`Self::colour`]. Same instrument, same swatch, whichever gesture
    /// reached it.
    Highlight,
    /// `/Underline` — a line near each quad's baseline.
    Underline,
    /// `/StrikeOut` — a line through each quad's vertical middle.
    StrikeOut,
    /// `/Squiggly` — a wavy line at each quad's baseline.
    ///
    /// pdfcer authors this natively **even though Acrobat's own UI does not** —
    /// a deliberate exceed-Acrobat choice recorded in `pdfcer-core`'s
    /// `TextMarkupKind::Squiggly`: the subtype is fully spec-legal (§12.5.6.10)
    /// and Acrobat displays it. It is offered here for that reason and not by
    /// oversight; the standing instruction is to *match* the reference
    /// applications, and matching does not mean declining something the engine
    /// already writes correctly.
    Squiggly,
}
impl TextMarkKind {
    /// Every variant, in the order the Markup ribbon lists them.
    pub const ALL: &'static [TextMarkKind] = &[
        TextMarkKind::Underline,
        TextMarkKind::StrikeOut,
        TextMarkKind::Squiggly,
    ];

    /// The `pdfcer-core` subtype this kind authors.
    #[must_use]
    pub fn subtype(self) -> pdfcer_forms::annot_author::TextMarkupKind {
        match self {
            Self::Highlight => pdfcer_forms::annot_author::TextMarkupKind::Highlight,
            Self::Underline => pdfcer_forms::annot_author::TextMarkupKind::Underline,
            Self::StrikeOut => pdfcer_forms::annot_author::TextMarkupKind::StrikeOut,
            Self::Squiggly => pdfcer_forms::annot_author::TextMarkupKind::Squiggly,
        }
    }
}
