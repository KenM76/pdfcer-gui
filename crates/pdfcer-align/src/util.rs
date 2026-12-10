//! Helpers shared by the operations.

use crate::geom::{Axis, Item, Move, Point};

/// Lengths below this count as zero.
pub(crate) const TINY: f64 = 1e-9;

/// Indices of items whose box is valid.
pub(crate) fn valid_indices(items: &[Item]) -> Vec<usize> {
    (0..items.len())
        .filter(|&i| items[i].rect.is_valid())
        .collect()
}

/// Indices and anchors of items with a valid text anchor.
pub(crate) fn text_anchors(items: &[Item]) -> Vec<(usize, Point)> {
    let anchor = |(i, it): (usize, &Item)| it.text.filter(|p| p.is_valid()).map(|p| (i, p));
    items.iter().enumerate().filter_map(anchor).collect()
}

/// Indices and positions of valid points.
pub(crate) fn valid_points(points: &[Point]) -> Vec<(usize, Point)> {
    let points = points.iter().copied().enumerate();
    points.filter(|(_, p)| p.is_valid()).collect()
}

/// A sort key: `first`, then `second`, then `index`.
#[derive(Clone, Copy)]
pub(crate) struct Key {
    pub first: f64,
    pub second: f64,
    pub index: usize,
}

impl Key {
    /// A point keyed on `axis`, ties broken by the other axis.
    pub fn of_point(p: Point, axis: Axis, index: usize) -> Key {
        Key {
            first: p.along(axis),
            second: p.along(axis.other()),
            index,
        }
    }
}

pub(crate) fn sort_keys(keys: &mut [Key]) {
    keys.sort_by(|a, b| {
        let first = a.first.total_cmp(&b.first);
        first
            .then(a.second.total_cmp(&b.second))
            .then(a.index.cmp(&b.index))
    });
}

/// Moves along `axis` that put the sorted keys at equal steps, ends fixed; zeros below three keys.
pub(crate) fn even_steps(len: usize, mut keys: Vec<Key>, axis: Axis) -> Vec<Move> {
    let mut out = vec![Move::ZERO; len];
    let n = keys.len();
    if n < 3 {
        return out;
    }
    sort_keys(&mut keys);
    let (start, span) = (keys[0].first, keys[n - 1].first - keys[0].first);
    for (k, key) in keys.iter().enumerate().take(n - 1).skip(1) {
        let target = start + span * k as f64 / (n - 1) as f64;
        out[key.index] = Move::along(axis, target - key.first);
    }
    out
}

/// The moves unchanged, or all zeros if any overflowed.
pub(crate) fn finite_or_zero(moves: Vec<Move>) -> Vec<Move> {
    let finite = |m: &Move| m.dx.is_finite() && m.dy.is_finite();
    if moves.iter().all(finite) {
        moves
    } else {
        vec![Move::ZERO; moves.len()]
    }
}
