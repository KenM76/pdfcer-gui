mod common;
use common::BAD_NUMBERS;
use pdfcer_align::HandleSpot::*;
use pdfcer_align::Place::{After, Before, End, Mid, Start};
use pdfcer_align::*;

#[test]
fn mode_cycle() {
    use CanvasMode::*;
    let cycle = |selected, rotate| [Transform, Rotate, LineUp].map(|m| m.next(selected, rotate));
    assert_eq!(cycle(2, true), [Rotate, LineUp, Transform]);
    assert_eq!(cycle(2, false), [LineUp, LineUp, Transform]);
    assert_eq!(cycle(1, true), [Rotate, Transform, Transform]);
    assert_eq!(cycle(0, false), [Transform; 3]);
}

#[test]
fn actions() {
    let cases = [
        (Left, Some(Start), None, Some(Before), None),
        (Right, Some(End), None, Some(After), None),
        (Top, None, Some(Start), None, Some(Before)),
        (Bottom, None, Some(End), None, Some(After)),
        (
            TopLeft,
            Some(Start),
            Some(Start),
            Some(Before),
            Some(Before),
        ),
        (TopRight, Some(End), Some(Start), Some(After), Some(Before)),
        (
            BottomLeft,
            Some(Start),
            Some(End),
            Some(Before),
            Some(After),
        ),
        (BottomRight, Some(End), Some(End), Some(After), Some(After)),
        (Center, Some(Mid), Some(Mid), Some(Mid), None),
    ];
    for (handle, x, y, shift_x, shift_y) in cases {
        let click = handle.options(false, Reference::Page, true);
        assert_eq!((click.x, click.y), (x, y));
        assert_eq!(click.reference, Reference::Page);
        assert!(click.as_group);
        let shift = handle.options(true, Reference::Page, false);
        assert_eq!((shift.x, shift.y), (shift_x, shift_y));
        let sits_beside = handle != Center;
        let want = if sits_beside {
            Reference::First
        } else {
            Reference::Page
        };
        assert_eq!(shift.reference, want);
        let kept = handle.options(true, Reference::Biggest, false).reference;
        assert_eq!(kept, Reference::Biggest);
    }
}

#[test]
fn boxes_and_hits() {
    let tiny = Rect::new(100.0, 100.0, 100.0, 300.0);
    assert_eq!(handle_box(tiny), Rect::new(70.0, 100.0, 130.0, 300.0));
    let r = Rect::new(0.0, 0.0, 200.0, 100.0);
    assert_eq!(handle_box(r), r);
    for h in HandleSpot::ALL {
        assert_eq!(hit_handle(r, h.position(r)), Some(h));
    }
    assert_eq!(hit_handle(r, Point::new(10.0, 0.0)), Some(TopLeft));
    assert_eq!(hit_handle(r, Point::new(10.1, 0.0)), None);
    assert_eq!(hit_handle(r, Point::new(95.0, 45.0)), Some(Center));
    // The handles of a small box sit on the grown one.
    assert_eq!(hit_handle(tiny, Point::new(70.0, 200.0)), Some(Left));
    assert_eq!(hit_handle(tiny, Point::new(85.0, 200.0)), None);
}

#[test]
fn awkward_input() {
    let r = Rect::new(0.0, 0.0, 200.0, 100.0);
    for g in BAD_NUMBERS {
        assert_eq!(hit_handle(r, Point::new(g, 0.0)), None);
        assert_eq!(
            hit_handle(Rect::new(0.0, 0.0, g, 1.0), Point::new(0.0, 0.0)),
            None
        );
        handle_box(Rect::new(g, g, g, g));
        Center.position(Rect::new(g, g, g, g));
    }
    let backwards = Rect::new(5.0, 0.0, 0.0, 5.0);
    assert_eq!(handle_box(backwards), backwards);
}
