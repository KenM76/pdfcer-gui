//! Swapping, scattering and evening out.

use crate::geom::{Item, Move, Point, Rect, bounds};
use crate::order::{Fill, Order, ordered};
use crate::rng::SplitMix64;
use crate::util::{Key, TINY, sort_keys, valid_indices};

/// Who takes whose place in [`exchange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cycle<'a> {
    /// Each takes the place of the next one selected.
    Selection,
    /// Each takes the place of the one above it; one stacking height per item.
    Stacking(&'a [i64]),
    /// Each takes the next place clockwise about the mean of the centres.
    Clockwise,
}

/// Valid indices, clockwise on screen about the mean centre.
fn clockwise(items: &[Item]) -> Vec<usize> {
    let valid = valid_indices(items);
    let n = valid.len().max(1) as f64;
    let center = |i: usize| items[i].rect.center();
    let mean = Point::new(
        valid.iter().map(|&i| center(i).x).sum::<f64>() / n,
        valid.iter().map(|&i| center(i).y).sum::<f64>() / n,
    );
    // Rounding noise about zero would flip the angle between +pi and -pi.
    let snap = |d: f64| if d.abs() < TINY { 0.0 } else { d };
    let key = |index: usize| {
        let d = Move::between(mean, center(index));
        let (dx, dy) = (snap(d.dx), snap(d.dy));
        let second = dx.hypot(dy);
        let first = if second < TINY { 0.0 } else { dy.atan2(dx) };
        Key {
            first,
            second,
            index,
        }
    };
    let mut keys: Vec<Key> = valid.iter().map(|&i| key(i)).collect();
    sort_keys(&mut keys);
    keys.iter().map(|k| k.index).collect()
}

/// Moves each item's centre to the next item's centre, the last to the first's.
///
/// A stacking slice of the wrong length gives zeros.
///
/// ```
/// use pdfcer_align::{Cycle, Item, Rect, exchange};
/// let items = [0.0, 10.0].map(|x| Item::new(Rect::new(x, 0.0, x + 4.0, 4.0)));
/// assert_eq!(exchange(&items, Cycle::Selection)[0].dx, 10.0);
/// ```
pub fn exchange(items: &[Item], cycle: Cycle<'_>) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let order = match cycle {
        Cycle::Selection => Some(valid_indices(items)),
        Cycle::Stacking(z) => ordered(items, Order::Stacking(z), Fill::ByRow),
        Cycle::Clockwise => Some(clockwise(items)),
    };
    let order = order.unwrap_or_default();
    for (k, &i) in order.iter().enumerate() {
        let next = order[(k + 1) % order.len()];
        out[i] = Move::between(items[i].rect.center(), items[next].rect.center());
    }
    out
}

/// Scatters items inside the box they occupy, each staying wholly within it.
///
/// Deterministic per `seed`; a disabled axis does not change the other's result. Needs two items.
///
/// ```
/// use pdfcer_align::{Item, Rect, randomize};
/// let items = [0.0, 50.0].map(|x| Item::new(Rect::new(x, 0.0, x + 4.0, 4.0)));
/// let moves = randomize(&items, 42, true, true);
/// assert_eq!(moves, randomize(&items, 42, true, true));
/// ```
pub fn randomize(items: &[Item], seed: u64, along_x: bool, along_y: bool) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let valid = valid_indices(items);
    let Some(area) = bounds(items).filter(|_| valid.len() >= 2) else {
        return out;
    };
    let mut rng = SplitMix64::new(seed);
    for i in valid {
        let r = items[i].rect;
        let (u, v) = (rng.next_unit(), rng.next_unit());
        if along_x {
            out[i].dx = area.x0 + u * (area.width() - r.width()) - r.x0;
        }
        if along_y {
            out[i].dy = area.y0 + v * (area.height() - r.height()) - r.y0;
        }
    }
    out
}

/// The usual number of passes for [`even_out`].
pub const EVEN_OUT_PASSES: u32 = 8;

/// Clear distance between two boxes across and down; 0 where they overlap.
fn clearance(a: Rect, b: Rect) -> (f64, f64) {
    (
        (a.x0 - b.x1).max(b.x0 - a.x1).max(0.0),
        (a.y0 - b.y1).max(b.y0 - a.y1).max(0.0),
    )
}

/// The neighbour of box `i` with least gap, then least centre distance, and that gap.
fn nearest(boxes: &[Rect], i: usize) -> (usize, f64) {
    let here = boxes[i].center();
    let mut best = (f64::INFINITY, f64::INFINITY, i);
    for (j, &other) in boxes.iter().enumerate() {
        if j == i {
            continue;
        }
        let (gx, gy) = clearance(boxes[i], other);
        let d = Move::between(here, other.center());
        let score = (gx * gx + gy * gy, d.dx * d.dx + d.dy * d.dy);
        if score < (best.0, best.1) {
            best = (score.0, score.1, j);
        }
    }
    let (gx, gy) = clearance(boxes[i], boxes[best.2]);
    (best.2, gx.hypot(gy))
}

/// One pass of nudges on a snapshot of the boxes, with their mean removed.
fn nudges(boxes: &[Rect], floor: f64) -> Vec<Move> {
    let n = boxes.len() as f64;
    let near: Vec<(usize, f64)> = (0..boxes.len()).map(|i| nearest(boxes, i)).collect();
    let desired = (near.iter().map(|&(_, q)| q).sum::<f64>() / n).max(floor);
    let nudge = |(i, &(j, q)): (usize, &(usize, f64))| {
        let away = Move::between(boxes[j].center(), boxes[i].center());
        let len = away.dx.hypot(away.dy);
        let push = 0.25 * (desired - q);
        if len < TINY {
            let dx = if i < j { -push } else { push };
            return Move { dx, dy: 0.0 };
        }
        Move {
            dx: push * (away.dx / len),
            dy: push * (away.dy / len),
        }
    };
    let mut moves: Vec<Move> = near.iter().enumerate().map(nudge).collect();
    let total = moves.iter().copied().fold(Move::ZERO, Move::plus);
    for m in &mut moves {
        m.dx -= total.dx / n;
        m.dy -= total.dy / n;
    }
    moves
}

/// Nudges crowded items apart and stragglers inward so nearest-neighbour gaps become alike.
///
/// `passes` is clamped to `1..=64`; [`EVEN_OUT_PASSES`] is usual. The mean centre stays put.
/// Overlaps may remain; see [`crate::separate`]. Needs two items.
///
/// ```
/// use pdfcer_align::{EVEN_OUT_PASSES, Item, Rect, even_out};
/// let items = [0.0, 12.0, 40.0].map(|x| Item::new(Rect::new(x, 0.0, x + 10.0, 10.0)));
/// assert!(even_out(&items, EVEN_OUT_PASSES)[1].dx > 5.0);
/// ```
pub fn even_out(items: &[Item], passes: u32) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let valid = valid_indices(items);
    if valid.len() < 2 {
        return out;
    }
    let rects = valid.iter().map(|&i| items[i].rect);
    let half_sums = rects.map(|r| (r.width() + r.height()) / 2.0);
    let floor = 0.1 * half_sums.sum::<f64>() / valid.len() as f64;
    for _ in 0..passes.clamp(1, 64) {
        let boxes: Vec<Rect> = valid.iter().map(|&i| items[i].rect.moved(out[i])).collect();
        for (&i, m) in valid.iter().zip(nudges(&boxes, floor)) {
            out[i] = out[i].plus(m);
        }
    }
    out
}
