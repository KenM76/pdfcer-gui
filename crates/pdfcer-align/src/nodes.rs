//! Lining up and spacing path points.

use crate::geom::{Axis, Move, Point};
use crate::util::{Key, even_steps, valid_points};

/// The coordinate points line up on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PointTarget {
    /// The first picked.
    First,
    /// The last picked.
    Last,
    /// The leftmost or topmost.
    Min,
    /// Halfway between the lowest and highest.
    #[default]
    Middle,
    /// The rightmost or bottommost.
    Max,
}

/// Puts points on one line: equal y for `Axis::Y`, equal x for `Axis::X`. Needs two.
///
/// ```
/// use pdfcer_align::{Axis, Point, PointTarget, line_up_points};
/// let points = [0.0, 4.0, 10.0].map(|y| Point::new(0.0, y));
/// assert_eq!(line_up_points(&points, Axis::Y, PointTarget::Middle)[0].dy, 5.0);
/// ```
pub fn line_up_points(points: &[Point], axis: Axis, to: PointTarget) -> Vec<Move> {
    let mut out = vec![Move::ZERO; points.len()];
    let valid = valid_points(points);
    if valid.len() < 2 {
        return out;
    }
    let coords: Vec<f64> = valid.iter().map(|(_, p)| p.along(axis)).collect();
    let min = coords.iter().copied().fold(f64::INFINITY, f64::min);
    let max = coords.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let target = match to {
        PointTarget::First => coords[0],
        PointTarget::Last => coords[coords.len() - 1],
        PointTarget::Min => min,
        PointTarget::Middle => (min + max) / 2.0,
        PointTarget::Max => max,
    };
    for ((i, _), c) in valid.into_iter().zip(coords) {
        out[i] = Move::along(axis, target - c);
    }
    out
}

/// Spaces points evenly along `axis`; the outermost stay. Needs three.
///
/// ```
/// use pdfcer_align::{Axis, Point, space_points};
/// let points = [0.0, 1.0, 10.0].map(|x| Point::new(x, 0.0));
/// assert_eq!(space_points(&points, Axis::X)[1].dx, 4.0);
/// ```
pub fn space_points(points: &[Point], axis: Axis) -> Vec<Move> {
    let valid = valid_points(points).into_iter();
    let keys = valid.map(|(i, p)| Key::of_point(p, axis, i)).collect();
    even_steps(points.len(), keys, axis)
}
