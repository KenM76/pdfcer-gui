mod common;
use common::*;
use pdfcer_align::*;

#[test]
fn validity() {
    assert!(Rect::new(0.0, 0.0, 0.0, 0.0).is_valid());
    assert!(Rect::new(-1e8, 0.0, 1e8, 0.0).is_valid());
    assert!(!Rect::new(0.0, 0.0, 1.1e8, 0.0).is_valid());
    assert!(!Rect::new(0.0, 1.0, 1.0, 0.0).is_valid());
    assert!(!Rect::new(0.0, 0.0, f64::NAN, 1.0).is_valid());
    assert!(!Point::new(f64::INFINITY, 0.0).is_valid());
    assert!(!Point::new(0.0, -1.1e8).is_valid());
}

#[test]
fn boxes() {
    let r = Rect::new(1.0, 2.0, 5.0, 10.0);
    assert_eq!((r.width(), r.height()), (4.0, 8.0));
    assert_eq!(r.center(), Point::new(3.0, 6.0));
    assert_eq!(r.range(Axis::Y), (2.0, 10.0));
    let union = r.union(Rect::new(0.0, 3.0, 1.0, 11.0));
    assert_eq!(union, Rect::new(0.0, 2.0, 5.0, 11.0));
    for s in [Spot::Start, Spot::Mid, Spot::End] {
        assert_eq!(r.spot(Axis::X, s), 1.0 + 4.0 * s.fraction());
    }
    assert_eq!(Axis::Y.other(), Axis::X);
    assert!(Move::default().is_zero());
}

#[test]
fn bounds_skip_invalid() {
    let items = [item(f64::NAN, 0.0, 1.0, 1.0), item(2.0, 2.0, 3.0, 3.0)];
    assert_eq!(bounds(&items), Some(items[1].rect));
    assert_eq!(bounds(&items[..1]), None);
}
