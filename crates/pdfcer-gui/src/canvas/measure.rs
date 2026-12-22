//! # `canvas::measure` — the measure tools, as the canvas reaches them
//!
//! The tools live in `pdfcer_gui_measure::measure`, re-exported here whole.
//! The three verbs whose answer depends on which measure tool is armed take
//! that kind as a value in the crate; here they read it from the canvas tool.

pub use pdfcer_gui_measure::measure::*;

use crate::app::actions::Action;

/// The measure kind the canvas tool has armed, if it is a measure tool.
fn armed(ctx: &egui::Context) -> Option<MeasureKind> {
    crate::canvas::tool::selected(ctx).measure_kind()
}

/// Is the Set-scale pick armed on the page? The scale dialog's `out_on_page`.
pub(crate) fn scale_armed(ctx: &egui::Context) -> bool {
    armed(ctx) == Some(MeasureKind::Scale)
}

/// **Is there a gesture waiting for `measure.finish`?** The state behind the
/// `measure.finishable` condition.
#[must_use]
pub fn finishable(ctx: &egui::Context) -> bool {
    pdfcer_gui_measure::measure::finishable(ctx, armed(ctx))
}

/// **The `measure.finish` command's whole effect**, reporting whether it did
/// anything.
pub fn finish(ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
    pdfcer_gui_measure::measure::finish(ctx, armed(ctx), actions)
}

/// **Escape on an armed measure tool**: commit an open-ended run or abandon
/// the pick. Reports whether there was a gesture to take the key.
pub fn escape(ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
    pdfcer_gui_measure::measure::escape(ctx, armed(ctx), actions)
}

/// Snap-off assertions that need a live target provider; the stub provider is
/// an app test helper.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::targetstub::StubTargets;
    use pdfcer_core::vector::Point;
    use resolve::snapped;
    use state::MeasureState;

    /// **Snapping off means the raw pointer, unchanged.**
    #[test]
    fn the_master_toggle_off_returns_the_raw_point() {
        let mut st = MeasureState::for_kind(0, MeasureKind::Linear);
        st.snap_master = false;
        let raw = Point { x: 10.5, y: 20.25 };
        let targets = StubTargets::default();
        let map = pdfcer_gui_base::canvasmapping::PageMapping::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 300.0)),
            (200.0, 300.0),
            1.0,
        );
        let (at, candidate) = snapped(
            &st,
            raw,
            false,
            Some(&targets),
            0,
            &map,
            &markupsnap::PageSnap::default(),
        );
        assert_eq!(at, raw, "the pick is where the pointer was");
        assert!(candidate.is_none(), "nothing to draw an indicator for");
    }

    /// **Alt refuses the snap for one pick**, which is what makes a generous
    /// catch radius affordable — see `PageMapping::snap_tolerance`.
    #[test]
    fn alt_overrides_an_enabled_master_toggle() {
        let st = MeasureState::for_kind(0, MeasureKind::Linear);
        assert!(st.snap_master, "the toggle defaults on");
        let raw = Point { x: 1.0, y: 2.0 };
        let targets = StubTargets::default();
        let map = pdfcer_gui_base::canvasmapping::PageMapping::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 300.0)),
            (200.0, 300.0),
            1.0,
        );
        let (at, candidate) = snapped(
            &st,
            raw,
            true,
            Some(&targets),
            0,
            &map,
            &markupsnap::PageSnap::default(),
        );
        assert_eq!(at, raw);
        assert!(candidate.is_none());
    }
}
