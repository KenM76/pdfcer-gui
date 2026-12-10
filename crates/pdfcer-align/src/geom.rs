//! Points, boxes, moves and the axis abstraction.

/// Largest coordinate magnitude, in points, accepted as valid.
const COORD_LIMIT: f64 = 1e8;

fn coord_ok(v: f64) -> bool {
    v.is_finite() && v.abs() <= COORD_LIMIT
}

/// A position in points; y grows downward.
///
/// ```
/// use pdfcer_align::{Axis, Point};
/// let p = Point::new(3.0, 4.0);
/// assert!(p.is_valid());
/// assert_eq!(p.along(Axis::Y), 4.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Distance rightward.
    pub x: f64,
    /// Distance downward.
    pub y: f64,
}

/// An axis-aligned box in points. Zero width or height is legal.
///
/// ```
/// use pdfcer_align::{Axis, Move, Point, Rect, Spot};
/// let r = Rect::new(0.0, 0.0, 10.0, 20.0);
/// assert_eq!(r.center(), Point::new(5.0, 10.0));
/// assert_eq!(r.spot(Axis::Y, Spot::End), 20.0);
/// assert_eq!(r.moved(Move::along(Axis::X, 2.0)).range(Axis::X), (2.0, 12.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x0: f64,
    /// Top edge.
    pub y0: f64,
    /// Right edge.
    pub x1: f64,
    /// Bottom edge.
    pub y1: f64,
}

/// A displacement in points, to be added to a position. The default is zero.
///
/// ```
/// use pdfcer_align::{Axis, Move};
/// assert_eq!(Move::along(Axis::Y, 3.0), Move { dx: 0.0, dy: 3.0 });
/// assert!(Move::ZERO.is_zero());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Move {
    /// Rightward displacement.
    pub dx: f64,
    /// Downward displacement.
    pub dy: f64,
}

/// A direction of measurement.
///
/// ```
/// assert_eq!(pdfcer_align::Axis::X.other(), pdfcer_align::Axis::Y);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Axis {
    /// Left to right.
    X,
    /// Top to bottom.
    Y,
}

/// A place on an interval.
///
/// ```
/// assert_eq!(pdfcer_align::Spot::Mid.fraction(), 0.5);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spot {
    /// The low end: left or top.
    Start,
    /// The middle.
    Mid,
    /// The high end: right or bottom.
    End,
}

impl Point {
    /// Makes a point.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// True when both coordinates are finite and at most `1e8` in magnitude.
    pub fn is_valid(self) -> bool {
        coord_ok(self.x) && coord_ok(self.y)
    }

    /// The coordinate on `a`.
    pub fn along(self, a: Axis) -> f64 {
        match a {
            Axis::X => self.x,
            Axis::Y => self.y,
        }
    }
}

impl Rect {
    /// Makes a box from its left, top, right and bottom edges, unchecked.
    pub const fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Self {
        Self { x0, y0, x1, y1 }
    }

    /// True when every edge is finite, at most `1e8` in magnitude, and not inverted.
    pub fn is_valid(self) -> bool {
        let edges = [self.x0, self.y0, self.x1, self.y1];
        edges.into_iter().all(coord_ok) && self.x0 <= self.x1 && self.y0 <= self.y1
    }

    /// `x1 - x0`.
    pub fn width(self) -> f64 {
        self.x1 - self.x0
    }

    /// `y1 - y0`.
    pub fn height(self) -> f64 {
        self.y1 - self.y0
    }

    /// The middle of the box.
    pub fn center(self) -> Point {
        Point::new(self.spot(Axis::X, Spot::Mid), self.spot(Axis::Y, Spot::Mid))
    }

    /// The `(low, high)` interval on `a`.
    pub fn range(self, a: Axis) -> (f64, f64) {
        match a {
            Axis::X => (self.x0, self.x1),
            Axis::Y => (self.y0, self.y1),
        }
    }

    /// The coordinate of `s` on `a`.
    pub fn spot(self, a: Axis, s: Spot) -> f64 {
        let (lo, hi) = self.range(a);
        match s {
            Spot::Start => lo,
            Spot::Mid => (lo + hi) / 2.0,
            Spot::End => hi,
        }
    }

    /// The smallest box holding both.
    pub fn union(self, o: Rect) -> Rect {
        Rect::new(
            self.x0.min(o.x0),
            self.y0.min(o.y0),
            self.x1.max(o.x1),
            self.y1.max(o.y1),
        )
    }

    /// The box displaced by `m`.
    pub fn moved(self, m: Move) -> Rect {
        Rect::new(
            self.x0 + m.dx,
            self.y0 + m.dy,
            self.x1 + m.dx,
            self.y1 + m.dy,
        )
    }

    /// The extent on `a`.
    pub(crate) fn size(self, a: Axis) -> f64 {
        let (lo, hi) = self.range(a);
        hi - lo
    }
}

impl Move {
    /// No displacement.
    pub const ZERO: Move = Move { dx: 0.0, dy: 0.0 };

    /// A displacement of `d` on `a` only.
    pub fn along(a: Axis, d: f64) -> Move {
        match a {
            Axis::X => Move { dx: d, dy: 0.0 },
            Axis::Y => Move { dx: 0.0, dy: d },
        }
    }

    /// True when both parts are exactly zero.
    pub fn is_zero(self) -> bool {
        self.dx == 0.0 && self.dy == 0.0
    }

    /// The sum of two displacements.
    pub(crate) fn plus(self, o: Move) -> Move {
        Move {
            dx: self.dx + o.dx,
            dy: self.dy + o.dy,
        }
    }

    /// The displacement from `from` to `to`.
    pub(crate) fn between(from: Point, to: Point) -> Move {
        Move {
            dx: to.x - from.x,
            dy: to.y - from.y,
        }
    }
}

impl Axis {
    /// The perpendicular axis.
    pub fn other(self) -> Axis {
        match self {
            Axis::X => Axis::Y,
            Axis::Y => Axis::X,
        }
    }
}

impl Spot {
    /// How far along the interval the spot lies: 0, 0.5 or 1.
    pub fn fraction(self) -> f64 {
        match self {
            Spot::Start => 0.0,
            Spot::Mid => 0.5,
            Spot::End => 1.0,
        }
    }
}

/// One selected object.
///
/// ```
/// use pdfcer_align::{Item, Rect};
/// assert_eq!(Item::new(Rect::new(0.0, 0.0, 1.0, 1.0)).text, None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    /// The object's bounding box.
    pub rect: Rect,
    /// The text's anchor on its baseline, when the object is text.
    pub text: Option<Point>,
}

impl Item {
    /// An object without a text anchor.
    pub const fn new(rect: Rect) -> Self {
        Self { rect, text: None }
    }
}

/// The union of all valid boxes; `None` when there are none.
///
/// ```
/// use pdfcer_align::{Item, Rect, bounds};
/// let items = [Item::new(Rect::new(0.0, 0.0, 1.0, 1.0)), Item::new(Rect::new(4.0, 2.0, 5.0, 3.0))];
/// assert_eq!(bounds(&items), Some(Rect::new(0.0, 0.0, 5.0, 3.0)));
/// assert_eq!(bounds(&[]), None);
/// ```
pub fn bounds(items: &[Item]) -> Option<Rect> {
    let rects = items.iter().map(|i| i.rect);
    rects.filter(|r| r.is_valid()).reduce(Rect::union)
}
