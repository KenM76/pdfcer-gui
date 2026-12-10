mod common;
use common::*;
use pdfcer_align::*;

const SPOTS: [Spot; 3] = [Spot::Start, Spot::Mid, Spot::End];

#[test]
fn worked_examples() {
    let abc = row(&[(0.0, 10.0), (12.0, 32.0), (90.0, 100.0)]);
    let run = |items: &[Item], how| distribute(items, Axis::X, how);
    let cases = [
        (Spread::Spots(Spot::Start), 33.0),
        (Spread::Spots(Spot::Mid), 28.0),
        (Spread::Spots(Spot::End), 23.0),
        (Spread::Gaps(None), 28.0),
    ];
    for (how, dx) in cases {
        let moves = run(&abc, how);
        assert_dx(&moves, &[0.0, dx, 0.0], 1e-9);
        assert!(moves[0].is_zero() && moves[2].is_zero());
        assert_zero(&run(&abc[..2], how), 2);
    }
    let set = |g| Spread::Gaps(Some(g));
    assert_dx(&run(&abc, set(5.0)), &[0.0, 3.0, -50.0], 1e-9);
    assert_dx(&run(&abc, set(-2.0)), &[0.0, -4.0, -64.0], 1e-9);
    assert_dx(&run(&abc[..2], set(5.0)), &[0.0, 3.0], 1e-9);
    let crowd = row(&[(0.0, 50.0), (10.0, 60.0), (40.0, 70.0)]);
    assert_dx(&run(&crowd, Spread::Gaps(None)), &[0.0, 10.0, 0.0], 1e-9);
    for spot in SPOTS {
        assert_zero(&run(&row(&[(3.0, 9.0); 5]), Spread::Spots(spot)), 5);
    }
}

#[test]
fn works_down_and_out_of_order() {
    let items = [0.0, 90.0, 12.0].map(|y| item(0.0, y, 1.0, y + 10.0));
    let moves = distribute(&items, Axis::Y, Spread::Spots(Spot::Start));
    assert_moves(&moves, &[(0.0, 0.0), (0.0, 0.0), (0.0, 33.0)], 1e-9);
}

#[track_caller]
fn assert_same_order(before: &[Item], after: &[Item], key: impl Fn(&Item) -> f64) {
    let order = |items: &[Item]| {
        let mut idx: Vec<usize> = (0..items.len()).collect();
        idx.sort_by(|&a, &b| key(&items[a]).total_cmp(&key(&items[b])));
        idx
    };
    assert_eq!(order(before), order(after));
}

#[test]
fn spots_are_idempotent_and_keep_order() {
    for seed in 0..100 {
        let items = random_items(seed, 9, 300.0, 50.0);
        for axis in [Axis::X, Axis::Y] {
            for spot in SPOTS {
                let how = Spread::Spots(spot);
                let after = moved(&items, &distribute(&items, axis, how));
                let again = distribute(&after, axis, how);
                assert_moves(&again, &[(0.0, 0.0); 9], 1e-9);
                assert_same_order(&items, &after, |i| i.rect.spot(axis, spot));
            }
            let after = moved(&items, &distribute_text(&items, axis));
            let again = distribute_text(&after, axis);
            assert_moves(&again, &[(0.0, 0.0); 9], 1e-9);
            assert_same_order(&items, &after, |i| i.text.unwrap().along(axis));
        }
    }
}

#[test]
fn equal_gaps_are_equal() {
    for seed in 0..50 {
        let items = random_items(seed, 6, 300.0, 50.0);
        let after = moved(&items, &distribute(&items, Axis::X, Spread::Gaps(None)));
        let mut order: Vec<usize> = (0..6).collect();
        let mid = |i: usize| items[i].rect.center().x;
        order.sort_by(|&a, &b| mid(a).total_cmp(&mid(b)));
        let gap = |w: &[usize]| after[w[1]].rect.x0 - after[w[0]].rect.x1;
        let gaps: Vec<f64> = order.windows(2).map(gap).collect();
        assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 1e-9), "{gaps:?}");
    }
}

#[test]
fn text_ignores_the_rest() {
    let mut items = random_items(1, 4, 10.0, 5.0);
    for (it, x) in items.iter_mut().zip([0.0, 1.0, 5.0, 10.0]) {
        it.text = Some(Point::new(x, 0.0));
    }
    items[2].text = None;
    items[1].rect.x1 = f64::NAN;
    let moves = distribute_text(&items, Axis::X);
    assert_dx(&moves, &[0.0, 4.0, 0.0, 0.0], 1e-9);
    items[3].text = None;
    assert_zero(&distribute_text(&items, Axis::X), 4);
}

#[test]
fn awkward_input() {
    for items in awkward() {
        for axis in [Axis::X, Axis::Y] {
            for spot in SPOTS {
                assert_sane(&items, &distribute(&items, axis, Spread::Spots(spot)));
            }
            assert_sane(&items, &distribute(&items, axis, Spread::Gaps(None)));
            for g in BAD_NUMBERS {
                let moves = distribute(&items, axis, Spread::Gaps(Some(g)));
                assert_sane(&items, &moves);
                assert!(g.is_finite() || moves.iter().all(|m| m.is_zero()));
            }
            assert_sane(&items, &distribute_text(&items, axis));
        }
    }
}
