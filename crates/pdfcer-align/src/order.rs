//! Orders in which items fill slots.

use crate::geom::{Axis, Item, Spot};
use crate::util::{Key, sort_keys, valid_indices};

/// The order items take slots in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order<'a> {
    /// As selected.
    Selection,
    /// Ascending stacking height, one per item, bottom first.
    Stacking(&'a [i64]),
    /// Reading order.
    Spatial,
}

/// Which way slots fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fill {
    /// Across, then down.
    ByRow,
    /// Down, then across.
    ByColumn,
}

/// Reading order as a permutation of all indices, invalid items last.
///
/// Items whose centres lie within a quarter of their summed heights (widths for
/// [`Fill::ByColumn`]) of a row's first item share its row.
///
/// ```
/// use pdfcer_align::{Fill, Item, Rect, spatial_order};
/// let items = [[50.0, 2.0], [0.0, 0.0], [0.0, 30.0]]
///     .map(|[x, y]| Item::new(Rect::new(x, y, x + 10.0, y + 10.0)));
/// assert_eq!(spatial_order(&items, Fill::ByRow), [1, 0, 2]);
/// assert_eq!(spatial_order(&items, Fill::ByColumn), [1, 2, 0]);
/// ```
pub fn spatial_order(items: &[Item], fill: Fill) -> Vec<usize> {
    let across = match fill {
        Fill::ByRow => Axis::Y,
        Fill::ByColumn => Axis::X,
    };
    let along = across.other();
    let mut left: Vec<Key> = valid_indices(items)
        .into_iter()
        .map(|i| Key::of_point(items[i].rect.center(), across, i))
        .collect();
    sort_keys(&mut left);
    let mut out = Vec::with_capacity(items.len());
    while let Some(&seed) = left.first() {
        let size = |k: &Key| items[k.index].rect.size(across);
        let reach = |k: &Key| (size(k) + size(&seed)) / 4.0;
        let (mut row, rest): (Vec<Key>, Vec<Key>) = left
            .into_iter()
            .partition(|k| k.first - seed.first <= reach(k));
        for k in &mut row {
            k.first = items[k.index].rect.spot(along, Spot::Mid);
            k.second = 0.0;
        }
        sort_keys(&mut row);
        out.extend(row.iter().map(|k| k.index));
        left = rest;
    }
    out.extend((0..items.len()).filter(|&i| !items[i].rect.is_valid()));
    out
}

/// Valid indices only, in the order asked for; `None` if a stacking slice has the wrong length.
///
/// ```
/// use pdfcer_align::{Fill, Item, Order, Rect, ordered};
/// let items = [Item::new(Rect::new(0.0, 0.0, 1.0, 1.0)); 2];
/// assert_eq!(ordered(&items, Order::Stacking(&[7, 3]), Fill::ByRow), Some(vec![1, 0]));
/// assert_eq!(ordered(&items, Order::Stacking(&[7]), Fill::ByRow), None);
/// ```
pub fn ordered(items: &[Item], order: Order<'_>, fill: Fill) -> Option<Vec<usize>> {
    let mut valid = valid_indices(items);
    match order {
        Order::Selection => {}
        Order::Stacking(z) if z.len() != items.len() => return None,
        Order::Stacking(z) => valid.sort_by_key(|&i| (z[i], i)),
        Order::Spatial => {
            let count = valid.len();
            valid = spatial_order(items, fill);
            valid.truncate(count);
        }
    }
    Some(valid)
}
