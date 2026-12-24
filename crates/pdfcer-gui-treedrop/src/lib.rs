//! # `pdfcer_gui_treedrop` — where a drag over a drawn tree would land, and its caret
//!
//! The three-band split of a row, the bottom of a row's subtree and the
//! insertion line every reorderable tree paints: the Layers panel's and the
//! Bookmarks panel's. Geometry and paint only; what a landing means is
//! each tree's own.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-treedrop/lib.md`.

use egui::{Rect, Ui};

/// How thick the insertion caret is drawn, in points.
pub const CARET_PTS: f32 = 2.0;

/// How much of the caret's colour survives when the drop would change nothing.
pub const CARET_DIMMED: f32 = 0.35;

/// How much survives when the drop would be **refused**.
pub const CARET_REFUSED: f32 = 0.15;

/// Which third of a row the pointer is in, and therefore which placement.
///
/// The conventional three-band split every tree control uses. See the module
/// header's table, and its note on why the middle band is `LastChild`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    /// The top quarter — land in front of this row, beside it.
    Before,
    /// The middle half — land inside this row, at the end of whatever is
    /// already there.
    Into,
    /// The bottom quarter — land behind this row, beside it.
    After,
}

/// Fraction of a row's height each edge band occupies.
const EDGE_BAND: f32 = 0.25;

/// Which band `y` falls in, within `rect`.
#[must_use]
pub fn band_at(rect: Rect, y: f32) -> Band {
    let height = rect.height();
    if height <= 0.0 {
        return Band::Into;
    }
    let edge = height * EDGE_BAND;
    if y < rect.top() + edge {
        Band::Before
    } else if y > rect.bottom() - edge {
        Band::After
    } else {
        Band::Into
    }
}

/// The bottom of `rows[index]`'s subtree, as drawn: the last row after it that
/// is deeper. `depth` and `bottom` read a row.
#[must_use]
pub fn subtree_bottom_by<R>(
    rows: &[R],
    index: usize,
    depth: impl Fn(&R) -> usize,
    bottom: impl Fn(&R) -> f32,
) -> f32 {
    let Some(anchor) = rows.get(index) else {
        return 0.0;
    };
    let level = depth(anchor);
    let mut lowest = bottom(anchor);
    for row in &rows[index.saturating_add(1)..] {
        if depth(row) <= level {
            break;
        }
        lowest = bottom(row);
    }
    lowest
}

/// What releasing on a landing would do — the three answers the caret has to
/// be able to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landing {
    /// The dragged row would move. The caret is drawn at full strength.
    Lands,
    /// The row is already there. Dimmed; the release raises nothing and
    /// says nothing.
    NoChange,
    /// The destination is the row itself or somewhere inside it. Fainter
    /// still; the release **raises the move anyway**, so the engine can refuse
    /// it and the refusal can be worded.
    OwnSubtree,
}

/// The insertion line along `caret`'s top edge, at the strength `landing`
/// earns; shared by every reorderable tree.
pub fn paint_line(ui: &Ui, caret: Rect, landing: Landing) {
    let base = egui_shell::theme::Theme::canvas_selection_ink(ui.ctx());
    let colour = match landing {
        Landing::Lands => base,
        Landing::NoChange => base.gamma_multiply(CARET_DIMMED),
        Landing::OwnSubtree => base.gamma_multiply(CARET_REFUSED),
    };
    ui.painter().line_segment(
        [caret.left_top(), caret.right_top()],
        egui::Stroke::new(CARET_PTS, colour),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Pos2;

    /// **The three bands are three, and the edges are quarters.**
    #[test]
    fn the_row_splits_into_before_into_and_after() {
        let rect = Rect::from_min_max(Pos2::new(0.0, 100.0), Pos2::new(200.0, 120.0));
        assert_eq!(band_at(rect, 100.0), Band::Before, "the very top");
        assert_eq!(band_at(rect, 104.0), Band::Before, "inside the top quarter");
        assert_eq!(band_at(rect, 106.0), Band::Into, "past it");
        assert_eq!(band_at(rect, 110.0), Band::Into, "dead centre");
        assert_eq!(band_at(rect, 114.0), Band::Into, "still the middle half");
        assert_eq!(band_at(rect, 116.0), Band::After, "into the bottom quarter");
        assert_eq!(band_at(rect, 120.0), Band::After, "the very bottom");
        // The middle band is the widest, which is the conventional weighting.
        let edge = rect.height() * EDGE_BAND;
        assert!(
            rect.height() - 2.0 * edge > edge,
            "the nesting band must be wider than either edge band"
        );
    }

    /// A degenerate row answers the middle rather than inventing a boundary.
    #[test]
    fn a_zero_height_row_is_all_middle() {
        let flat = Rect::from_min_max(Pos2::new(0.0, 50.0), Pos2::new(200.0, 50.0));
        assert_eq!(band_at(flat, 50.0), Band::Into);
    }

    /// **The three landings are three distinct answers**, so a match on them
    /// cannot silently collapse.
    #[test]
    fn the_three_landings_are_distinguishable() {
        assert_ne!(Landing::Lands, Landing::NoChange);
        assert_ne!(Landing::NoChange, Landing::OwnSubtree);
        assert_ne!(Landing::Lands, Landing::OwnSubtree);
    }

    /// **The three dimming ratios are three**, and they are ordered.
    #[test]
    fn a_refused_landing_is_fainter_than_one_that_merely_does_nothing() {
        const {
            assert!(CARET_REFUSED < CARET_DIMMED);
            assert!(CARET_DIMMED < 1.0);
            // Faint is not invisible: a caret nobody can see is the "no caret
            // at all" this module's constants exist to refuse.
            assert!(CARET_REFUSED > 0.0);
        }
    }
}
