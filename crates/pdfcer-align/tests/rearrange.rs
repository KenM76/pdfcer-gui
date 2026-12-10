mod common;
use common::*;
use pdfcer_align::*;
use std::time::{Duration, Instant};

#[test]
fn exchange_example() {
    let items = squares(&[(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)], 4.0);
    let want = [(10.0, 0.0), (-10.0, 10.0), (0.0, -10.0)];
    assert_moves(&exchange(&items, Cycle::Selection), &want, 1e-9);
    let z = exchange(&items, Cycle::Stacking(&[3, 2, 1]));
    let want = [(0.0, 10.0), (-10.0, 0.0), (10.0, -10.0)];
    assert_moves(&z, &want, 1e-9);
    assert_zero(&exchange(&items, Cycle::Stacking(&[1])), 3);
    assert_zero(&exchange(&items[..1], Cycle::Clockwise), 1);
}

#[test]
fn clockwise_goes_clockwise_on_screen() {
    // Right, left, below, above: each goes a quarter turn.
    let items = squares(&[(10.0, 0.0), (-10.0, 0.0), (0.0, 10.0), (0.0, -10.0)], 2.0);
    let want = [(-10.0, 10.0), (10.0, -10.0), (-10.0, -10.0), (10.0, 10.0)];
    assert_moves(&exchange(&items, Cycle::Clockwise), &want, 1e-9);
}

fn centres_by_x(items: &[Item]) -> Vec<Point> {
    let mut c: Vec<Point> = items.iter().map(|i| i.rect.center()).collect();
    c.sort_by(|a, b| a.x.total_cmp(&b.x));
    c
}

#[track_caller]
fn assert_same_points(a: &[Point], b: &[Point]) {
    for (a, b) in a.iter().zip(b) {
        assert!((a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9);
    }
}

#[test]
fn exchange_permutes_centres_and_comes_round() {
    for seed in 0..40 {
        let items = random_items(seed, 6, 100.0, 30.0);
        let z = [3, 1, 4, 1, 5, 9];
        for cycle in [Cycle::Selection, Cycle::Stacking(&z), Cycle::Clockwise] {
            let mut now = moved(&items, &exchange(&items, cycle));
            assert_same_points(&centres_by_x(&items), &centres_by_x(&now));
            if cycle == Cycle::Clockwise {
                continue;
            }
            for _ in 1..6 {
                now = moved(&now, &exchange(&now, cycle));
            }
            for (a, b) in items.iter().zip(&now) {
                assert_same_points(&[a.rect.center()], &[b.rect.center()]);
            }
        }
    }
}

#[test]
fn randomize_example() {
    let items = [
        item(0.0, 0.0, 10.0, 10.0),
        item(50.0, 0.0, 70.0, 20.0),
        item(0.0, 80.0, 10.0, 100.0),
    ];
    let want = [
        (33.993694510, 67.120358154),
        (-1.449862321, 35.548737364),
        (26.655882050, -18.968448647),
    ];
    assert_moves(&randomize(&items, 1, true, true), &want, 1e-8);
    let x_only = randomize(&items, 1, true, false);
    assert_moves(&x_only, &want.map(|(x, _)| (x, 0.0)), 1e-8);
    let y_only = randomize(&items, 1, false, true);
    assert_moves(&y_only, &want.map(|(_, y)| (0.0, y)), 1e-8);
    assert_zero(&randomize(&items[..1], 1, true, true), 1);
}

#[test]
fn randomize_stays_inside() {
    for seed in 0..100 {
        let items = random_items(seed, 8, 100.0, 60.0);
        let area = bounds(&items).unwrap();
        for it in moved(&items, &randomize(&items, seed, true, true)) {
            let (r, e) = (it.rect, 1e-9);
            assert!(r.x0 >= area.x0 - e && r.x1 <= area.x1 + e);
            assert!(r.y0 >= area.y0 - e && r.y1 <= area.y1 + e);
        }
    }
}

#[test]
fn even_out_examples() {
    let items = row(&[(0.0, 10.0), (12.0, 22.0), (40.0, 50.0)]);
    let one = even_out(&items, 1);
    assert_dx(&one, &[-0.444444, 2.222222, -1.777778], 1e-5);
    assert_eq!(even_out(&items, 0), one);
    let eight = even_out(&items, EVEN_OUT_PASSES);
    assert_dx(&eight, &[-1.052366, 5.261829, -4.209463], 1e-5);
    assert_eq!(even_out(&items, 1000), even_out(&items, 64));
    let pile = row(&[(0.0, 10.0); 3]);
    assert_dx(&even_out(&pile, 8), &[-2.0, 0.0, 2.0], 1e-5);
    let even = row(&[(0.0, 10.0), (20.0, 30.0), (40.0, 50.0)]);
    assert_zero(&even_out(&even, 8), 3);
}

#[test]
fn even_out_keeps_the_mean_centre() {
    for seed in 0..50 {
        let items = random_items(seed, 12, 100.0, 20.0);
        let moves = even_out(&items, 20);
        assert!(moves.iter().map(|m| m.dx).sum::<f64>().abs() < 1e-6);
        assert!(moves.iter().map(|m| m.dy).sum::<f64>().abs() < 1e-6);
        assert_eq!(moves, even_out(&items, 20));
    }
}

#[test]
fn awkward_input() {
    for items in awkward() {
        let z = vec![0; items.len()];
        for cycle in [Cycle::Selection, Cycle::Stacking(&z), Cycle::Clockwise] {
            assert_sane(&items, &exchange(&items, cycle));
        }
        assert_sane(&items, &randomize(&items, 9, true, true));
        for passes in [0, 8, u32::MAX] {
            assert_sane(&items, &even_out(&items, passes));
        }
    }
}

#[test]
fn even_out_is_quick() {
    let items = random_items(3, 500, 1000.0, 60.0);
    let start = Instant::now();
    even_out(&items, EVEN_OUT_PASSES);
    let took = start.elapsed();
    println!("even_out, 500 items: {took:?}");
    assert!(cfg!(debug_assertions) || took < Duration::from_millis(200));
}
