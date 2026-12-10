//! Removing overlaps.

use crate::geom::{Axis, Item, Move, Rect, Spot};
use crate::util::{finite_or_zero, valid_indices};

/// Overlaps up to this many points count as touching.
pub const OVERLAP_TOLERANCE: f64 = 1e-6;

const RELAX_ROUNDS: usize = 50;

/// Signed overlap of two boxes on `axis`; positive when they overlap.
fn overlap(a: Rect, b: Rect, axis: Axis) -> f64 {
    let ((alo, ahi), (blo, bhi)) = (a.range(axis), b.range(axis));
    (ahi - blo).min(bhi - alo)
}

fn overlaps_on(a: Rect, b: Rect, axis: Axis) -> bool {
    overlap(a, b, axis) > OVERLAP_TOLERANCE
}

fn overlaps(a: Rect, b: Rect) -> bool {
    overlaps_on(a, b, Axis::X) && overlaps_on(a, b, Axis::Y)
}

/// The working state: valid items only, each grown by half the gap on every side.
struct Solver {
    rects: Vec<Rect>,
    half: (f64, f64),
    disp: Vec<Move>,
    grown: Vec<Rect>,
    touched: Vec<bool>,
}

impl Solver {
    /// `None` when a gap is not finite.
    fn new(items: &[Item], valid: &[usize], gap_x: f64, gap_y: f64) -> Option<Solver> {
        if !(gap_x.is_finite() && gap_y.is_finite()) {
            return None;
        }
        let n = valid.len();
        let mut solver = Solver {
            rects: valid.iter().map(|&i| items[i].rect).collect(),
            half: (gap_x.max(0.0) / 2.0, gap_y.max(0.0) / 2.0),
            disp: vec![Move::ZERO; n],
            grown: Vec::new(),
            touched: vec![false; n],
        };
        solver.grown = (0..n).map(|i| solver.grow(i)).collect();
        Some(solver)
    }

    fn grow(&self, i: usize) -> Rect {
        let (r, (hx, hy)) = (self.rects[i].moved(self.disp[i]), self.half);
        Rect::new(r.x0 - hx, r.y0 - hy, r.x1 + hx, r.y1 + hy)
    }

    fn shift(&mut self, i: usize, m: Move) {
        self.disp[i] = self.disp[i].plus(m);
        self.grown[i] = self.grow(i);
    }

    fn any_overlap(&self) -> bool {
        let g = &self.grown;
        (0..g.len()).any(|i| g[i + 1..].iter().any(|&b| overlaps(g[i], b)))
    }

    /// Pushes a pair apart along its shallower overlap; false when there is none.
    fn push_apart(&mut self, i: usize, j: usize) -> bool {
        let (a, b) = (self.grown[i], self.grown[j]);
        if !overlaps(a, b) {
            return false;
        }
        let (px, py) = (overlap(a, b, Axis::X), overlap(a, b, Axis::Y));
        let (axis, depth) = if px <= py {
            (Axis::X, px)
        } else {
            (Axis::Y, py)
        };
        let i_first = a.spot(axis, Spot::Mid) <= b.spot(axis, Spot::Mid);
        let step = if i_first { depth / 2.0 } else { -depth / 2.0 };
        self.shift(i, Move::along(axis, -step));
        self.shift(j, Move::along(axis, step));
        self.touched[i] = true;
        self.touched[j] = true;
        true
    }

    /// Pairwise relaxation: natural-looking, but may stop with overlaps left.
    fn relax(&mut self) {
        for _ in 0..RELAX_ROUNDS {
            let mut moved = false;
            for i in 0..self.rects.len() {
                for j in i + 1..self.rects.len() {
                    moved |= self.push_apart(i, j);
                }
            }
            if !moved {
                break;
            }
        }
    }

    /// Places items one at a time, sliding each clear of those before it.
    fn sweep(&mut self) {
        let mut order: Vec<usize> = (0..self.rects.len()).collect();
        order.sort_by_key(|&i| self.touched[i]);
        let mut placed: Vec<Rect> = Vec::with_capacity(order.len());
        for i in order {
            let here = self.grown[i];
            if placed.iter().any(|&p| overlaps(here, p)) {
                self.shift(i, shortest_slide(here, &placed));
            }
            placed.push(self.grown[i]);
        }
    }
}

/// The shortest of the left, right, up and down slides that clear `item`; ties in that order.
fn shortest_slide(item: Rect, placed: &[Rect]) -> Move {
    let mut best = Move::along(Axis::X, slide(item, placed, Axis::X, -1.0));
    for (axis, sign) in [(Axis::X, 1.0), (Axis::Y, -1.0), (Axis::Y, 1.0)] {
        let d = slide(item, placed, axis, sign);
        if d.abs() < best.dx.abs().max(best.dy.abs()) {
            best = Move::along(axis, d);
        }
    }
    best
}

/// How far `item` slides along `axis` in the direction of `sign` to clear every placed box.
fn slide(item: Rect, placed: &[Rect], axis: Axis, sign: f64) -> f64 {
    let facing = |r: Rect| {
        let (lo, hi) = r.range(axis);
        if sign < 0.0 { (-hi, -lo) } else { (lo, hi) }
    };
    let in_path = placed
        .iter()
        .filter(|&&p| overlaps_on(item, p, axis.other()));
    let mut walls: Vec<(f64, f64)> = in_path.map(|&p| facing(p)).collect();
    walls.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (start, end) = facing(item);
    let (mut lo, size) = (start, end - start);
    for (wall_lo, wall_hi) in walls {
        // Walls ascend, so one already cleared or not yet reached needs no second look.
        if (lo + size - wall_lo).min(wall_hi - lo) > OVERLAP_TOLERANCE {
            lo = wall_hi;
        }
    }
    sign * (lo - start)
}

/// True when two valid boxes, kept `gap_x` and `gap_y` points apart, overlap by more than
/// [`OVERLAP_TOLERANCE`]. Negative gaps read as 0; non-finite ones give `false`.
///
/// ```
/// use pdfcer_align::{Item, Rect, any_overlap};
/// let items = [0.0, 10.0].map(|x| Item::new(Rect::new(x, 0.0, x + 10.0, 10.0)));
/// assert!(!any_overlap(&items, 0.0, 0.0));
/// assert!(any_overlap(&items, 1.0, 0.0));
/// ```
pub fn any_overlap(items: &[Item], gap_x: f64, gap_y: f64) -> bool {
    Solver::new(items, &valid_indices(items), gap_x, gap_y).is_some_and(|s| s.any_overlap())
}

/// Moves items until none is nearer another than `gap_x` across and `gap_y` down, in points.
///
/// Afterwards [`any_overlap`] with the same gaps is false. Items nothing bumps into move exactly
/// zero. Negative gaps read as 0; non-finite ones give zeros.
///
/// ```
/// use pdfcer_align::{Item, Rect, separate};
/// let items = [0.0, 6.0].map(|x| Item::new(Rect::new(x, 0.0, x + 10.0, 10.0)));
/// let moves = separate(&items, 2.0, 2.0);
/// assert_eq!((moves[0].dx, moves[1].dx), (-3.0, 3.0));
/// ```
pub fn separate(items: &[Item], gap_x: f64, gap_y: f64) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let valid = valid_indices(items);
    if let Some(mut solver) = Solver::new(items, &valid, gap_x, gap_y) {
        solver.relax();
        solver.sweep();
        for (i, m) in valid.into_iter().zip(solver.disp) {
            out[i] = m;
        }
    }
    finite_or_zero(out)
}
