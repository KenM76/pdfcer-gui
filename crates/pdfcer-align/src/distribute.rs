//! Even spacing along one axis.

use crate::geom::{Axis, Item, Move, Spot};
use crate::util::{Key, even_steps, finite_or_zero, sort_keys, text_anchors, valid_indices};

/// What is made even.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spread {
    /// Steps between the same spot of each item; the outermost stay. Needs three items.
    Spots(Spot),
    /// Gaps between neighbours. `None` fixes the outermost items and needs three; `Some(points)`
    /// fixes the first and needs two. Negative gaps overlap.
    Gaps(Option<f64>),
}

/// Sort keys of the valid items by `spot` on `axis`.
fn spot_keys(items: &[Item], axis: Axis, spot: Spot) -> Vec<Key> {
    let key = |index: usize| Key {
        first: items[index].rect.spot(axis, spot),
        second: items[index].rect.spot(axis.other(), Spot::Mid),
        index,
    };
    valid_indices(items).into_iter().map(key).collect()
}

/// Lays sorted items end to end with the same gap.
fn gaps(items: &[Item], axis: Axis, set: Option<f64>) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let mut keys = spot_keys(items, axis, Spot::Mid);
    sort_keys(&mut keys);
    let n = keys.len();
    if n < 2 || (set.is_none() && n < 3) || set.is_some_and(|g| !g.is_finite()) {
        return out;
    }
    let range = |k: usize| items[keys[k].index].rect.range(axis);
    let gap = set.unwrap_or_else(|| {
        let total: f64 = (0..n).map(|k| range(k).1 - range(k).0).sum();
        (range(n - 1).1 - range(0).0 - total) / (n - 1) as f64
    });
    let movers = if set.is_some() { n } else { n - 1 };
    let mut end = range(0).1;
    for (k, key) in keys.iter().enumerate().take(movers).skip(1) {
        let (lo, hi) = range(k);
        let start = end + gap;
        out[key.index] = Move::along(axis, start - lo);
        end = start + (hi - lo);
    }
    finite_or_zero(out)
}

/// Spaces items evenly along `axis`; the other component is 0. Too few items gives zeros.
///
/// ```
/// use pdfcer_align::{Axis, Item, Rect, Spot, Spread, distribute};
/// let items = [0.0, 12.0, 90.0].map(|x| Item::new(Rect::new(x, 0.0, x + 10.0, 10.0)));
/// assert_eq!(distribute(&items, Axis::X, Spread::Spots(Spot::Start))[1].dx, 33.0);
/// ```
pub fn distribute(items: &[Item], axis: Axis, how: Spread) -> Vec<Move> {
    match how {
        Spread::Spots(spot) => even_steps(items.len(), spot_keys(items, axis, spot), axis),
        Spread::Gaps(set) => gaps(items, axis, set),
    }
}

/// Spaces text anchors evenly along `axis`; items without a valid anchor stay put. Needs three.
///
/// ```
/// use pdfcer_align::{Axis, Item, Point, Rect, distribute_text};
/// let items = [0.0, 1.0, 10.0].map(|x| Item {
///     rect: Rect::new(x, 0.0, x + 5.0, 5.0),
///     text: Some(Point::new(x, 4.0)),
/// });
/// assert_eq!(distribute_text(&items, Axis::X)[1].dx, 4.0);
/// ```
pub fn distribute_text(items: &[Item], axis: Axis) -> Vec<Move> {
    let anchors = text_anchors(items).into_iter();
    let keys = anchors.map(|(i, p)| Key::of_point(p, axis, i)).collect();
    even_steps(items.len(), keys, axis)
}
