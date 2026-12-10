mod common;
use common::*;
use pdfcer_align::Place::*;
use pdfcer_align::*;

const REFERENCES: [Reference; 7] = [
    Reference::First,
    Reference::Last,
    Reference::Biggest,
    Reference::Smallest,
    Reference::Page,
    Reference::Drawing,
    Reference::Selection,
];

fn abc() -> Vec<Item> {
    vec![
        item(0.0, 0.0, 10.0, 10.0),
        item(20.0, 5.0, 50.0, 25.0),
        item(60.0, 40.0, 64.0, 44.0),
    ]
}

fn areas() -> Areas {
    Areas {
        page: Some(Rect::new(100.0, 0.0, 700.0, 800.0)),
        drawing: Some(Rect::new(1.0, 2.0, 3.0, 4.0)),
    }
}

fn options(
    x: Option<Place>,
    y: Option<Place>,
    reference: Reference,
    as_group: bool,
) -> AlignOptions {
    AlignOptions {
        x,
        y,
        reference,
        as_group,
    }
}

#[test]
fn worked_examples() {
    use Reference::*;
    let check = |x, y, reference, as_group, want: [(f64, f64); 3]| {
        let o = options(x, y, reference, as_group);
        assert_moves(&align(&abc(), &o, &areas()), &want, 1e-9);
    };
    let start = Some(Start);
    check(
        start,
        None,
        First,
        false,
        [(0.0, 0.0), (-20.0, 0.0), (-60.0, 0.0)],
    );
    check(
        Some(End),
        None,
        Biggest,
        false,
        [(40.0, 0.0), (0.0, 0.0), (-14.0, 0.0)],
    );
    check(
        Some(Mid),
        Some(Mid),
        Selection,
        false,
        [(27.0, 17.0), (-3.0, 7.0), (-30.0, -20.0)],
    );
    check(
        Some(After),
        None,
        First,
        false,
        [(0.0, 0.0), (-10.0, 0.0), (-50.0, 0.0)],
    );
    check(
        None,
        Some(Before),
        Last,
        false,
        [(0.0, 30.0), (0.0, 15.0), (0.0, 0.0)],
    );
    check(start, None, Page, true, [(100.0, 0.0); 3]);
    check(
        start,
        None,
        First,
        true,
        [(0.0, 0.0), (-20.0, 0.0), (-20.0, 0.0)],
    );
    check(start, Some(End), Selection, true, [(0.0, 0.0); 3]);
}

#[test]
fn text_examples() {
    let mut items = abc();
    items[0].text = Some(Point::new(0.0, 10.0));
    items[2].text = Some(Point::new(9.0, 16.0));
    let first = [(0.0, 0.0), (0.0, 0.0), (0.0, -6.0)];
    // The biggest item has no text, so the biggest text item is the reference.
    for r in [Reference::First, Reference::Biggest] {
        assert_moves(&align_text(&items, Axis::Y, r), &first, 1e-9);
    }
    let lowest = [(0.0, 6.0), (0.0, 0.0), (0.0, 0.0)];
    assert_moves(
        &align_text(&items, Axis::Y, Reference::Selection),
        &lowest,
        1e-9,
    );
    let x = align_text(&items, Axis::X, Reference::Page);
    assert_dx(&x, &[0.0, 0.0, -9.0], 1e-9);
    // An invalid box only rules an item out of Biggest and Smallest.
    items[0].rect.x0 = f64::NAN;
    assert_moves(&align_text(&items, Axis::Y, Reference::First), &first, 1e-9);
    assert_eq!(align_text(&items, Axis::Y, Reference::Biggest)[0].dy, 6.0);
    items[0].text = Some(Point::new(f64::NAN, 0.0));
    assert_zero(&align_text(&items, Axis::Y, Reference::First), 3);
}

#[test]
fn references_pick_and_break_ties() {
    let items = [
        item(0.0, 0.0, 4.0, 1.0),
        item(0.0, 0.0, 2.0, 2.0),
        item(0.0, 0.0, 1.0, 4.0),
        item(0.0, 0.0, 2.0, 2.0),
    ];
    assert_eq!(reference_item(&items, Reference::Biggest), Some(0));
    assert_eq!(reference_item(&items, Reference::Smallest), Some(1));
    assert_eq!(reference_item(&items, Reference::Last), Some(3));
    assert_eq!(reference_item(&items, Reference::Selection), None);
    assert_eq!(reference_item(&[], Reference::First), None);
    let bad = Areas {
        page: Some(Rect::new(1.0, 0.0, 0.0, 0.0)),
        drawing: None,
    };
    for areas in [bad, Areas::default()] {
        assert_eq!(reference_rect(&items, Reference::Page, &areas), None);
        let o = options(Some(Start), None, Reference::Page, false);
        assert_zero(&align(&items, &o, &areas), 4);
    }
    assert_zero(&align(&items, &AlignOptions::default(), &areas()), 4);
}

/// Idempotence, translation, and the untouched axis, for one set of options.
fn check_invariants(items: &[Item], o: &AlignOptions, idempotent: bool) {
    let moves = align(items, o, &areas());
    assert!(moves.iter().all(|m| m.dy == 0.0));
    let shift = Move {
        dx: 64.0,
        dy: -32.0,
    };
    let shifted = moved(items, &vec![shift; items.len()]);
    let shifted_areas = Areas {
        page: areas().page.map(|p| p.moved(shift)),
        drawing: areas().drawing.map(|p| p.moved(shift)),
    };
    let want: Vec<_> = moves.iter().map(|m| (m.dx, m.dy)).collect();
    assert_moves(&align(&shifted, o, &shifted_areas), &want, 1e-9);
    if idempotent {
        let after = align(&moved(items, &moves), o, &areas());
        assert_dx(&after, &vec![0.0; items.len()], 1e-9);
    }
}

#[test]
fn invariants() {
    for seed in 0..50 {
        let items = random_items(seed, 7, 200.0, 40.0);
        for reference in REFERENCES {
            for (k, place) in [Start, Mid, End, Before, After].into_iter().enumerate() {
                for as_group in [false, true] {
                    let o = options(Some(place), None, reference, as_group);
                    check_invariants(&items, &o, reference.is_item() || k < 3);
                }
            }
        }
    }
}

#[test]
fn invalid_items_are_transparent() {
    for items in awkward() {
        let valid: Vec<Item> = items
            .iter()
            .copied()
            .filter(|i| i.rect.is_valid())
            .collect();
        for reference in REFERENCES {
            for axis in [Axis::X, Axis::Y] {
                let moves = align_text(&items, axis, reference);
                assert_eq!(moves.len(), items.len());
                assert!(moves.iter().all(|m| m.dx.is_finite() && m.dy.is_finite()));
            }
            for as_group in [false, true] {
                let o = options(Some(Mid), Some(After), reference, as_group);
                let moves = align(&items, &o, &areas());
                assert_sane(&items, &moves);
                let kept = items.iter().zip(&moves).filter(|(i, _)| i.rect.is_valid());
                let kept: Vec<Move> = kept.map(|(_, m)| *m).collect();
                assert_eq!(kept, align(&valid, &o, &areas()));
            }
        }
    }
}

#[test]
fn one_item() {
    let one = [item(5.0, 5.0, 6.0, 6.0)];
    let run = |r| align(&one, &options(Some(Start), None, r, true), &areas());
    assert_zero(&run(Reference::First), 1);
    assert_eq!(run(Reference::Page)[0].dx, 95.0);
}
