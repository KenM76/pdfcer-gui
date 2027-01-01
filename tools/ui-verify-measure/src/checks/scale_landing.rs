//! Where a dragged object landed on screen, in logical points.
//!
//! Contract: the grip box is the measure while it is published whole. Past
//! [`WHOLE_BOX`] the application pins the box's far edges, so they no longer
//! move with the object; there the committed move times the zoom is used.

use crate::checks::scale_aim::current_zoom;
use crate::error::Result;
use crate::geom::LRect;
use crate::launch::Session;

/// The widest grip box whose edges are published where they really are: twice
/// `farlines::REACH`.
const WHOLE_BOX: f32 = 131_072.0;

/// How far an object moved, and what says so.
pub(super) struct Landing {
    pub moved: (f32, f32),
    pub source: &'static str,
}

impl Landing {
    /// Whether both axes moved `wanted`, within `tolerance` as a fraction.
    pub fn within(&self, wanted: f32, tolerance: f32) -> bool {
        [self.moved.0, self.moved.1]
            .iter()
            .all(|d| (d - wanted).abs() / wanted <= tolerance)
    }
}

/// The landing of the drag that committed `raw`, a `canvas-move` line. `None`
/// when a grip box is missing, or is pinned and `raw` names no move.
pub(super) fn landed(
    session: &Session,
    before: Option<LRect>,
    after: Option<LRect>,
    raw: &str,
) -> Result<Option<Landing>> {
    let (Some(b), Some(a)) = (before, after) else {
        return Ok(None);
    };
    if [b.width(), b.height(), a.width(), a.height()]
        .iter()
        .all(|side| *side < WHOLE_BOX)
    {
        return Ok(Some(Landing {
            moved: (a.min.x - b.min.x, a.min.y - b.min.y),
            source: "the grip box moved",
        }));
    }
    let zoom = current_zoom(session)?;
    Ok(committed(raw).map(|(dx, dy)| Landing {
        // Page space runs up, the screen runs down.
        moved: (dx * zoom, -dy * zoom),
        source: "the committed move is",
    }))
}

/// The full-precision page-space move inside a `canvas-move` line's action.
/// The line's own `dx=` has four decimals, too few at deep zoom.
fn committed(raw: &str) -> Option<(f32, f32)> {
    let field = |name: &str| {
        let rest = raw.split_once(name)?.1;
        let end = rest.find([',', ' ', '}']).unwrap_or(rest.len());
        rest[..end].parse().ok()
    };
    Some((field(" dx: ")?, field(" dy: ")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_move_is_read_from_the_action_not_the_rounded_fields() {
        let raw = "pdfcer-diag canvas-move page=0 dx=0.0018 dy=-0.0018 \
                   action=Vector(MoveSelection { page: 0, dx: 0.001826246, dy: -0.001826246 })";
        assert_eq!(committed(raw), Some((0.001_826_246, -0.001_826_246)));
        assert_eq!(committed("canvas-move dx=1 dy=2"), None);
    }

    #[test]
    fn an_axis_that_did_not_move_has_not_landed() {
        let still = Landing {
            moved: (0.0, 40.0),
            source: "",
        };
        assert!(!still.within(40.0, 0.3));
    }
}
