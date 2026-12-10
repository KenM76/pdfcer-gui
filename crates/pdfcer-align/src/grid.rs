//! Arranging items in rows and columns.

use crate::geom::{Axis, Item, Move, Rect, Spot, bounds};
use crate::order::{Fill, Order, ordered};
use crate::util::finite_or_zero;

/// Which count is fixed; it is clamped to between 1 and the number of items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GridShape {
    /// This many rows.
    Rows(usize),
    /// This many columns.
    Columns(usize),
}

/// How cells are spaced.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridSpacing {
    /// Set gaps in points from the selection's top-left corner; negative gaps overlap.
    Gap {
        /// Between columns.
        x: f64,
        /// Between rows.
        y: f64,
    },
    /// Spread over a box, or the selection's own when `None`. An invalid box gives zeros.
    Fit(Option<Rect>),
}

/// What [`arrange_grid`] does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridOptions {
    /// Rows or columns, and how many.
    pub shape: GridShape,
    /// Which way cells fill.
    pub fill: Fill,
    /// Give every column the widest item's width.
    pub same_widths: bool,
    /// Give every row the tallest item's height.
    pub same_heights: bool,
    /// Where an item sits across its cell.
    pub cell_x: Spot,
    /// Where an item sits down its cell.
    pub cell_y: Spot,
    /// How cells are spaced.
    pub spacing: GridSpacing,
}

/// One axis of the grid: its tracks are columns on x, rows on y.
struct Tracks {
    axis: Axis,
    count: usize,
    same: bool,
    cell: Spot,
    /// Space between tracks; `None` spreads them over the area.
    gap: Option<f64>,
}

impl Tracks {
    /// Each item's new low edge, given its box and track.
    fn layout(&self, cells: &[(Rect, usize)], area: Rect) -> Vec<f64> {
        let f = self.cell.fraction();
        let mut sizes = vec![0.0_f64; self.count];
        for &(r, t) in cells {
            sizes[t] = sizes[t].max(r.size(self.axis));
        }
        if self.same {
            let largest = sizes.iter().copied().fold(0.0, f64::max);
            sizes.fill(largest);
        }
        let mut start = area.range(self.axis).0;
        let spare = area.size(self.axis) - sizes.iter().sum::<f64>();
        let gap = match self.gap {
            Some(g) => g,
            None if self.count > 1 => spare / (self.count - 1) as f64,
            None => {
                start += f * spare;
                0.0
            }
        };
        let mut starts = Vec::with_capacity(self.count);
        for size in &sizes {
            starts.push(start);
            start += size + gap;
        }
        let low = |&(r, t): &(Rect, usize)| starts[t] + f * (sizes[t] - r.size(self.axis));
        cells.iter().map(low).collect()
    }
}

/// Rows and columns for `n >= 1` items, with no wholly empty ones.
fn dimensions(n: usize, o: &GridOptions) -> (usize, usize) {
    let (rows, cols) = match o.shape {
        GridShape::Columns(c) => (n.div_ceil(c.clamp(1, n)), c.clamp(1, n)),
        GridShape::Rows(r) => (r.clamp(1, n), n.div_ceil(r.clamp(1, n))),
    };
    match o.fill {
        Fill::ByRow => (n.div_ceil(cols), cols),
        Fill::ByColumn => (rows, n.div_ceil(rows)),
    }
}

/// The area and the column and row gaps; `None` if unusable.
fn spacing(own: Rect, spacing: GridSpacing) -> Option<(Rect, Option<f64>, Option<f64>)> {
    let (area, x, y) = match spacing {
        GridSpacing::Gap { x, y } => (own, Some(x), Some(y)),
        GridSpacing::Fit(b) => (b.unwrap_or(own), None, None),
    };
    let finite = |g: Option<f64>| g.is_none_or(f64::is_finite);
    (area.is_valid() && finite(x) && finite(y)).then_some((area, x, y))
}

/// Arranges items in rows and columns. A bad stacking slice, setting or box gives zeros.
///
/// ```
/// use pdfcer_align::{Fill, GridOptions, GridShape, GridSpacing, Item, Order, Rect, Spot, arrange_grid};
/// let items = [Item::new(Rect::new(0.0, 0.0, 10.0, 10.0)); 3];
/// let o = GridOptions {
///     shape: GridShape::Columns(2),
///     fill: Fill::ByRow,
///     same_widths: false,
///     same_heights: false,
///     cell_x: Spot::Start,
///     cell_y: Spot::Start,
///     spacing: GridSpacing::Gap { x: 5.0, y: 5.0 },
/// };
/// let moves = arrange_grid(&items, Order::Selection, &o);
/// assert_eq!((moves[2].dx, moves[2].dy), (0.0, 15.0));
/// ```
pub fn arrange_grid(items: &[Item], order: Order<'_>, o: &GridOptions) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let (Some(own), Some(sequence)) = (bounds(items), ordered(items, order, o.fill)) else {
        return out;
    };
    let Some((area, gap_x, gap_y)) = spacing(own, o.spacing) else {
        return out;
    };
    let (rows, cols) = dimensions(sequence.len(), o);
    let mut column_cells = Vec::with_capacity(sequence.len());
    let mut row_cells = Vec::with_capacity(sequence.len());
    for (k, &i) in sequence.iter().enumerate() {
        let (row, col) = match o.fill {
            Fill::ByRow => (k / cols, k % cols),
            Fill::ByColumn => (k % rows, k / rows),
        };
        column_cells.push((items[i].rect, col));
        row_cells.push((items[i].rect, row));
    }
    let across = Tracks {
        axis: Axis::X,
        count: cols,
        same: o.same_widths,
        cell: o.cell_x,
        gap: gap_x,
    };
    let down = Tracks {
        axis: Axis::Y,
        count: rows,
        same: o.same_heights,
        cell: o.cell_y,
        gap: gap_y,
    };
    let lows = across.layout(&column_cells, area).into_iter();
    for (&i, (x, y)) in sequence.iter().zip(lows.zip(down.layout(&row_cells, area))) {
        out[i] = Move {
            dx: x - items[i].rect.x0,
            dy: y - items[i].rect.y0,
        };
    }
    finite_or_zero(out)
}
