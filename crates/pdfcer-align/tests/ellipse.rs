mod common;
use common::BAD_NUMBERS;
use pdfcer_align::*;
use std::f64::consts::{FRAC_PI_4, TAU};

const KAPPA: f64 = 0.552_284_749_830_793_4;

/// A linear map: where (1, 0) and (0, 1) go.
type Map = [(f64, f64); 2];

/// The unit circle's four quarters under `map`, about (30, 40).
fn path(map: Map) -> Vec<PathAnchor> {
    let place = |x: f64, y: f64| {
        Point::new(
            30.0 + map[0].0 * x + map[1].0 * y,
            40.0 + map[0].1 * x + map[1].1 * y,
        )
    };
    let anchor = |(x, y): (f64, f64)| PathAnchor {
        point: place(x, y),
        handle_in: place(x + KAPPA * y, y - KAPPA * x),
        handle_out: place(x - KAPPA * y, y + KAPPA * x),
    };
    let corners = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    corners.map(anchor).to_vec()
}

fn rotated(rx: f64, ry: f64, angle: f64) -> Map {
    let (s, c) = angle.sin_cos();
    [(rx * c, rx * s), (-ry * s, ry * c)]
}

fn reversed(mut anchors: Vec<PathAnchor>) -> Vec<PathAnchor> {
    anchors.reverse();
    for a in &mut anchors {
        std::mem::swap(&mut a.handle_in, &mut a.handle_out);
    }
    anchors
}

#[track_caller]
fn assert_ellipse(anchors: &[PathAnchor], rx: f64, ry: f64, rotation: f64) {
    let e = ellipse_from_anchors(anchors).expect("recognised");
    let got = [e.center.x, e.center.y, e.rx, e.ry, e.rotation];
    for (g, w) in got.iter().zip([30.0, 40.0, rx, ry, rotation]) {
        assert!((g - w).abs() < 1e-6, "{e:?}");
    }
}

#[test]
fn recognised() {
    let tilt = 30_f64.to_radians();
    let cases = [
        (10.0, 10.0, 0.0),
        (100.0, 50.0, 0.0),
        (50.0, 100.0, 0.0),
        (100.0, 50.0, tilt),
        (50.0, 100.0, -tilt),
        (100.0, 50.0, FRAC_PI_4),
    ];
    for (rx, ry, rotation) in cases {
        let anchors = path(rotated(rx, ry, rotation));
        assert_ellipse(&anchors, rx, ry, rotation);
        assert_ellipse(&reversed(anchors.clone()), rx, ry, rotation);
        let mut closed = anchors.clone();
        closed.push(anchors[0]);
        // The first anchor's own arriving handle is then irrelevant.
        closed[0].handle_in = closed[0].point;
        assert_ellipse(&closed, rx, ry, rotation);
    }
    // Turned past 45 degrees, the radii swap instead.
    assert_ellipse(
        &path(rotated(100.0, 50.0, 60_f64.to_radians())),
        50.0,
        100.0,
        -tilt,
    );
}

#[test]
fn a_sheared_circle_is_an_ellipse_through_the_same_points() {
    let anchors = path([(50.0, 0.0), (30.0, 40.0)]);
    let e = ellipse_from_anchors(&anchors).expect("recognised");
    assert!((e.rx * e.ry - 50.0 * 40.0).abs() < 1e-6);
    for a in anchors {
        let (dx, dy) = (a.point.x - e.center.x, a.point.y - e.center.y);
        let (s, c) = e.rotation.sin_cos();
        let (u, v) = ((dx * c + dy * s) / e.rx, (dy * c - dx * s) / e.ry);
        assert!((u.hypot(v) - 1.0).abs() < 1e-9);
    }
}

#[test]
fn refused() {
    let circle = path(rotated(10.0, 10.0, 0.0));
    let corner = |x: f64, y: f64| {
        let p = Point::new(x, y);
        PathAnchor {
            point: p,
            handle_in: p,
            handle_out: p,
        }
    };
    let square = [
        corner(0.0, 0.0),
        corner(10.0, 0.0),
        corner(10.0, 10.0),
        corner(0.0, 10.0),
    ];
    assert_eq!(ellipse_from_anchors(&square), None);
    let eight = [circle.clone(), circle.clone()].concat();
    for n in [0, 1, 3, 6, 8] {
        assert_eq!(ellipse_from_anchors(&eight[..n]), None);
    }
    // A fifth anchor that does not close the path.
    assert_eq!(
        ellipse_from_anchors(&[&circle[..], &square[..1]].concat()),
        None
    );
    assert_eq!(ellipse_from_anchors(&path(rotated(10.0, 0.0, 0.0))), None);
    assert_eq!(ellipse_from_anchors(&path(rotated(1e-8, 1e-8, 0.0))), None);
    let mut lopsided = circle.clone();
    lopsided[2].point.x -= 1.0;
    assert_eq!(ellipse_from_anchors(&lopsided), None);
    for g in BAD_NUMBERS {
        let mut bad = circle.clone();
        bad[1].handle_out.x = g;
        assert_eq!(ellipse_from_anchors(&bad), None);
    }
}

#[test]
fn normal_is_square_to_the_curve() {
    let e = Ellipse {
        center: Point::new(3.0, 4.0),
        rx: 20.0,
        ry: 5.0,
        rotation: 0.7,
    };
    for k in 0..32 {
        let t = TAU * k as f64 / 32.0;
        let normal = e.normal_angle(t).unwrap();
        let (a, b) = (e.point_at(t - 1e-5), e.point_at(t + 1e-5));
        let along = (b.x - a.x) * normal.cos() + (b.y - a.y) * normal.sin();
        assert!(along.abs() < 1e-8);
        let p = e.point_at(t);
        let outward = (p.x - 3.0) * normal.cos() + (p.y - 4.0) * normal.sin();
        assert!(outward > 0.0);
    }
}

#[test]
fn awkward_ellipses() {
    for g in BAD_NUMBERS {
        let e = Ellipse {
            center: Point::new(g, 1.0),
            rx: g,
            ry: 1.0,
            rotation: g,
        };
        for t in [0.0, 1.0, g] {
            let p = e.point_at(t);
            assert!(p.x.is_finite() && p.y.is_finite());
            assert!(e.normal_angle(t).is_none_or(f64::is_finite));
        }
        assert!(!e.is_valid() || g.is_finite());
    }
    let dot = Ellipse {
        center: Point::new(0.0, 0.0),
        rx: 0.0,
        ry: 0.0,
        rotation: 0.0,
    };
    assert!(dot.is_valid());
    assert_eq!(dot.normal_angle(1.0), None);
}
