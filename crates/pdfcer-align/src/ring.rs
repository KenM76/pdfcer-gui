//! Arranging items around an ellipse.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::ellipse::Ellipse;
use crate::geom::{Axis, Item, Move, Point, Spot};
use crate::order::{Fill, Order, ordered};
use crate::util::TINY;

const STEPS: usize = 1024;

/// Which point of an item lands on the curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GripPoint {
    /// A spot of its box.
    Box {
        /// Across.
        x: Spot,
        /// Down.
        y: Spot,
    },
    /// Its text anchor, or the middle of its box if it has none.
    TextAnchor,
}

/// What [`arrange_ring`] does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingOptions {
    /// The curve.
    pub ellipse: Ellipse,
    /// Where the first item goes, radians; 0 is the ellipse's own right.
    pub start: f64,
    /// How far round to go, radians, clockwise when positive; clamped to one turn. On a full turn
    /// the end is not reused, otherwise the last item sits on it.
    pub sweep: f64,
    /// Which point of an item lands on the curve.
    pub grip: GripPoint,
    /// Turn items so their tops face outward.
    pub follow: bool,
}

/// Turn the item by `turn` radians (clockwise) about `pivot`, then apply `shift`.
/// All zero means leave it alone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// The fixed point of the turn, before the shift.
    pub pivot: Point,
    /// In radians, within (-pi, pi].
    pub turn: f64,
    /// Displacement applied after the turn.
    pub shift: Move,
}

impl Placement {
    const ZERO: Placement = Placement {
        pivot: Point::new(0.0, 0.0),
        turn: 0.0,
        shift: Move::ZERO,
    };
}

/// Cumulative chord lengths along the arc.
struct ArcTable {
    start: f64,
    sweep: f64,
    lengths: Vec<f64>,
}

impl ArcTable {
    fn new(e: &Ellipse, start: f64, sweep: f64) -> Self {
        let mut lengths = Vec::with_capacity(STEPS + 1);
        let (mut total, mut last) = (0.0, e.point_at(start));
        lengths.push(0.0);
        for j in 1..=STEPS {
            let p = e.point_at(start + sweep * j as f64 / STEPS as f64);
            total += (p.x - last.x).hypot(p.y - last.y);
            lengths.push(total);
            last = p;
        }
        Self {
            start,
            sweep,
            lengths,
        }
    }

    /// The curve parameter at `share` (0 to 1) of the arc's length.
    fn parameter_at(&self, share: f64) -> f64 {
        let total = self.lengths[STEPS];
        if share <= 0.0 {
            return self.start;
        }
        if share >= 1.0 || total < TINY {
            return self.start + share.min(1.0) * self.sweep;
        }
        let target = share * total;
        let j = self.lengths.partition_point(|&c| c < target);
        let j = j.clamp(1, STEPS);
        let (lo, hi) = (self.lengths[j - 1], self.lengths[j]);
        let within = if hi > lo {
            (target - lo) / (hi - lo)
        } else {
            0.0
        };
        self.start + self.sweep * ((j - 1) as f64 + within) / STEPS as f64
    }
}

fn grip_point(item: &Item, grip: GripPoint) -> Point {
    match grip {
        GripPoint::Box { x, y } => {
            Point::new(item.rect.spot(Axis::X, x), item.rect.spot(Axis::Y, y))
        }
        GripPoint::TextAnchor => {
            let anchor = item.text.filter(|p| p.is_valid());
            anchor.unwrap_or_else(|| item.rect.center())
        }
    }
}

/// The turn that faces an item's top along the outward normal at `t`.
fn turn_at(e: &Ellipse, t: f64) -> f64 {
    let turn = e.normal_angle(t).map_or(0.0, |normal| normal + FRAC_PI_2);
    if turn > PI { turn - TAU } else { turn }
}

/// Places items around an ellipse at equal distances along the curve.
///
/// A bad stacking slice, setting or ellipse leaves everything alone, as does an invalid item.
///
/// ```
/// use pdfcer_align::{Ellipse, GripPoint, Item, Order, Point, Rect, RingOptions, Spot, arrange_ring};
/// let items = [Item::new(Rect::new(0.0, 0.0, 0.0, 0.0)); 4];
/// let o = RingOptions {
///     ellipse: Ellipse { center: Point::new(0.0, 0.0), rx: 100.0, ry: 100.0, rotation: 0.0 },
///     start: 0.0,
///     sweep: std::f64::consts::TAU,
///     grip: GripPoint::Box { x: Spot::Mid, y: Spot::Mid },
///     follow: false,
/// };
/// let placed = arrange_ring(&items, Order::Selection, &o);
/// assert!((placed[1].shift.dy - 100.0).abs() < 1e-9);
/// ```
pub fn arrange_ring(items: &[Item], order: Order<'_>, o: &RingOptions) -> Vec<Placement> {
    let mut out = vec![Placement::ZERO; items.len()];
    let Some(sequence) = ordered(items, order, Fill::ByRow) else {
        return out;
    };
    if !(o.ellipse.is_valid() && o.start.is_finite() && o.sweep.is_finite()) {
        return out;
    }
    let sweep = o.sweep.clamp(-TAU, TAU);
    let full = sweep.abs() >= TAU - 1e-9;
    let n = sequence.len();
    let divisions = if full { n } else { n.saturating_sub(1) }.max(1);
    let table = ArcTable::new(&o.ellipse, o.start, sweep);
    for (k, i) in sequence.into_iter().enumerate() {
        let t = table.parameter_at(k as f64 / divisions as f64);
        let pivot = grip_point(&items[i], o.grip);
        out[i] = Placement {
            pivot,
            turn: if o.follow {
                turn_at(&o.ellipse, t)
            } else {
                0.0
            },
            shift: Move::between(pivot, o.ellipse.point_at(t)),
        };
    }
    let finite = |p: &Placement| {
        [p.turn, p.shift.dx, p.shift.dy]
            .iter()
            .all(|v| v.is_finite())
    };
    if !out.iter().all(finite) {
        out.fill(Placement::ZERO);
    }
    out
}
