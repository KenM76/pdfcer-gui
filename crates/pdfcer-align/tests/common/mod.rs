#![allow(dead_code)]

use pdfcer_align::*;

pub fn item(x0: f64, y0: f64, x1: f64, y1: f64) -> Item {
    Item::new(Rect::new(x0, y0, x1, y1))
}

/// Boxes on one row, y 0..10.
pub fn row(spans: &[(f64, f64)]) -> Vec<Item> {
    spans.iter().map(|&(a, b)| item(a, 0.0, b, 10.0)).collect()
}

/// Squares of one size at the given top-left corners.
pub fn squares(corners: &[(f64, f64)], size: f64) -> Vec<Item> {
    let make = |&(x, y): &(f64, f64)| item(x, y, x + size, y + size);
    corners.iter().map(make).collect()
}

#[track_caller]
pub fn assert_moves(got: &[Move], want: &[(f64, f64)], tol: f64) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (m, w) in got.iter().zip(want) {
        let near = (m.dx - w.0).abs() <= tol && (m.dy - w.1).abs() <= tol;
        assert!(near, "got {got:?}\nwant {want:?}");
    }
}

#[track_caller]
pub fn assert_dx(got: &[Move], want: &[f64], tol: f64) {
    let want: Vec<_> = want.iter().map(|&x| (x, 0.0)).collect();
    assert_moves(got, &want, tol);
}

#[track_caller]
pub fn assert_zero(got: &[Move], len: usize) {
    assert_eq!(got.len(), len);
    assert!(got.iter().all(|m| m.is_zero()), "{got:?}");
}

pub fn moved(items: &[Item], moves: &[Move]) -> Vec<Item> {
    let shift = |(it, m): (&Item, &Move)| Item {
        rect: it.rect.moved(*m),
        text: it.text.map(|p| Point::new(p.x + m.dx, p.y + m.dy)),
    };
    items.iter().zip(moves).map(shift).collect()
}

pub fn random_items(seed: u64, n: usize, area: f64, size: f64) -> Vec<Item> {
    let mut g = SplitMix64::new(seed);
    let mut make = || {
        let (x, y) = (g.next_unit() * area, g.next_unit() * area);
        let (w, h) = (g.next_unit() * size, g.next_unit() * size);
        let mut it = item(x, y, x + w, y + h);
        it.text = Some(Point::new(x, y + h));
        it
    };
    (0..n).map(|_| make()).collect()
}

/// Awkward inputs: empty, single, all invalid, and valid items among invalid ones.
pub fn awkward() -> Vec<Vec<Item>> {
    let (nan, inf) = (f64::NAN, f64::INFINITY);
    let text = |p: Point| Item {
        rect: Rect::new(0.0, 0.0, 5.0, 5.0),
        text: Some(p),
    };
    let bad = vec![
        item(nan, 0.0, 1.0, 1.0),
        item(0.0, -inf, inf, 1.0),
        item(5.0, 0.0, 1.0, 1.0),
        item(0.0, 0.0, 2e8, 1.0),
    ];
    let mut mixed = bad.clone();
    mixed.extend(random_items(5, 4, 20.0, 10.0));
    mixed.insert(6, item(nan, nan, nan, nan));
    mixed.push(text(Point::new(nan, inf)));
    mixed.extend([item(3.0, 3.0, 3.0, 3.0), item(-1e8, -1e8, 1e8, 1e8)]);
    vec![
        vec![],
        vec![item(1.0, 2.0, 3.0, 4.0)],
        vec![text(Point::new(1.0, 1.0))],
        bad,
        mixed,
        vec![item(0.0, 0.0, 0.0, 0.0); 4],
    ]
}

pub const BAD_NUMBERS: [f64; 5] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::MAX,
    f64::MIN,
];

/// Right length, all finite, and invalid items left alone.
#[track_caller]
pub fn assert_sane(items: &[Item], moves: &[Move]) {
    assert_eq!(items.len(), moves.len());
    for (it, m) in items.iter().zip(moves) {
        assert!(m.dx.is_finite() && m.dy.is_finite(), "{moves:?}");
        assert!(it.rect.is_valid() || m.is_zero(), "{moves:?}");
    }
}
