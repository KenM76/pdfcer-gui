//! # `kinetic` — a finger's scroll: touch slop, axis lock and fling
//!
//! The pure model of what every touch reader does with one finger, so a
//! canvas can scroll like the platform without carrying the arithmetic. It
//! knows nothing of what is scrolled: the caller feeds finger deltas in
//! logical points and frame times in seconds, and receives the delta the
//! content should move by. Content follows the finger, so a caller that keeps
//! a scroll offset subtracts what it is handed.
//!
//! ## The constants are Android's
//!
//! Touch slop, the fling velocity bounds and the fling's distance and
//! duration come from AOSP `ViewConfiguration` and `OverScroller`, in dp
//! (egui points on a phone are dp). The fling's position follows a cubic
//! ease-out over `OverScroller`'s duration, whose launch speed matches the
//! release speed within 5 % across the velocity range; that is the curve
//! `OverScroller`'s spline table approximates.
//!
//! ## Contract
//!
//! - [`Kinetic::press`] at touch-down stops any fling.
//! - [`Kinetic::drag`] withholds motion until the travel passes
//!   [`TOUCH_SLOP`], then locks to an axis when one dominates by 2:1, and
//!   hands back the (projected) motion including the withheld travel.
//! - [`Kinetic::release`] launches a fling from the last 100 ms of motion
//!   (the press and the slop travel included, once the slop is passed),
//!   unless the finger rested 40 ms before lifting or a second finger joined.
//! - [`Kinetic::step`] is a closed form in elapsed time, so a slow frame
//!   moves the content further rather than slowing the fling.
//! - [`Kinetic::begin_frame`] cancels a fling whose step was skipped for a
//!   frame: something else took the view, and resuming would jump it.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-touch/kinetic.md`.

use egui::Vec2;

/// Travel before a touch becomes a scroll, in points (`ViewConfiguration`).
pub const TOUCH_SLOP: f32 = 8.0;
/// The slowest release that flings, points per second.
pub const MIN_FLING: f32 = 50.0;
/// The fastest fling, points per second.
pub const MAX_FLING: f32 = 8000.0;
/// How far back the release velocity looks, seconds.
const WINDOW: f64 = 0.1;
/// A finger still this long before lifting launches nothing, seconds.
const REST: f64 = 0.04;
/// `OverScroller`'s `DECELERATION_RATE`, `ln 0.78 / ln 0.9`.
const DECELERATION_RATE: f64 = 2.358_201_815_222_25;
/// `OverScroller`'s `INFLEXION`.
const INFLEXION: f64 = 0.35;
/// `ViewConfiguration.getScrollFriction()` times `OverScroller`'s physical
/// coefficient at 160 dpi: `0.015 * 9.80665 * 39.37 * 160 * 0.84`.
const FRICTION_DP: f64 = 0.015 * 9.806_65 * 39.37 * 160.0 * 0.84;

/// The axis a drag is locked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// Still inside the slop: nothing moves yet.
    Undecided,
    /// Horizontal only.
    X,
    /// Vertical only.
    Y,
    /// Neither axis dominated; both move.
    Free,
}

impl Lock {
    fn project(self, v: Vec2) -> Vec2 {
        match self {
            Self::X => Vec2::new(v.x, 0.0),
            Self::Y => Vec2::new(0.0, v.y),
            Self::Undecided | Self::Free => v,
        }
    }
}

/// A fling in flight: where it started and the curve it follows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fling {
    start: f64,
    duration: f64,
    /// The full travel, in points, along the release direction.
    distance: Vec2,
    /// How far along the curve the last step reached, 0..=1.
    done: f32,
    /// Axes still moving; an axis stops for good at the content's edge.
    live: [bool; 2],
}

/// One finger's scroll state. `Default` is at rest with no touch.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kinetic {
    lock: Option<Lock>,
    travel: Vec2,
    samples: Vec<(f64, Vec2)>,
    pinched: bool,
    fling: Option<Fling>,
    stepped: f64,
    frame: f64,
    prev: f64,
}

impl Kinetic {
    /// A finger came down: stop any fling and start a new gesture.
    pub fn press(&mut self) {
        *self = Self {
            lock: Some(Lock::Undecided),
            samples: vec![(self.frame, Vec2::ZERO)],
            frame: self.frame,
            prev: self.prev,
            ..Self::default()
        };
    }

    /// A second finger joined: the gesture is a pinch and launches nothing.
    pub fn pinch(&mut self) {
        self.pinched = true;
    }

