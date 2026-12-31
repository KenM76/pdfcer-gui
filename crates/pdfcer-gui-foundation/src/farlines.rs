//! Lines and boxes on screen whose ends may be far outside the window.
//!
//! Contract: positions come in as `f64` window coordinates and go out as the
//! `f32` ones `egui` takes. An `f32` a million points out is only good to a
//! sixteenth of a point, and a line drawn to such an end passes the window in
//! the wrong place; so ends are moved along their own line to within
//! [`REACH`], where an `f32` is good to 1/256 point. Nothing inside the window
//! moves.

use egui::{Pos2, Rect, Shape, Stroke, pos2};

/// How far from the window's origin an end may lie. Larger than any window.
pub const REACH: f64 = 65_536.0;

/// How far past the clip dashes are laid, so no cut end shows.
const DASH_MARGIN: f32 = 16.0;

/// A position in the window, unrounded.
pub type At = (f64, f64);

/// The part of `a`–`b` inside `lo`..`hi`, as fractions of its length.
fn within(a: At, b: At, lo: At, hi: At) -> Option<(f64, f64)> {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (start, end, lo, hi) in [(a.0, b.0, lo.0, hi.0), (a.1, b.1, lo.1, hi.1)] {
        let d = end - start;
        if d == 0.0 {
            if start < lo || start > hi {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((lo - start) / d, (hi - start) / d);
        from = from.max(t0.min(t1));
        to = to.min(t0.max(t1));
    }
    (from <= to).then_some((from, to))
}

/// The point `t` of the way along `a`–`b`; exact at both ends.
fn along(a: At, b: At, t: f64) -> At {
    if t >= 1.0 {
        return b;
    }
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn narrowed(p: At) -> Pos2 {
    pos2(p.0 as f32, p.1 as f32)
}

/// The line `a`–`b` as `egui` can draw it; `None` when none of it comes within
/// [`REACH`], or an end is not a number.
#[must_use]
pub fn segment(a: At, b: At) -> Option<[Pos2; 2]> {
    if [a.0, a.1, b.0, b.1].iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (from, to) = within(a, b, (-REACH, -REACH), (REACH, REACH))?;
    Some([narrowed(along(a, b, from)), narrowed(along(a, b, to))])
}

/// One axis of [`frame`].
fn span(lo: f64, hi: f64) -> (f64, f64) {
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    if hi - lo <= 2.0 * REACH || hi.is_nan() || lo.is_nan() {
        return (lo, hi);
    }
    let near = REACH / 2.0;
    let mid = f64::midpoint(lo, hi);
    if lo.abs() <= near {
        (lo, lo + 2.0 * REACH)
    } else if hi.abs() <= near {
        (hi - 2.0 * REACH, hi)
    } else if mid.abs() <= near {
        (mid - REACH, mid + REACH)
    } else if lo < 0.0 && hi > 0.0 {
        // The box spans the window and its middle is outside it.
        let away = 2.0 * REACH * mid.signum();
        (away - 3.0 * REACH, away + 3.0 * REACH)
    } else {
        (lo, hi)
    }
}

/// The box `a`–`b` for laying handles on: the edges and the middle that fall
/// in the window are where they really are, on each axis. The size of a box
/// wider than twice [`REACH`] is not kept.
#[must_use]
pub fn frame(a: At, b: At) -> Rect {
    let (x0, x1) = span(a.0, b.0);
    let (y0, y1) = span(a.1, b.1);
    Rect::from_min_max(narrowed((x0, y0)), narrowed((x1, y1)))
}

/// A dashed outline through `ring`, laid only where `clip` can show it. The
/// pattern is measured from the ring's first point, `offset` along it, so it
/// does not depend on the clip.
#[must_use]
pub fn dashes(
    ring: &[Pos2],
    clip: Rect,
    stroke: Stroke,
    (dash, gap): (f32, f32),
    offset: f32,
) -> Vec<Shape> {
    let clip = clip.expand(DASH_MARGIN);
    let at = |p: Pos2| (f64::from(p.x), f64::from(p.y));
    let (dash, period) = (f64::from(dash), f64::from(dash) + f64::from(gap));
    let mut out = Vec::new();
    let mut walked = f64::from(-offset);
    if period.is_nan() || period <= 0.0 || !clip.is_finite() {
        return out;
    }
    for side in ring.windows(2) {
        let (a, b) = (at(side[0]), at(side[1]));
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        if !length.is_finite() {
            return out;
        }
        if length > 0.0
            && let Some((from, to)) = within(a, b, at(clip.min), at(clip.max))
        {
            let (from, to) = (from * length, to * length);
            let mut start = ((walked + from) / period).floor() * period - walked;
            while start < to {
                let (s, e) = (start.max(from), (start + dash).min(to));
                if e > s {
                    let ends = [along(a, b, s / length), along(a, b, e / length)];
                    out.push(Shape::line_segment(ends.map(narrowed), stroke));
                }
                start += period;
            }
        }
        walked += length;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A long slanted line crosses the window where it should.** Its ends
    /// narrowed as they are would put it whole points away.
    #[test]
    fn a_line_with_far_ends_crosses_the_window_exactly() {
        let slope = 0.732_050_8;
        let line = |x: f64| 300.0 + (x - 400.0) * slope;
        let (x0, x1) = (-3.3e9, 7.1e9);
        let [a, b] = segment((x0, line(x0)), (x1, line(x1))).expect("it crosses");
        let t = (400.0 - f64::from(a.x)) / f64::from(b.x - a.x);
        let y = f64::from(a.y) + t * f64::from(b.y - a.y);
        assert!((y - 300.0).abs() < 0.02, "crosses at {y}");
    }

    /// Near ends are untouched, and a line that stays away is not drawn.
    #[test]
    fn near_ends_are_left_alone_and_a_far_line_is_dropped() {
        assert_eq!(
            segment((1.5, 2.5), (-700.25, 4000.0)),
            Some([pos2(1.5, 2.5), pos2(-700.25, 4000.0)])
        );
        assert_eq!(segment((1.0e6, 0.0), (1.0e6, 9.0)), None);
        assert_eq!(segment((f64::NAN, 0.0), (1.0, 9.0)), None);
    }

    /// **Whatever of a huge box the window shows is where it really is**: each
    /// edge and the middle, and what is outside stays outside.
    #[test]
    fn a_huge_box_keeps_its_visible_edges_and_middle() {
        let seen = |v: f64| (0.0..=8192.0).contains(&v);
        for half in [70_000.0, 4.0e5, 1.7e6, 8.4e12] {
            for near in [-9.0e12, -4.0e5, -10.25, 0.0, 731.5, 4000.125, 9.0e4, 8.0e12] {
                for mid in [near, near + half, near - half] {
                    let (lo, hi) = (mid - half, mid + half);
                    let r = frame((lo, lo), (hi, hi));
                    for (want, got) in [(lo, r.min.x), (hi, r.max.y), (mid, r.center().x)] {
                        let got = f64::from(got);
                        assert_eq!(seen(want), seen(got), "{lo}..{hi}: {want} drawn at {got}");
                        if seen(want) {
                            assert!((want - got).abs() < 0.01, "{want} drawn at {got}");
                        }
                    }
                    if lo < 0.0 && hi > 8192.0 {
                        assert!(r.min.x < 0.0 && r.max.x > 8192.0, "{lo}..{hi} -> {r:?}");
                    }
                }
            }
        }
    }

    /// **The dashes of a page-sized ring at deep zoom are the few in the
    /// window**, and moving the window does not slide them along the line.
    #[test]
    fn dashes_are_laid_only_in_the_window_and_do_not_slide() {
        let ring = [
            pos2(-4.0e6, 100.0),
            pos2(4.0e6, 100.0),
            pos2(4.0e6, 4.0e6),
            pos2(-4.0e6, 100.0),
        ];
        let starts = |x: f32| -> Vec<f32> {
            let clip = Rect::from_min_size(pos2(x, 0.0), egui::vec2(800.0, 600.0));
            let shapes = dashes(&ring, clip, Stroke::NONE, (6.0, 4.0), 0.0);
            assert!((80..=170).contains(&shapes.len()), "{}", shapes.len());
            shapes
                .iter()
                .filter_map(|s| match s {
                    Shape::LineSegment { points, .. } if points[1].x > points[0].x => {
                        Some(points[0].x)
                    }
                    _ => None,
                })
                .filter(|v| (300.0..700.0).contains(v))
                .collect()
        };
        assert_eq!(starts(0.0), starts(137.0));
        assert!(starts(0.0).iter().all(|v| v % 10.0 == 0.0));
    }
}
