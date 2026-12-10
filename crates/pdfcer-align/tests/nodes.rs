mod common;
use common::*;
use pdfcer_align::*;

const TARGETS: [PointTarget; 5] = [
    PointTarget::First,
    PointTarget::Last,
    PointTarget::Min,
    PointTarget::Middle,
    PointTarget::Max,
];

#[test]
fn worked_examples() {
    let ys = [0.0, 4.0, 10.0].map(|y| Point::new(y * 7.0, y));
    let want = [
        [0.0, -4.0, -10.0],
        [10.0, 6.0, 0.0],
        [0.0, -4.0, -10.0],
        [5.0, 1.0, -5.0],
        [10.0, 6.0, 0.0],
    ];
    for (to, want) in TARGETS.into_iter().zip(want) {
        let moves = line_up_points(&ys, Axis::Y, to);
        assert_moves(&moves, &want.map(|y| (0.0, y)), 1e-9);
    }
    let xs = [0.0, 1.0, 10.0].map(|x| Point::new(x, 3.0));
    assert_dx(&space_points(&xs, Axis::X), &[0.0, 4.0, 0.0], 1e-9);
    assert_zero(&space_points(&xs[..2], Axis::X), 2);
    assert_zero(&line_up_points(&xs[..1], Axis::X, PointTarget::Max), 1);
}

#[test]
fn pick_order_matters() {
    let xs = [4.0, 0.0, 10.0].map(|x| Point::new(x, 0.0));
    let run = |to| line_up_points(&xs, Axis::X, to);
    assert_dx(&run(PointTarget::First), &[0.0, 4.0, -6.0], 1e-9);
    assert_dx(&run(PointTarget::Min), &[-4.0, 0.0, -10.0], 1e-9);
}

#[test]
fn awkward_input() {
    let p = [
        Point::new(f64::NAN, 1.0),
        Point::new(0.0, 0.0),
        Point::new(1.0, f64::INFINITY),
        Point::new(2.0, 8.0),
    ];
    for points in [&p[..0], &p[..1], &p[..2], &p[..]] {
        for axis in [Axis::X, Axis::Y] {
            for to in TARGETS {
                let moves = line_up_points(points, axis, to);
                assert_eq!(moves.len(), points.len());
                assert!(moves.iter().all(|m| m.dx.is_finite() && m.dy.is_finite()));
            }
            assert_zero(&space_points(points, axis), points.len());
        }
    }
    let moves = line_up_points(&p, Axis::Y, PointTarget::First);
    let want = [(0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, -8.0)];
    assert_moves(&moves, &want, 1e-9);
}