    /// Whether a one-finger gesture is in progress.
    #[must_use]
    pub fn dragging(&self) -> bool {
        self.lock.is_some() && !self.pinched
    }

    /// The lock this gesture has settled on, if it has one.
    #[must_use]
    pub fn lock(&self) -> Option<Lock> {
        self.lock
    }

    /// The finger moved by `delta` at time `t`: the motion the content
    /// should follow, after slop and axis lock.
    pub fn drag(&mut self, t: f64, delta: Vec2) -> Vec2 {
        let Some(lock) = self.lock else {
            return delta;
        };
        self.samples.retain(|(s, _)| t - s <= WINDOW);
        self.samples.push((t, delta));
        if lock == Lock::Undecided {
            self.travel += delta;
            if self.travel.length() <= TOUCH_SLOP {
                return Vec2::ZERO;
            }
            let (x, y) = (self.travel.x.abs(), self.travel.y.abs());
            let lock = if x >= 2.0 * y {
                Lock::X
            } else if y >= 2.0 * x {
                Lock::Y
            } else {
                Lock::Free
            };
            self.lock = Some(lock);
            lock.project(self.travel)
        } else {
            lock.project(delta)
        }
    }

    /// The finger lifted; `t` is the last frame it was still down, so a slow
    /// frame between the last motion and the lift reads as motion, not rest.
    /// `glide` multiplies how far and how long a fling runs; 1 is Android's.
    pub fn release(&mut self, t: f64, glide: f32) {
        let speed = self.velocity(t);
        self.lock = None;
        self.samples.clear();
        if self.pinched || speed.length() < MIN_FLING {
            self.pinched = false;
            return;
        }
        let speed = speed * (MAX_FLING / speed.length()).min(1.0);
        let (duration, distance) = spline(f64::from(speed.length()));
        #[allow(clippy::cast_possible_truncation)]
        let distance = speed.normalized() * distance as f32 * glide;
        self.fling = Some(Fling {
            start: t,
            duration: duration * f64::from(glide),
            distance,
            done: 0.0,
            live: [distance.x != 0.0, distance.y != 0.0],
        });
        self.stepped = t;
    }

    /// The release velocity: points per second over the recent window.
    ///
    /// Counted from the press, slop travel included, so a flick whose whole
    /// travel lands in one slow frame still has a speed.
    fn velocity(&self, t: f64) -> Vec2 {
        let Some(lock) = self.lock.filter(|l| *l != Lock::Undecided) else {
            return Vec2::ZERO;
        };
        let (Some(first), Some(last)) = (self.samples.first(), self.samples.last()) else {
            return Vec2::ZERO;
        };
        let span = last.0 - first.0;
        if t - last.0 > REST || span <= 0.0 {
            return Vec2::ZERO;
        }
        let moved = self.samples.iter().skip(1).fold(Vec2::ZERO, |a, s| a + s.1);
        #[allow(clippy::cast_possible_truncation)]
        let span = span as f32;
        lock.project(moved) / span
    }

    /// Call once per frame before any step: drops a fling that missed a step.
    pub fn begin_frame(&mut self, t: f64) {
        if self.fling.is_some() && self.stepped < self.frame {
            self.fling = None;
        }
        self.prev = self.frame;
        self.frame = t;
    }

    /// The frame before the one [`Self::begin_frame`] last opened.
    #[must_use]
    pub fn previous_frame(&self) -> f64 {
        self.prev
    }

    /// Whether a fling is moving the content.
    #[must_use]
    pub fn flinging(&self) -> bool {
        self.fling.is_some()
    }

    /// Stop the fling now.
    pub fn stop(&mut self) {
        self.fling = None;
    }

    /// Stop one axis of the fling for good: the content reached its edge.
    pub fn halt_axis(&mut self, x: bool, y: bool) {
        if let Some(f) = &mut self.fling {
            f.live[0] &= !x;
            f.live[1] &= !y;
            if !f.live[0] && !f.live[1] {
                self.fling = None;
            }
        }
    }

    /// The motion the content follows between the last step and `t`, or
    /// `None` at rest. The last step of a fling lands exactly on its end.
    pub fn step(&mut self, t: f64) -> Option<Vec2> {
        let f = self.fling.as_mut()?;
        self.stepped = t;
        #[allow(clippy::cast_possible_truncation)]
        let along = (((t - f.start) / f.duration).clamp(0.0, 1.0)) as f32;
        let reach = 1.0 - (1.0 - along).powi(3);
        let mut moved = f.distance * (reach - f.done);
        f.done = reach;
        moved.x *= f32::from(u8::from(f.live[0]));
        moved.y *= f32::from(u8::from(f.live[1]));
        if along >= 1.0 {
            self.fling = None;
        }
        Some(moved)
    }
}

