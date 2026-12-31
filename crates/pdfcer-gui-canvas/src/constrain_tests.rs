//! Tests for `pdfcer_gui_base::constrain`, kept in the gui because they reach gui modules.

use pdfcer_gui_base::constrain::*;
use pdfcer_gui_foundation::pagespace::{PagePt, PageVec};

/// **A mostly-horizontal drag keeps its x and loses its y entirely.**
///
/// The base case, asserted as *exactly* zero rather than "small", because a
/// residual is the difference between a constraint and a suggestion.
#[test]
fn a_mostly_horizontal_drag_locks_to_the_horizontal() {
    let locked = axis(PageVec::new(80.0, 12.0));
    assert!((locked.x - 80.0).abs() < f64::EPSILON);
    assert_eq!(locked.y, 0.0, "the off-axis component must be exactly zero");
}

/// The same in the other axis, and with negative travel — dragging up and
/// slightly right is a vertical drag.
#[test]
fn a_mostly_vertical_drag_locks_to_the_vertical() {
    let locked = axis(PageVec::new(5.0, -90.0));
    assert_eq!(locked.x, 0.0);
    assert!((locked.y + 90.0).abs() < f64::EPSILON);
}

/// **The lock follows the pointer; it is not sampled at the press.**
#[test]
fn the_locked_axis_is_re_decided_from_the_live_delta() {
    assert_eq!(dominant(PageVec::new(30.0, 4.0)), Axis::Horizontal);
    assert_eq!(dominant(PageVec::new(30.0, 400.0)), Axis::Vertical);
}

/// A delta at exactly 45° resolves one way and stays there.
#[test]
fn the_diagonal_does_not_flicker() {
    assert_eq!(dominant(PageVec::new(10.0, 10.0)), Axis::Horizontal);
    assert_eq!(dominant(PageVec::new(-10.0, 10.0)), Axis::Horizontal);
}

/// **The grab point survives an absolute-position lock.**
#[test]
fn an_absolute_lock_keeps_the_offset_it_started_with() {
    let from = PagePt::new(100.0, 100.0);
    let at = PagePt::new(180.0, 107.0);
    let locked = toward(from, at);
    assert!((locked.x - 180.0).abs() < f64::EPSILON);
    assert!(
        (locked.y - 100.0).abs() < f64::EPSILON,
        "the locked axis returns to the PRESS row, not to the pointer's"
    );
}

/// **Aspect keeps the factor the pointer worked hardest for.**
///
/// Growing 1.5× on x while barely moving y must give 1.5× on both — not the
/// average, not the smaller, and not x-because-x-is-first.
#[test]
fn aspect_keeps_the_dominant_factor() {
    assert_eq!(aspect(1.5, 1.02), (1.5, 1.5));
    assert_eq!(aspect(1.02, 0.4), (0.4, 0.4));
}

/// **A mid-edge grip becomes a proportional resize, with no special
/// case.**
#[test]
fn a_mid_edge_grip_scales_both_axes_under_shift() {
    assert_eq!(aspect(1.5, 1.0), (1.5, 1.5));
    assert_eq!(aspect(1.0, 0.75), (0.75, 0.75));
}

/// Shrinking is symmetric with growing: 0.5 is as far from unity as 1.5.
#[test]
fn shrinking_and_growing_are_measured_the_same_way() {
    assert_eq!(aspect(0.5, 0.9), (0.5, 0.5));
}

/// A degenerate pair passes straight through, so exactly one place decides
/// a resize is unusable.
#[test]
fn a_degenerate_pair_is_left_for_the_one_place_that_refuses_it() {
    let (sx, sy) = aspect(f64::NAN, 2.0);
    assert!(sx.is_nan());
    assert!((sy - 2.0).abs() < f64::EPSILON);
    assert!(!crate::resizing::is_usable(sx, sy));
}

/// The bearing of `at` from `from`, in degrees, y down.
fn bearing(from: PagePt, at: PagePt) -> f64 {
    let v = at - from;
    v.y.atan2(v.x).to_degrees()
}

/// **A segment aimed 7° off a step lands on the step**, in every quadrant,
/// and on both sides of it.
#[test]
fn a_direction_off_a_step_lands_on_the_nearest_step() {
    let from = PagePt::new(100.0, 100.0);
    for (aim, want) in [
        (7.0_f64, 0.0_f64),
        (52.0, 45.0),
        (97.0, 90.0),
        (-38.0, -45.0),
        (173.0, 180.0),
        (23.0, 30.0),
    ] {
        let at = from + PageVec::angled(aim.to_radians()) * 80.0;
        let got = bearing(from, along_step(from, at));
        let diff = (got - want).rem_euclid(360.0);
        assert!(
            diff < 1e-3 || (360.0 - diff) < 1e-3,
            "aimed {aim}°, landed {got}°, wanted {want}°"
        );
    }
}

/// **The pointer is projected onto the ray**: the landed point is the one on
/// the snapped direction nearest the pointer, so its length is the pointer's
/// reach along that direction.
#[test]
fn the_landed_point_is_the_pointer_projected_onto_the_ray() {
    let from = PagePt::new(0.0, 0.0);
    let at = PagePt::new(100.0, 10.0);
    let got = along_step(from, at);
    assert!((got.y).abs() < 1e-4, "on the horizontal: {got:?}");
    assert!((got.x - 100.0).abs() < 1e-4, "reach along it kept: {got:?}");
}

/// A pointer exactly on the previous point has no direction to snap.
#[test]
fn no_travel_has_no_direction() {
    let p = PagePt::new(5.0, 5.0);
    assert_eq!(along_step(p, p), p);
}

/// An inactive constraint returns the pointer untouched.
#[test]
fn an_inactive_direction_lock_changes_nothing() {
    let ctx = egui::Context::default();
    let at = PagePt::new(37.0, 11.0);
    assert_eq!(direction(&ctx, false, PagePt::ZERO, at), at);
}

/// Rotation and direction snap to one step, so a Shift-rotated object and a
/// Shift-drawn line meet at the same angles.
#[test]
fn rotation_and_direction_share_one_step() {
    assert!((pdfcer_gui_base::constrain::STEP_DEGREES - STEP_DEGREES).abs() < f64::EPSILON);
    let r = 52.0_f64.to_radians();
    assert!((crate::rotating::snap(r) - snap_angle(r)).abs() < f64::EPSILON);
}

/// **A corner keeps the proportions and Shift frees it; an edge is the
/// reverse** (O469).
#[test]
fn a_corner_keeps_proportions_unless_shift_is_held() {
    let ctx = egui::Context::default();
    assert!(
        resize(&ctx, true, false),
        "a corner drag keeps the proportions"
    );
    assert!(
        !resize(&ctx, true, true),
        "Shift on a corner stretches freely"
    );
    assert!(
        !resize(&ctx, false, false),
        "an edge drag stretches its own axis"
    );
    assert!(
        resize(&ctx, false, true),
        "Shift on an edge keeps the proportions"
    );
}
