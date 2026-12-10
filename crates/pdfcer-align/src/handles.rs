//! The on-canvas line-up handles. Boxes and pointers are in screen pixels.

use crate::align::{AlignOptions, Place, Reference};
use crate::geom::{Axis, Point, Rect, Spot};

/// What clicking the selection edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CanvasMode {
    /// Move and resize.
    #[default]
    Transform,
    /// Turn.
    Rotate,
    /// Line up.
    LineUp,
}

impl CanvasMode {
    /// The mode after a plain click on the selection. Line-up needs two selected objects; rotate
    /// needs an app that has it.
    ///
    /// ```
    /// use pdfcer_align::CanvasMode;
    /// assert_eq!(CanvasMode::Transform.next(2, false), CanvasMode::LineUp);
    /// assert_eq!(CanvasMode::Rotate.next(1, true), CanvasMode::Transform);
    /// ```
    pub fn next(self, selected: usize, has_rotate: bool) -> CanvasMode {
        match self {
            Self::Transform if has_rotate => Self::Rotate,
            Self::Transform | Self::Rotate if selected >= 2 => Self::LineUp,
            _ => Self::Transform,
        }
    }
}

/// One of the nine handles on the selection box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HandleSpot {
    /// Top-left corner.
    TopLeft,
    /// Middle of the top edge.
    Top,
    /// Top-right corner.
    TopRight,
    /// Middle of the right edge.
    Right,
    /// Bottom-right corner.
    BottomRight,
    /// Middle of the bottom edge.
    Bottom,
    /// Bottom-left corner.
    BottomLeft,
    /// Middle of the left edge.
    Left,
    /// Centre.
    Center,
}

impl HandleSpot {
    /// Every handle, in tie-breaking order.
    pub const ALL: [HandleSpot; 9] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::Right,
        Self::BottomRight,
        Self::Bottom,
        Self::BottomLeft,
        Self::Left,
        Self::Center,
    ];

    /// Where the handle sits across and down the box.
    fn spots(self) -> (Spot, Spot) {
        let x = match self {
            Self::TopLeft | Self::Left | Self::BottomLeft => Spot::Start,
            Self::Top | Self::Center | Self::Bottom => Spot::Mid,
            Self::TopRight | Self::Right | Self::BottomRight => Spot::End,
        };
        let y = match self {
            Self::TopLeft | Self::Top | Self::TopRight => Spot::Start,
            Self::Left | Self::Center | Self::Right => Spot::Mid,
            Self::BottomLeft | Self::Bottom | Self::BottomRight => Spot::End,
        };
        (x, y)
    }

    /// The handle's position on `r`.
    ///
    /// ```
    /// use pdfcer_align::{HandleSpot, Point, Rect};
    /// let r = Rect::new(0.0, 0.0, 10.0, 20.0);
    /// assert_eq!(HandleSpot::Right.position(r), Point::new(10.0, 10.0));
    /// ```
    pub fn position(self, r: Rect) -> Point {
        let (x, y) = self.spots();
        Point::new(r.spot(Axis::X, x), r.spot(Axis::Y, y))
    }

    /// Align options for a click, or a Shift-click when `shift`.
    ///
    /// Substitutes [`Reference::First`] for an area reference when Shift puts objects beside it.
    ///
    /// ```
    /// use pdfcer_align::{HandleSpot, Place, Reference};
    /// let o = HandleSpot::Left.options(true, Reference::Selection, false);
    /// assert_eq!((o.x, o.y, o.reference), (Some(Place::Before), None, Reference::First));
    /// ```
    pub fn options(self, shift: bool, reference: Reference, as_group: bool) -> AlignOptions {
        if self == Self::Center {
            return AlignOptions {
                x: Some(Place::Mid),
                y: (!shift).then_some(Place::Mid),
                reference,
                as_group,
            };
        }
        let place = |s: Spot| match (s, shift) {
            (Spot::Start, false) => Some(Place::Start),
            (Spot::Start, true) => Some(Place::Before),
            (Spot::Mid, _) => None,
            (Spot::End, false) => Some(Place::End),
            (Spot::End, true) => Some(Place::After),
        };
        let (x, y) = self.spots();
        let substitute = shift && !reference.is_item();
        AlignOptions {
            x: place(x),
            y: place(y),
            reference: if substitute {
                Reference::First
            } else {
                reference
            },
            as_group,
        }
    }
}

/// Smallest side, in pixels, of the box handles are placed on.
pub const HANDLE_MIN_SPAN: f64 = 60.0;

/// How near the pointer must be to a handle, in pixels.
pub const HANDLE_HIT_RADIUS: f64 = 10.0;

/// The box handles sit on: the selection box in screen pixels, with any side shorter than
/// [`HANDLE_MIN_SPAN`] grown about its centre. An invalid box is returned unchanged.
///
/// ```
/// use pdfcer_align::{Rect, handle_box};
/// let grown = handle_box(Rect::new(0.0, 0.0, 100.0, 20.0));
/// assert_eq!(grown, Rect::new(0.0, -20.0, 100.0, 40.0));
/// ```
pub fn handle_box(screen: Rect) -> Rect {
    if !screen.is_valid() {
        return screen;
    }
    let grow_x = (HANDLE_MIN_SPAN - screen.width()).max(0.0) / 2.0;
    let grow_y = (HANDLE_MIN_SPAN - screen.height()).max(0.0) / 2.0;
    Rect::new(
        screen.x0 - grow_x,
        screen.y0 - grow_y,
        screen.x1 + grow_x,
        screen.y1 + grow_y,
    )
}

/// The nearest handle within [`HANDLE_HIT_RADIUS`] of the pointer, given the selection box in
/// screen pixels. `None` for an invalid box or pointer.
///
/// ```
/// use pdfcer_align::{HandleSpot, Point, Rect, hit_handle};
/// let hit = hit_handle(Rect::new(0.0, 0.0, 100.0, 100.0), Point::new(3.0, 4.0));
/// assert_eq!(hit, Some(HandleSpot::TopLeft));
/// ```
pub fn hit_handle(screen: Rect, pointer: Point) -> Option<HandleSpot> {
    if !(screen.is_valid() && pointer.is_valid()) {
        return None;
    }
    let placed = handle_box(screen);
    let distance = |h: HandleSpot| {
        let p = h.position(placed);
        (p.x - pointer.x).hypot(p.y - pointer.y)
    };
    HandleSpot::ALL
        .into_iter()
        .filter(|&h| distance(h) <= HANDLE_HIT_RADIUS)
        .reduce(|best, h| {
            if distance(h) < distance(best) {
                h
            } else {
                best
            }
        })
}
