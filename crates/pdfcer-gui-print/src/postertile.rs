//! One poster sheet as a planned page carries it: geometry only. Planning and
//! drawing are `pdfcer_gui_printlayout::poster`'s.

use pdfcer_print::imposition::{self, Rect};

/// The label's baseline, as a fraction of its box's height below the box
/// top: the box height is the type size, and the rest is descender room.
const BASELINE_FRACTION: f64 = 0.8;

/// One sheet of a poster.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    /// Zero-based row, counting down.
    pub row: usize,
    /// Zero-based column, counting right.
    pub column: usize,
    /// Rows in the grid.
    pub rows: usize,
    /// Columns in the grid.
    pub columns: usize,
    /// The part of the page this sheet shows — page space.
    pub source_pt: Rect,
    /// Where that part lands — sheet space. Its size is `source_pt`'s times
    /// [`Self::tile_scale`].
    pub content_pt: Rect,
    /// The part of `content_pt` kept when the sheets are trimmed and butted —
    /// sheet space. The cut marks sit on its leading edges.
    pub trim_pt: Rect,
    /// Magnification from page points to sheet points.
    pub tile_scale: f64,
    /// The band this sheet reserves, `(left, top)`, points.
    pub band_pt: (f64, f64),
    /// Draw cut marks.
    pub cut_marks: bool,
    /// Draw the label.
    pub labels: bool,
    /// The engine's cut marks for this sheet — sheet space, points. Empty
    /// when marks are off.
    pub marks: [Option<imposition::MarkSegment>; 2],
    /// The engine's box for the label — sheet space, points. Its height is
    /// the type size. `None` when labels are off.
    pub label_rect: Option<Rect>,
}

impl Tile {
    /// Whether the sheet carries anything besides the page.
    #[must_use]
    pub fn has_band(&self) -> bool {
        self.band_pt.0 > 0.0 || self.band_pt.1 > 0.0
    }

    /// The sheet-space extent the composed bitmap covers: from the printable
    /// origin to the content's far corner, points.
    #[must_use]
    pub fn extent_pt(&self) -> (f64, f64) {
        (self.content_pt.right(), self.content_pt.bottom())
    }

    /// The assembly label, in the engine's wording.
    #[must_use]
    pub fn label(&self, document: &str) -> String {
        imposition::poster_tile_label(self.row, self.column, self.rows, self.columns, document)
    }

    /// Cut-mark segments, sheet space, points: `(x0, y0, x1, y1)`.
    #[must_use]
    pub fn mark_segments(&self) -> Vec<(f64, f64, f64, f64)> {
        self.marks
            .iter()
            .flatten()
            .map(|m| (m.from.0, m.from.1, m.to.0, m.to.1))
            .collect()
    }

    /// Where the label's baseline starts, and its type size — sheet space,
    /// points. `None` when labels are off.
    #[must_use]
    pub fn label_baseline(&self) -> Option<(f64, f64, f64)> {
        self.label_rect
            .map(|r| (r.x, r.y + r.height * BASELINE_FRACTION, r.height))
    }
}
