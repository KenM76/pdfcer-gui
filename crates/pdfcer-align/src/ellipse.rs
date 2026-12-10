//! Ellipses, and recognising one from a Bezier path.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};

use crate::geom::{Move, Point};
use crate::util::TINY;

/// An ellipse. Angles are radians, clockwise on screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse {
    /// Its centre.
    pub center: Point,
    /// Radius along its own horizontal, in points.
    pub rx: f64,
    /// Radius along its own vertical, in points.
    pub ry: f64,
    /// How far its own horizontal is turned.
    pub rotation: f64,
}

/// Turns a vector clockwise on screen by `angle`.
fn turned(x: f64, y: f64, angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

fn finite(p: Point) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

impl Ellipse {
    /// True when everything is finite and neither radius is negative.
    ///
    /// ```
    /// use pdfcer_align::{Ellipse, Point};
    /// let e = Ellipse { center: Point::new(0.0, 0.0), rx: 2.0, ry: -1.0, rotation: 0.0 };
    /// assert!(!e.is_valid());
    /// ```
    pub fn is_valid(&self) -> bool {
        let numbers = [self.rx, self.ry, self.rotation];
        finite(self.center)
            && numbers.into_iter().all(f64::is_finite)
            && self.rx >= 0.0
            && self.ry >= 0.0
    }

    /// The point at parameter `t`: 0 is its own right, increasing clockwise on screen.
    ///
    /// Where that is not finite, the centre; the origin if the centre is not finite either.
    ///
    /// ```
    /// use pdfcer_align::{Ellipse, Point};
    /// let e = Ellipse { center: Point::new(1.0, 1.0), rx: 2.0, ry: 1.0, rotation: 0.0 };
    /// assert_eq!(e.point_at(0.0), Point::new(3.0, 1.0));
    /// ```
    pub fn point_at(&self, t: f64) -> Point {
        let (x, y) = turned(self.rx * t.cos(), self.ry * t.sin(), self.rotation);
        let on_curve = Point::new(self.center.x + x, self.center.y + y);
        let found = [on_curve, self.center].into_iter().find(|&p| finite(p));
        found.unwrap_or(Point::new(0.0, 0.0))
    }

    /// Direction of the outward normal at `t`, in radians; `None` if it has no length.
    ///
    /// ```
    /// use pdfcer_align::{Ellipse, Point};
    /// let e = Ellipse { center: Point::new(0.0, 0.0), rx: 2.0, ry: 1.0, rotation: 0.0 };
    /// assert_eq!(e.normal_angle(0.0), Some(0.0));
    /// ```
    pub fn normal_angle(&self, t: f64) -> Option<f64> {
        let (x, y) = turned(self.ry * t.cos(), self.rx * t.sin(), self.rotation);
        let len = x.hypot(y);
        (len.is_finite() && len >= TINY).then(|| y.atan2(x))
    }
}

/// One anchor of a path, with absolute handle positions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathAnchor {
    /// The anchor itself.
    pub point: Point,
    /// The handle of the segment arriving.
    pub handle_in: Point,
    /// The handle of the segment leaving.
    pub handle_out: Point,
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// The larger side of the points' bounding box.
fn span(points: [Point; 4]) -> f64 {
    let side = |coords: [f64; 4]| {
        coords.into_iter().fold(f64::NEG_INFINITY, f64::max)
            - coords.into_iter().fold(f64::INFINITY, f64::min)
    };
    side(points.map(|p| p.x)).max(side(points.map(|p| p.y)))
}

/// The path's four anchors, a repeated closing one folded into the first, and the tolerance.
fn four_anchors(anchors: &[PathAnchor]) -> Option<([PathAnchor; 4], f64)> {
    let mut four: [PathAnchor; 4] = anchors.get(..4)?.try_into().ok()?;
    let size = span(four.map(|a| a.point));
    if size.is_nan() || size <= 1e-6 {
        return None;
    }
    let tol = 0.01 * size;
    match anchors {
        [_, _, _, _] => {}
        [first, _, _, _, last] if distance(first.point, last.point) <= tol => {
            four[0].handle_in = last.handle_in;
        }
        _ => return None,
    }
    Some((four, tol))
}

/// True when every handle sits where a quarter-ellipse's would.
fn handles_fit(four: &[PathAnchor; 4], center: Point, tol: f64) -> bool {
    let kappa = 4.0 * (SQRT_2 - 1.0) / 3.0;
    (0..4).all(|i| {
        let (a, next) = (four[i], four[(i + 1) % 4].point);
        let d = Move::between(center, next);
        let at = |k: f64| Point::new(a.point.x + k * d.dx, a.point.y + k * d.dy);
        distance(a.handle_out, at(kappa)) <= tol && distance(a.handle_in, at(-kappa)) <= tol
    })
}

/// The ellipse with conjugate half-diameters `a` and `b`, rotation within (-45, 45] degrees.
fn from_conjugates(center: Point, a: Move, b: Move) -> Ellipse {
    let p = a.dx * a.dx + b.dx * b.dx;
    let q = a.dx * a.dy + b.dx * b.dy;
    let r = a.dy * a.dy + b.dy * b.dy;
    let m = (p + r) / 2.0;
    let k = ((p - r) / 2.0).hypot(q);
    let (major, minor) = ((m + k).sqrt(), (m - k).max(0.0).sqrt());
    let angle = if k <= 1e-9 * m {
        0.0
    } else {
        0.5 * (2.0 * q).atan2(p - r)
    };
    let (rx, ry, rotation) = if angle > FRAC_PI_4 {
        (minor, major, angle - FRAC_PI_2)
    } else if angle <= -FRAC_PI_4 {
        (minor, major, angle + FRAC_PI_2)
    } else {
        (major, minor, angle)
    };
    Ellipse {
        center,
        rx,
        ry,
        rotation,
    }
}

/// Recognises the ellipse drawn by a closed path of four Bezier quarters, within 1% of its size.
///
/// A fifth anchor repeating the first is accepted. Either winding and any rotation, stretch or
/// shear is recognised. `None` for anything else, or a radius below `1e-6`.
///
/// ```
/// use pdfcer_align::{PathAnchor, Point, ellipse_from_anchors};
/// let k = 0.5522847498;
/// let anchor = |x: f64, y: f64| PathAnchor {
///     point: Point::new(x, y),
///     handle_in: Point::new(x + k * y, y - k * x),
///     handle_out: Point::new(x - k * y, y + k * x),
/// };
/// let circle = [anchor(1.0, 0.0), anchor(0.0, 1.0), anchor(-1.0, 0.0), anchor(0.0, -1.0)];
/// let e = ellipse_from_anchors(&circle).expect("a circle");
/// assert!((e.rx - 1.0).abs() < 1e-9 && (e.ry - 1.0).abs() < 1e-9);
/// ```
pub fn ellipse_from_anchors(anchors: &[PathAnchor]) -> Option<Ellipse> {
    let mut points = anchors
        .iter()
        .flat_map(|a| [a.point, a.handle_in, a.handle_out]);
    if !points.all(finite) {
        return None;
    }
    let (four, tol) = four_anchors(anchors)?;
    let p = four.map(|a| a.point);
    let center = Point::new(
        p.iter().map(|p| p.x).sum::<f64>() / 4.0,
        p.iter().map(|p| p.y).sum::<f64>() / 4.0,
    );
    let twice = Point::new(2.0 * center.x, 2.0 * center.y);
    let balanced = |a: Point, b: Point| distance(Point::new(a.x + b.x, a.y + b.y), twice) <= tol;
    if !(balanced(p[0], p[2]) && balanced(p[1], p[3]) && handles_fit(&four, center, tol)) {
        return None;
    }
    let e = from_conjugates(
        center,
        Move::between(center, p[0]),
        Move::between(center, p[1]),
    );
    (e.is_valid() && e.rx >= 1e-6 && e.ry >= 1e-6).then_some(e)
}
