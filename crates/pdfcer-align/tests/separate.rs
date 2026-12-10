mod common;
use common::*;
use pdfcer_align::*;
use std::time::{Duration, Instant};

#[test]
fn worked_examples() {
    let pair = row(&[(0.0, 10.0), (6.0, 16.0)]);
    assert_dx(&separate(&pair, 0.0, 0.0), &[-2.0, 2.0], 1e-9);
    assert_dx(&separate(&pair, 2.0, 2.0), &[-3.0, 3.0], 1e-9);
    assert_dx(&separate(&pair, -50.0, -50.0), &[-2.0, 2.0], 1e-9);
    let nested = [item(0.0, 0.0, 100.0, 100.0), item(40.0, 45.0, 50.0, 55.0)];
    assert_dx(&separate(&nested, 0.0, 0.0), &[25.0, -25.0], 1e-9);
    let same = row(&[(0.0, 10.0); 3]);
    assert_dx(&separate(&same, 0.0, 0.0), &[-10.0, 10.0, 0.0], 1e-3);
    let touching = row(&[(0.0, 10.0), (10.0, 20.0)]);
    assert_zero(&separate(&touching, 0.0, 0.0), 2);
}

/// Checks the spacing directly, independent of the crate's own predicate.
#[track_caller]
fn assert_clear(items: &[Item], h: f64, v: f64) {
    for (i, a) in items.iter().enumerate() {
        for b in &items[i + 1..] {
            let (a, b) = (a.rect, b.rect);
            let x = (a.x1 - b.x0).min(b.x1 - a.x0) + h;
            let y = (a.y1 - b.y0).min(b.y1 - a.y0) + v;
            assert!(x <= 1.0001e-6 || y <= 1.0001e-6, "{a:?} {b:?}");
        }
    }
    assert!(!any_overlap(items, h, v));
}

#[test]
fn the_guarantee_holds() {
    for seed in 0..150 {
        let items = random_items(seed, 60, 100.0, 30.0);
        for (h, v) in [(3.0, 2.0), (0.0, 0.0)] {
            let moves = separate(&items, h, v);
            assert_sane(&items, &moves);
            assert_clear(&moved(&items, &moves), h, v);
        }
    }
}

#[test]
fn clear_items_never_move() {
    for seed in 0..50 {
        let items = random_items(seed, 40, 100.0, 20.0);
        let clear = moved(&items, &separate(&items, 3.0, 2.0));
        assert_zero(&separate(&clear, 3.0 - 1e-9, 2.0 - 1e-9), 40);
        let mut with_loner = items.clone();
        with_loner.push(item(9e4, 9e4, 9.1e4, 9.1e4));
        assert!(separate(&with_loner, 3.0, 2.0)[40].is_zero());
    }
}

#[test]
fn identical_piles_come_apart() {
    for n in [2, 5, 20, 80] {
        let pile = vec![item(0.0, 0.0, 10.0, 10.0); n];
        assert_clear(&moved(&pile, &separate(&pile, 1.0, 1.0)), 1.0, 1.0);
    }
    let points = vec![item(5.0, 5.0, 5.0, 5.0); 6];
    assert_zero(&separate(&points, 0.0, 0.0), 6);
    assert_clear(&moved(&points, &separate(&points, 4.0, 4.0)), 4.0, 4.0);
}

#[test]
fn awkward_input() {
    for items in awkward() {
        assert_sane(&items, &separate(&items, 3.0, 2.0));
        for g in BAD_NUMBERS {
            let moves = separate(&items, g, 1.0);
            assert_sane(&items, &moves);
            assert_sane(&items, &separate(&items, 1.0, g));
            if !g.is_finite() {
                assert_zero(&moves, items.len());
                assert!(!any_overlap(&items, g, 0.0));
            }
        }
    }
}

#[test]
fn separate_is_quick() {
    for area in [1000.0, 10.0] {
        let items = random_items(3, 500, area, 60.0);
        let start = Instant::now();
        let moves = separate(&items, 6.0, 6.0);
        let took = start.elapsed();
        println!("separate, 500 items in {area}: {took:?}");
        assert_clear(&moved(&items, &moves), 6.0, 6.0);
        assert!(cfg!(debug_assertions) || took < Duration::from_millis(200));
    }
}
