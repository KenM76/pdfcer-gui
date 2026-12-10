//! Lining objects up with a reference.

use crate::geom::{Axis, Item, Move, Point, Rect, Spot, bounds};
use crate::util::{text_anchors, valid_indices};

/// Where an object goes relative to the reference, on one axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    /// Left edges or tops meet.
    Start,
    /// Centres meet.
    Mid,
    /// Right edges or bottoms meet.
    End,
    /// Just left of, or above, the reference.
    Before,
    /// Just right of, or below, the reference.
    After,
}

/// What the others line up with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Reference {
    /// The first selected item.
    First,
    /// The last selected item.
    Last,
    /// The item of largest area; ties by `w + h`, then lowest index.
    Biggest,
    /// The item of smallest area; ties by `w + h`, then lowest index.
    Smallest,
    /// The page box.
    Page,
    /// The box of everything on the page.
    Drawing,
    /// The union of the selected boxes.
    #[default]
    Selection,
}

impl Reference {
    /// True when the reference is one of the items, which then never moves.
    ///
    /// ```
    /// use pdfcer_align::Reference;
    /// assert!(Reference::First.is_item());
    /// assert!(!Reference::Page.is_item());
    /// ```
    pub fn is_item(self) -> bool {
        matches!(
            self,
            Self::First | Self::Last | Self::Biggest | Self::Smallest
        )
    }
}

/// Boxes for the area references. An absent or invalid one makes its alignment a no-op.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Areas {
    /// The page box.
    pub page: Option<Rect>,
    /// The box of everything on the page.
    pub drawing: Option<Rect>,
}

/// What [`align`] does. The default moves nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AlignOptions {
    /// Instruction across; `None` leaves x alone.
    pub x: Option<Place>,
    /// Instruction down; `None` leaves y alone.
    pub y: Option<Place>,
    /// What to line up with.
    pub reference: Reference,
    /// Move everything but the reference item as one piece.
    pub as_group: bool,
}

/// Picks the reference among `candidates`, given in selection order.
fn pick(items: &[Item], mut candidates: Vec<usize>, r: Reference) -> Option<usize> {
    let by_size = |a: usize, b: usize| {
        let (ra, rb) = (items[a].rect, items[b].rect);
        let area = (ra.width() * ra.height()).total_cmp(&(rb.width() * rb.height()));
        area.then((ra.width() + ra.height()).total_cmp(&(rb.width() + rb.height())))
    };
    if matches!(r, Reference::Biggest | Reference::Smallest) {
        candidates.retain(|&i| items[i].rect.is_valid());
    }
    let each = candidates.iter().copied();
    match r {
        Reference::First => candidates.first().copied(),
        Reference::Last => candidates.last().copied(),
        Reference::Biggest => each.reduce(|a, b| if by_size(b, a).is_gt() { b } else { a }),
        Reference::Smallest => each.min_by(|&a, &b| by_size(a, b)),
        Reference::Page | Reference::Drawing | Reference::Selection => None,
    }
}

/// Index of the valid item that `r` names; `None` for an area reference or no valid items.
///
/// ```
/// use pdfcer_align::{Item, Rect, Reference, reference_item};
/// let items = [Item::new(Rect::new(0.0, 0.0, 1.0, 1.0)), Item::new(Rect::new(0.0, 0.0, 9.0, 9.0))];
/// assert_eq!(reference_item(&items, Reference::Biggest), Some(1));
/// assert_eq!(reference_item(&items, Reference::Page), None);
/// ```
pub fn reference_item(items: &[Item], r: Reference) -> Option<usize> {
    pick(items, valid_indices(items), r)
}

