//! A text box with a leader line to the point it annotates (`/IT
//! /FreeTextCallout`, ISO 32000-2 §12.5.6.6).
//!
//! The operator drags from the point annotated to where the words go. The box
//! opens [`BOX_W`] by [`BOX_H`] points with the release point at the middle of
//! the edge that faces the target, slid back onto the page if it would leave
//! it; the box then grows downward while he
//! types, exactly as a plain text box does. [`attach`] turns the plain box
//! spec into the callout: `/Rect` widened to hold the leader, `/RD` putting
//! the box back where he saw it, and `/CL` from the target through a short
//! horizontal knee to the box.
//!
//! Coordinates are PDF user space, points.

use pdfcer_forms::annot_author::{FreeTextCallout, LineEnding, TextAnnotSpec};
use pdfcer_model::page_tree::Rect;

/// The width of a callout's box when it opens.
pub const BOX_W: f64 = 144.0;
/// The height of a callout's box when it opens: the release point sits at
/// half of it below the top edge, and stays there as the box grows down.
pub const BOX_H: f64 = 36.0;
/// The ending drawn at the target.
pub const ENDING: LineEnding = LineEnding::OpenArrow;
/// The horizontal run of the leader's knee from the box edge.
const KNEE: f64 = 18.0;
/// Room kept around the target for the ending's stroke.
const END_PAD: f64 = 10.0;
/// Shorter than this from target to release is a click, not a callout.
pub const MIN_DRAG: f64 = 12.0;

/// The box a release at `at` opens for a callout pointing at `target`: the
/// release point is the middle of the edge facing the target, unless that
/// would put the box past an edge of `page`, when it slides back onto it.
#[must_use]
pub fn box_at(target: (f64, f64), at: (f64, f64), page: Rect) -> Rect {
    let llx = if target.0 <= at.0 { at.0 } else { at.0 - BOX_W };
    let lly = at.1 - BOX_H / 2.0;
    let llx = llx.min(page.urx - BOX_W).max(page.llx);
    let lly = lly.min(page.ury - BOX_H).max(page.lly);
    Rect {
        llx,
        lly,
        urx: llx + BOX_W,
        ury: lly + BOX_H,
    }
}

/// Whether a drag from `target` to `at` is long enough to be a callout.
#[must_use]
pub fn is_drag(target: (f64, f64), at: (f64, f64)) -> bool {
    (at.0 - target.0).hypot(at.1 - target.1) >= MIN_DRAG
}

/// The leader for a box (possibly grown downward from [`box_at`]'s) pointing
/// at `target`: start, knee, and the point on the box edge.
#[must_use]
pub fn leader(text_box: Rect, target: (f64, f64)) -> FreeTextCallout {
    let centre = (text_box.llx + text_box.urx) / 2.0;
    let (edge, out) = if target.0 <= centre {
        (text_box.llx, -1.0)
    } else {
        (text_box.urx, 1.0)
    };
    let y = (text_box.ury - BOX_H / 2.0).max(text_box.lly);
    let end = (edge, y);
    let knee_x = edge + out * KNEE;
    // A knee only when the target lies beyond it; otherwise the line would
    // double back on itself.
    let knee = ((target.0 - knee_x) * out > 0.0).then_some((knee_x, y));
    FreeTextCallout::new(target, knee, end, ENDING, [0.0; 4])
}

/// `spec`, a plain `/FreeText` whose `/Rect` is the box, made a callout to
/// `target`. Any other spec is returned unchanged.
#[must_use]
pub fn attach(mut spec: TextAnnotSpec, target: (f64, f64)) -> TextAnnotSpec {
    if let TextAnnotSpec::FreeText { rect, frame, .. } = &mut spec {
        let text_box = *rect;
        let mut line = leader(text_box, target);
        let mut outer = text_box;
        let mut take = |(x, y): (f64, f64), pad: f64| {
            outer.llx = outer.llx.min(x - pad);
            outer.lly = outer.lly.min(y - pad);
            outer.urx = outer.urx.max(x + pad);
            outer.ury = outer.ury.max(y + pad);
        };
        take(target, END_PAD);
        if let Some(k) = line.knee {
            take(k, 0.0);
        }
        line.text_inset = [
            text_box.llx - outer.llx,
            outer.ury - text_box.ury,
            outer.urx - text_box.urx,
            text_box.lly - outer.lly,
        ];
        *rect = outer;
        frame.callout = Some(line);
    }
    spec
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A letter page.
    const PAGE: Rect = Rect {
        llx: 0.0,
        lly: 0.0,
        urx: 612.0,
        ury: 792.0,
    };

    #[test]
    fn the_box_opens_on_the_side_away_from_the_target() {
        let right = box_at((100.0, 100.0), (200.0, 300.0), PAGE);
        assert_eq!((right.llx, right.urx), (200.0, 200.0 + BOX_W));
        assert_eq!((right.lly, right.ury), (282.0, 318.0));
        let left = box_at((300.0, 100.0), (200.0, 300.0), PAGE);
        assert_eq!((left.llx, left.urx), (200.0 - BOX_W, 200.0));
    }

    #[test]
    fn the_leader_meets_the_box_where_the_operator_released() {
        let b = box_at((100.0, 100.0), (200.0, 300.0), PAGE);
        let l = leader(b, (100.0, 100.0));
        assert_eq!(l.start, (100.0, 100.0));
        assert_eq!(l.end, (200.0, 300.0));
        assert_eq!(l.knee, Some((182.0, 300.0)));
        // Grown downward, the end stays at the release height.
        let grown = Rect { lly: 200.0, ..b };
        assert_eq!(leader(grown, (100.0, 100.0)).end, (200.0, 300.0));
    }

    #[test]
    fn no_knee_when_the_target_is_inside_it() {
        let b = box_at((195.0, 100.0), (200.0, 300.0), PAGE);
        assert_eq!(leader(b, (195.0, 100.0)).knee, None);
    }

    #[test]
    fn attaching_keeps_the_box_where_it_was_drawn() {
        use crate::wordmarkup::{self as w, TextAnnotKind};
        let b = box_at((100.0, 100.0), (200.0, 300.0), PAGE);
        let spec = w::spec(
            TextAnnotKind::TextBox,
            b,
            "note",
            pdfcer_forms::annot_author::StampName::Approved,
            &w::DEFAULT_STICKY_ICON,
            w::DEFAULT_STAMP_SIZE,
            pdfcer_forms::annot_author::Color::Gray(0.0),
        )
        .expect("a text box");
        let TextAnnotSpec::FreeText { rect, frame, .. } = attach(spec, (100.0, 100.0)) else {
            panic!("still a text box");
        };
        let line = frame.callout.expect("a callout");
        assert_eq!((rect.llx, rect.lly), (90.0, 90.0));
        assert_eq!((rect.urx, rect.ury), (b.urx, b.ury));
        let [l, t, r, bottom] = line.text_inset;
        assert_eq!((rect.llx + l, rect.ury - t), (b.llx, b.ury));
        assert_eq!((rect.urx - r, rect.lly + bottom), (b.urx, b.lly));
    }

    #[test]
    fn the_box_stays_on_the_page() {
        let b = box_at((500.0, 100.0), (560.0, 785.0), PAGE);
        assert_eq!((b.urx, b.ury), (612.0, 792.0));
        assert_eq!((b.llx, b.lly), (612.0 - BOX_W, 792.0 - BOX_H));
    }

    #[test]
    fn a_short_drag_is_not_a_callout() {
        assert!(!is_drag((0.0, 0.0), (5.0, 5.0)));
        assert!(is_drag((0.0, 0.0), (20.0, 0.0)));
    }
}