/// `OverScroller`'s spline fling at `speed` points per second: its duration
/// in seconds and its distance in points.
fn spline(speed: f64) -> (f64, f64) {
    let l = (INFLEXION * speed / FRICTION_DP).ln();
    let duration = (l / (DECELERATION_RATE - 1.0)).exp();
    let distance = FRICTION_DP * (DECELERATION_RATE / (DECELERATION_RATE - 1.0) * l).exp();
    (duration, distance)
}

/// Where a scroll offset may go on one axis while a finger drives it.
///
/// `lo..=hi` is the range that keeps the content filling the view (`lo` when
/// the content fits, which centres it). An offset already outside the range
/// may move only back toward it, so a view left there by another gesture
/// never jumps under the finger.
#[must_use]
pub fn confine(current: f32, proposed: f32, lo: f32, hi: f32) -> f32 {
    if hi <= lo {
        return lo;
    }
    proposed.clamp(current.min(lo), current.max(hi))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swipe(k: &mut Kinetic, per_frame: Vec2, frames: usize) -> f64 {
        k.press();
        let mut t = 0.0;
        for _ in 0..frames {
            t += 1.0 / 60.0;
            k.drag(t, per_frame);
        }
        t
    }

    fn run_out(k: &mut Kinetic, from: f64, dt: f64) -> (Vec2, f64) {
        let (mut total, mut t) = (Vec2::ZERO, from);
        while k.flinging() {
            t += dt;
            k.begin_frame(t);
            total += k.step(t).unwrap_or_default();
            assert!(t - from < 5.0, "a fling comes to rest");
        }
        (total, t - from)
    }

    #[test]
    fn a_fast_fling_glides_and_comes_to_rest_in_android_time() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(0.0, -40.0), 10);
        k.release(t, 1.0);
        assert!(k.flinging());
        let (moved, took) = run_out(&mut k, t, 1.0 / 60.0);
        assert!(moved.y < -150.0 && moved.x == 0.0, "{moved:?}");
        assert!((0.3..=1.3).contains(&took), "{took}");
    }

    #[test]
    fn a_fling_covers_the_same_distance_at_any_frame_rate() {
        let mut fast = Kinetic::default();
        let mut slow = Kinetic::default();
        let t = swipe(&mut fast, Vec2::new(0.0, 30.0), 8);
        swipe(&mut slow, Vec2::new(0.0, 30.0), 8);
        fast.release(t, 1.0);
        slow.release(t, 1.0);
        let a = run_out(&mut fast, t, 1.0 / 120.0).0;
        let b = run_out(&mut slow, t, 0.25).0;
        assert!((a.y - b.y).abs() < 0.01, "{a:?} {b:?}");
    }

    #[test]
    fn the_launch_speed_matches_the_release_speed() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(0.0, 20.0), 10);
        k.release(t, 1.0);
        k.begin_frame(t + 0.001);
        let v = k.step(t + 0.001).unwrap().y / 0.001;
        assert!((v / 1200.0 - 1.0).abs() < 0.1, "{v}");
    }

    #[test]
    fn a_flick_seen_in_one_moving_frame_flings() {
        let mut k = Kinetic::default();
        k.begin_frame(1.0);
        k.press();
        k.begin_frame(1.03);
        assert_eq!(k.drag(1.03, Vec2::new(0.0, -5.0)), Vec2::ZERO);
        k.begin_frame(1.06);
        k.drag(1.06, Vec2::new(0.0, -70.0));
        k.begin_frame(1.09);
        k.release(k.previous_frame(), 1.0);
        let first = k.step(1.09).unwrap_or_default();
        let moved = first + run_out(&mut k, 1.09, 1.0 / 30.0).0;
        assert!(moved.y < -100.0 && moved.x == 0.0, "{moved:?}");
    }

    #[test]
    fn a_tap_that_wobbles_inside_the_slop_launches_nothing() {
        let mut k = Kinetic::default();
        k.press();
        k.drag(0.02, Vec2::new(0.0, 6.0));
        k.release(0.02, 1.0);
        assert!(!k.flinging());
    }

    #[test]
    fn a_touch_stops_the_fling() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(0.0, 40.0), 10);
        k.release(t, 1.0);
        k.press();
        assert!(!k.flinging());
        assert_eq!(k.step(t + 0.1), None);
    }

    #[test]
    fn a_finger_that_rested_before_lifting_launches_nothing() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(0.0, 40.0), 10);
        k.release(t + 0.1, 1.0);
        assert!(!k.flinging());
    }

    #[test]
    fn a_pinch_launches_nothing() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(0.0, 40.0), 10);
        k.pinch();
        k.release(t, 1.0);
        assert!(!k.flinging());
    }

    #[test]
    fn nothing_moves_inside_the_slop_and_nothing_is_lost_past_it() {
        let mut k = Kinetic::default();
        k.press();
        assert_eq!(k.drag(0.01, Vec2::new(0.0, 5.0)), Vec2::ZERO);
        assert_eq!(k.drag(0.02, Vec2::new(1.0, 5.0)), Vec2::new(0.0, 10.0));
        assert_eq!(k.lock(), Some(Lock::Y));
    }

    #[test]
    fn a_mostly_vertical_drag_never_drifts_sideways() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(3.0, -30.0), 10);
        assert_eq!(k.drag(t, Vec2::new(9.0, -30.0)).x, 0.0);
        k.release(t, 1.0);
        let (moved, _) = run_out(&mut k, t, 1.0 / 60.0);
        assert_eq!(moved.x, 0.0);
    }

    #[test]
    fn a_diagonal_drag_pans_both_axes() {
        let mut k = Kinetic::default();
        swipe(&mut k, Vec2::new(10.0, 10.0), 3);
        assert_eq!(k.lock(), Some(Lock::Free));
        assert_eq!(k.drag(1.0, Vec2::new(4.0, 3.0)), Vec2::new(4.0, 3.0));
    }

    #[test]
    fn a_halted_axis_stops_and_both_halted_end_the_fling() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(20.0, 20.0), 10);
        k.release(t, 1.0);
        k.halt_axis(true, false);
        k.begin_frame(t + 0.05);
        assert_eq!(k.step(t + 0.05).unwrap().x, 0.0);
        k.halt_axis(false, true);
        assert!(!k.flinging());
    }

    #[test]
    fn a_skipped_step_cancels_the_fling() {
        let mut k = Kinetic::default();
        let t = swipe(&mut k, Vec2::new(0.0, 40.0), 10);
        k.release(t, 1.0);
        k.begin_frame(t + 0.016);
        k.begin_frame(t + 0.032);
        assert!(!k.flinging());
    }

    #[test]
    fn confine_centres_content_that_fits() {
        assert_eq!(confine(140.0, 90.0, 100.0, 100.0), 100.0);
    }

    #[test]
    fn confine_stops_at_the_content_edges() {
        assert_eq!(confine(150.0, 20.0, 100.0, 400.0), 100.0);
        assert_eq!(confine(350.0, 900.0, 100.0, 400.0), 400.0);
        assert_eq!(confine(200.0, 250.0, 100.0, 400.0), 250.0);
    }

    #[test]
    fn confine_never_pushes_an_outside_view_further_out_or_jumps_it() {
        assert_eq!(confine(40.0, 30.0, 100.0, 400.0), 40.0);
        assert_eq!(confine(40.0, 60.0, 100.0, 400.0), 60.0);
    }

    /// Twice the glide goes twice as far in twice the time, at the same speed
    /// off the finger.
    #[test]
    fn a_longer_glide_goes_further_and_leaves_at_the_same_speed() {
        let glide = |factor: f32| {
            let mut k = Kinetic::default();
            let t = swipe(&mut k, Vec2::new(0.0, -20.0), 10);
            k.release(t, factor);
            let mut leaving = k.clone();
            leaving.begin_frame(t + 0.004);
            let first = leaving.step(t + 0.004).unwrap_or_default();
            let (far, long) = run_out(&mut k, t, 0.004);
            (first.y, far.y, long)
        };
        let (one, two) = (glide(1.0), glide(2.0));
        assert!((two.0 / one.0 - 1.0).abs() < 0.05, "{one:?} {two:?}");
        assert!((two.1 / one.1 - 2.0).abs() < 0.01, "{one:?} {two:?}");
        assert!((two.2 / one.2 - 2.0).abs() < 0.1, "{one:?} {two:?}");
    }
}
