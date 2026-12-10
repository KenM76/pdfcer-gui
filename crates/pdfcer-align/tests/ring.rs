mod common;
use common::*;
use pdfcer_align::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const MIDDLE: GripPoint = GripPoint::Box {
    x: Spot::Mid,
    y: Spot::Mid,
};

fn ellipse(rx: f64, ry: f64, rotation: f64) -> Ellipse {
    Ellipse {
        center: Point::new(0.0, 0.0),
        rx,
        ry,
        rotation,
    }
}

fn options(ellipse: Ellipse, sweep: f64) -> RingOptions {
    RingOptions {
        ellipse,
        start: 0.0,
        sweep,
        grip: MIDDLE,
        follow: true,
    }
}

fn run(items: &[Item], o: &RingOptions) -> Vec<Placement> {
    arrange_ring(items, Order::Selection, o)
}

/// Where the grip points land.
fn landed(placed: &[Placement]) -> Vec<(f64, f64)> {
    let land = |p: &Placement| (p.pivot.x + p.shift.dx, p.pivot.y + p.shift.dy);
    placed.iter().map(land).collect()
}

#[track_caller]
fn assert_lands(placed: &[Placement], want: &[(f64, f64)], tol: f64) {
    let got = landed(placed);
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        let near = (g.0 - w.0).abs() <= tol && (g.1 - w.1).abs() <= tol;
        assert!(near, "got {got:?}\nwant {want:?}");
    }
}

#[test]
fn circle_examples() {
    let items = squares(&[(5.0, 5.0), (80.0, 3.0), (-9.0, 1.0), (0.0, 0.0)], 8.0);
    let circle = ellipse(100.0, 100.0, 0.0);
    let quarters = [(100.0, 0.0), (0.0, 100.0), (-100.0, 0.0), (0.0, -100.0)];
    let placed = run(&items, &options(circle, TAU));
    assert_lands(&placed, &quarters, 1e-9);
    for (p, want) in placed.iter().zip([FRAC_PI_2, PI, -FRAC_PI_2, 0.0]) {
        let off = (p.turn - want).rem_euclid(TAU);
        assert!(off.min(TAU - off) < 1e-9, "{}", p.turn);
        assert!(p.turn > -PI && p.turn <= PI);
    }
    let half = run(&items[..3], &options(circle, PI));
    assert_lands(&half, &quarters[..3], 1e-9);
    let still = run(&items, &options(circle, 0.0));
    assert_lands(&still, &[(100.0, 0.0); 4], 1e-9);
    let back = run(&items, &options(circle, -TAU));
    let reversed = [quarters[0], quarters[3], quarters[2], quarters[1]];
    assert_lands(&back, &reversed, 1e-9);
    assert_eq!(run(&items, &options(circle, 99.0)), placed);
    let mut upright = options(circle, TAU);
    upright.follow = false;
    assert!(run(&items, &upright).iter().all(|p| p.turn == 0.0));
}

#[test]
fn items_are_even_along_an_ellipse() {
    let items = vec![item(0.0, 0.0, 2.0, 2.0); 6];
    let e = ellipse(100.0, 50.0, 0.0);
    let placed = run(&items, &options(e, TAU));
    let t = [0.0, 1.1585, 1.9831, PI, 4.3001, 5.1247];
    let want = t.map(|t| (e.point_at(t).x, e.point_at(t).y));
    assert_lands(&placed, &want, 0.05);
    let second = landed(&placed)[1];
    assert!((second.0 - 40.07).abs() < 0.05 && (second.1 - 45.81).abs() < 0.05);
}

#[test]
fn grip_points() {
    let mut items = vec![item(2.0, 4.0, 12.0, 14.0); 2];
    items[0].text = Some(Point::new(3.0, 9.0));
    let mut o = options(ellipse(10.0, 10.0, 0.0), PI);
    o.grip = GripPoint::TextAnchor;
    let pivots: Vec<Point> = run(&items, &o).iter().map(|p| p.pivot).collect();
    assert_eq!(pivots, [Point::new(3.0, 9.0), Point::new(7.0, 9.0)]);
    o.grip = GripPoint::Box {
        x: Spot::End,
        y: Spot::Start,
    };
    assert_eq!(run(&items, &o)[1].pivot, Point::new(12.0, 4.0));
}

#[test]
fn order_is_followed() {
    let items = vec![item(0.0, 0.0, 2.0, 2.0); 2];
    let o = options(ellipse(10.0, 10.0, 0.0), PI);
    let placed = arrange_ring(&items, Order::Stacking(&[9, 1]), &o);
    assert_lands(&placed, &[(-10.0, 0.0), (10.0, 0.0)], 1e-9);
    let bad = arrange_ring(&items, Order::Stacking(&[9]), &o);
    assert!(bad.iter().all(is_zero));
}

fn is_zero(p: &Placement) -> bool {
    p.turn == 0.0 && p.shift.is_zero() && p.pivot == Point::new(0.0, 0.0)
}

#[test]
fn flat_and_tiny_ellipses() {
    let items = vec![item(1.0, 1.0, 2.0, 2.0); 4];
    for (rx, ry) in [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0), (1e-12, 1e-12)] {
        let e = ellipse(rx, ry, 0.3);
        for p in run(&items, &options(e, TAU)) {
            assert!(p.turn.is_finite());
            let x = p.pivot.x + p.shift.dx;
            let y = p.pivot.y + p.shift.dy;
            assert!(x.hypot(y) <= 10.0 + 1e-9);
        }
    }
    let alone = run(&items[..1], &options(ellipse(5.0, 5.0, 0.0), 1.0));
    assert_lands(&alone, &[(5.0, 0.0)], 1e-9);
}

#[test]
fn awkward_input() {
    for items in awkward() {
        for g in BAD_NUMBERS {
            let good = options(ellipse(10.0, 5.0, 0.5), TAU);
            let all = [
                good,
                RingOptions { start: g, ..good },
                RingOptions { sweep: g, ..good },
                RingOptions {
                    ellipse: ellipse(g, 5.0, 0.0),
                    ..good
                },
                RingOptions {
                    ellipse: ellipse(g, g, g),
                    ..good
                },
                RingOptions {
                    ellipse: Ellipse {
                        center: Point::new(g, g),
                        ..good.ellipse
                    },
                    grip: GripPoint::TextAnchor,
                    ..good
                },
            ];
            for o in all {
                let placed = arrange_ring(&items, Order::Spatial, &o);
                assert_eq!(placed.len(), items.len());
                for (it, p) in items.iter().zip(&placed) {
                    let v = [p.turn, p.shift.dx, p.shift.dy, p.pivot.x, p.pivot.y];
                    assert!(v.iter().all(|v| v.is_finite()), "{p:?}");
                    assert!(it.rect.is_valid() || is_zero(p));
                }
            }
        }
    }
}