/// The box that `r` names; `None` when there is no valid one.
///
/// ```
/// use pdfcer_align::{Areas, Item, Rect, Reference, reference_rect};
/// let items = [Item::new(Rect::new(0.0, 0.0, 1.0, 1.0))];
/// let found = reference_rect(&items, Reference::Selection, &Areas::default());
/// assert_eq!(found, Some(items[0].rect));
/// ```
pub fn reference_rect(items: &[Item], r: Reference, areas: &Areas) -> Option<Rect> {
    match r {
        Reference::Page => areas.page.filter(|b| b.is_valid()),
        Reference::Drawing => areas.drawing.filter(|b| b.is_valid()),
        Reference::Selection => bounds(items),
        _ => reference_item(items, r).map(|i| items[i].rect),
    }
}

/// How far `b` moves along `a` to satisfy `place` against `reference`.
fn delta(b: Rect, reference: Rect, a: Axis, place: Option<Place>) -> f64 {
    let ((lo, hi), (rlo, rhi)) = (b.range(a), reference.range(a));
    match place {
        None => 0.0,
        Some(Place::Start) => rlo - lo,
        Some(Place::Mid) => reference.spot(a, Spot::Mid) - b.spot(a, Spot::Mid),
        Some(Place::End) => rhi - hi,
        Some(Place::Before) => rlo - hi,
        Some(Place::After) => rhi - lo,
    }
}

/// Lines items up with the reference. A reference item never moves; with `as_group` the rest keep
/// their arrangement. No reference box means no moves.
///
/// ```
/// use pdfcer_align::{AlignOptions, Areas, Item, Place, Rect, Reference, align};
/// let items = [Item::new(Rect::new(0.0, 0.0, 10.0, 10.0)), Item::new(Rect::new(20.0, 5.0, 50.0, 25.0))];
/// let o = AlignOptions { x: Some(Place::Start), reference: Reference::First, ..Default::default() };
/// let moves = align(&items, &o, &Areas::default());
/// assert_eq!((moves[1].dx, moves[1].dy), (-20.0, 0.0));
/// ```
pub fn align(items: &[Item], o: &AlignOptions, areas: &Areas) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let Some(reference) = reference_rect(items, o.reference, areas) else {
        return out;
    };
    let fixed = reference_item(items, o.reference);
    let mut movers = valid_indices(items);
    movers.retain(|&i| Some(i) != fixed);
    let group = movers.iter().map(|&i| items[i].rect).reduce(Rect::union);
    for i in movers {
        let b = group.filter(|_| o.as_group).unwrap_or(items[i].rect);
        out[i] = Move {
            dx: delta(b, reference, Axis::X, o.x),
            dy: delta(b, reference, Axis::Y, o.y),
        };
    }
    out
}

/// The coordinate text anchors line up on.
fn text_target(
    items: &[Item],
    anchors: &[(usize, Point)],
    axis: Axis,
    r: Reference,
) -> Option<f64> {
    if r.is_item() {
        let chosen = pick(items, anchors.iter().map(|&(i, _)| i).collect(), r)?;
        return items[chosen].text.map(|p| p.along(axis));
    }
    let coords = anchors.iter().map(|&(_, p)| p.along(axis));
    match axis {
        Axis::X => coords.reduce(f64::min),
        Axis::Y => coords.reduce(f64::max),
    }
}

/// Makes text anchors share an x (`Axis::X`) or baselines share a y (`Axis::Y`).
///
/// Items without a valid anchor stay put. Area references use the leftmost anchor or the lowest
/// baseline.
///
/// ```
/// use pdfcer_align::{Axis, Item, Point, Rect, Reference, align_text};
/// let mut a = Item::new(Rect::new(0.0, 0.0, 10.0, 10.0));
/// let mut b = a;
/// a.text = Some(Point::new(0.0, 10.0));
/// b.text = Some(Point::new(9.0, 16.0));
/// assert_eq!(align_text(&[a, b], Axis::Y, Reference::First)[1].dy, -6.0);
/// ```
pub fn align_text(items: &[Item], axis: Axis, r: Reference) -> Vec<Move> {
    let mut out = vec![Move::ZERO; items.len()];
    let anchors = text_anchors(items);
    if let Some(target) = text_target(items, &anchors, axis, r) {
        for (i, p) in anchors {
            out[i] = Move::along(axis, target - p.along(axis));
        }
    }
    out
}
