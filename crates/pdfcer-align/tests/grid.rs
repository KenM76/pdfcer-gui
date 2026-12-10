mod common;
use common::*;
use pdfcer_align::*;

fn options() -> GridOptions {
    GridOptions {
        shape: GridShape::Columns(2),
        fill: Fill::ByRow,
        same_widths: false,
        same_heights: false,
        cell_x: Spot::Start,
        cell_y: Spot::Start,
        spacing: GridSpacing::Gap { x: 5.0, y: 5.0 },
    }
}

/// Four items at the origin, so moves are the new corners.
#[track_caller]
fn check(o: GridOptions, want: [(f64, f64); 4]) {
    let items = [
        item(0.0, 0.0, 10.0, 10.0),
        item(0.0, 0.0, 20.0, 10.0),
        item(0.0, 0.0, 10.0, 30.0),
        item(0.0, 0.0, 10.0, 10.0),
    ];
    let moves = arrange_grid(&items, Order::Selection, &o);
    assert_moves(&moves, &want, 1e-9);
}

#[test]
fn worked_examples() {
    let base = options();
    check(base, [(0.0, 0.0), (15.0, 0.0), (0.0, 15.0), (15.0, 15.0)]);
    let mid = GridOptions {
        cell_x: Spot::Mid,
        cell_y: Spot::Mid,
        ..base
    };
    check(mid, [(0.0, 0.0), (15.0, 0.0), (0.0, 15.0), (20.0, 25.0)]);
    let wide = GridOptions {
        same_widths: true,
        ..base
    };
    check(wide, [(0.0, 0.0), (25.0, 0.0), (0.0, 15.0), (25.0, 15.0)]);
    let fit = GridOptions {
        spacing: GridSpacing::Fit(Some(Rect::new(0.0, 0.0, 100.0, 100.0))),
        ..base
    };
    check(fit, [(0.0, 0.0), (80.0, 0.0), (0.0, 70.0), (80.0, 70.0)]);
    let down = GridOptions {
        fill: Fill::ByColumn,
        ..base
    };
    check(down, [(0.0, 0.0), (0.0, 35.0), (25.0, 0.0), (25.0, 35.0)]);
}

#[test]
fn one_track_in_a_box() {
    let one = [item(7.0, 7.0, 17.0, 17.0)];
    let run = |spacing| {
        let o = GridOptions {
            shape: GridShape::Columns(1),
            cell_x: Spot::Mid,
            cell_y: Spot::End,
            spacing,
            ..options()
        };
        arrange_grid(&one, Order::Selection, &o)
    };
    let area = Rect::new(0.0, 0.0, 100.0, 50.0);
    assert_moves(&run(GridSpacing::Fit(Some(area))), &[(38.0, 33.0)], 1e-9);
    assert_zero(&run(GridSpacing::Gap { x: 9.0, y: 9.0 }), 1);
    assert_zero(&run(GridSpacing::Fit(None)), 1);
}

#[test]
fn shapes_drop_empty_tracks() {
    let items = vec![item(0.0, 0.0, 1.0, 1.0); 5];
    let last = |shape, fill| {
        let o = GridOptions {
            shape,
            fill,
            spacing: GridSpacing::Gap { x: 0.0, y: 0.0 },
            ..options()
        };
        let m = arrange_grid(&items, Order::Selection, &o)[4];
        (m.dx, m.dy)
    };
    use Fill::*;
    use GridShape::*;
    // Four rows need two columns, which fill only three rows across.
    assert_eq!(last(Rows(4), ByRow), (0.0, 2.0));
    assert_eq!(last(Columns(4), ByColumn), (2.0, 0.0));
    assert_eq!(last(Rows(2), ByColumn), (2.0, 0.0));
    assert_eq!(last(Columns(0), ByRow), (0.0, 4.0));
    assert_eq!(last(Columns(usize::MAX), ByRow), (4.0, 0.0));
}

#[test]
fn gaps_never_overlap_and_fit_stays_in_the_box() {
    for seed in 0..50 {
        let items = random_items(seed, 7, 300.0, 20.0);
        let own = bounds(&items).unwrap();
        for same in [false, true] {
            for spot in [Spot::Start, Spot::Mid, Spot::End] {
                let gap = GridOptions {
                    same_widths: same,
                    same_heights: same,
                    cell_x: spot,
                    cell_y: spot,
                    ..options()
                };
                let after = moved(&items, &arrange_grid(&items, Order::Spatial, &gap));
                assert!(!any_overlap(&after, 0.0, 0.0));
                let fit = GridOptions {
                    spacing: GridSpacing::Fit(None),
                    ..gap
                };
                let after = moved(&items, &arrange_grid(&items, Order::Spatial, &fit));
                let b = bounds(&after).unwrap();
                assert!(b.x0 >= own.x0 - 1e-9 && b.x1 <= own.x1 + 1e-9);
                assert!(b.y0 >= own.y0 - 1e-9 && b.y1 <= own.y1 + 1e-9);
            }
        }
    }
}

#[test]
fn awkward_shapes() {
    for items in awkward() {
        for count in [0, 1, 3, usize::MAX] {
            for shape in [GridShape::Rows(count), GridShape::Columns(count)] {
                for fill in [Fill::ByRow, Fill::ByColumn] {
                    for spacing in [GridSpacing::Fit(None), GridSpacing::Gap { x: -3.0, y: 2.0 }] {
                        let o = GridOptions {
                            shape,
                            fill,
                            spacing,
                            ..options()
                        };
                        assert_sane(&items, &arrange_grid(&items, Order::Spatial, &o));
                    }
                }
            }
        }
    }
}

#[test]
fn awkward_settings() {
    for items in awkward() {
        for g in BAD_NUMBERS {
            let run = |spacing| {
                let o = GridOptions {
                    spacing,
                    ..options()
                };
                arrange_grid(&items, Order::Selection, &o)
            };
            let moves = run(GridSpacing::Gap { x: g, y: 0.0 });
            assert_sane(&items, &moves);
            assert!(g.is_finite() || moves.iter().all(|m| m.is_zero()));
            let bad_box = Rect::new(0.0, g, 1.0, 1.0);
            assert_zero(&run(GridSpacing::Fit(Some(bad_box))), items.len());
        }
        let z = vec![0; items.len() + 1];
        let moves = arrange_grid(&items, Order::Stacking(&z), &options());
        assert_zero(&moves, items.len());
    }
}
