//! # `canvas::dimdrag` — ce dimension grips, as the canvas reaches them
//!
//! The drag arithmetic lives in `pdfcer_gui_measure::dimdrag`, re-exported
//! here whole. What stays is [`intent`], which reads the armed canvas tool:
//! the crate's vertex frame takes the answer as a value.

pub use pdfcer_gui_measure::dimdrag::*;

/// **What this frame's corner drag means**, from the armed tool and the live
/// modifiers. Only the Points tool lets Ctrl and Ctrl+Shift add or remove a
/// corner; every other tool moves it.
#[must_use]
pub fn intent(ctx: &egui::Context) -> VertexIntent {
    if !crate::canvas::tool::active(ctx).is_node() {
        return VertexIntent::Move;
    }
    let (ctrl, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
    match (ctrl, shift) {
        (true, false) => VertexIntent::Insert,
        (true, true) => VertexIntent::Remove,
        (false, _) => VertexIntent::Move,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::tool::CanvasTool;

    // ===========================================================================
    // Who is allowed to change how many corners there are
    // ===========================================================================

    /// One frame's [`intent`] for a given armed tool and modifier set.
    fn intent_with(tool: CanvasTool, modifiers: egui::Modifiers) -> VertexIntent {
        let ctx = egui::Context::default();
        crate::canvas::tool::select(&ctx, tool);
        let mut seen = VertexIntent::Move;
        let _ = ctx.run_ui(
            egui::RawInput {
                modifiers,
                ..Default::default()
            },
            |ui| seen = intent(ui.ctx()),
        );
        seen
    }

    const CTRL: egui::Modifiers = egui::Modifiers {
        command: true,
        ctrl: true,
        alt: false,
        shift: false,
        mac_cmd: false,
    };

    const CTRL_SHIFT: egui::Modifiers = egui::Modifiers {
        command: true,
        ctrl: true,
        alt: false,
        shift: true,
        mac_cmd: false,
    };

    /// **The safety, and the assertion worth more than the two below it.**
    #[test]
    fn ctrl_alone_cannot_change_how_many_corners_a_shape_has() {
        assert_eq!(intent_with(CanvasTool::Select, CTRL), VertexIntent::Move);
        assert_eq!(
            intent_with(CanvasTool::Select, CTRL_SHIFT),
            VertexIntent::Move
        );
        assert_eq!(intent_with(CanvasTool::Hand, CTRL), VertexIntent::Move);
    }

    /// With the Points tool armed, the two chords mean what the tool's own sentence
    /// says they mean — and an unmodified drag still moves the corner.
    #[test]
    fn the_points_tool_gives_ctrl_and_ctrl_shift_their_meanings() {
        assert_eq!(
            intent_with(CanvasTool::Node, egui::Modifiers::NONE),
            VertexIntent::Move,
            "an unmodified drag must still reshape"
        );
        assert_eq!(intent_with(CanvasTool::Node, CTRL), VertexIntent::Insert);
        assert_eq!(
            intent_with(CanvasTool::Node, CTRL_SHIFT),
            VertexIntent::Remove
        );
    }

    /// **The mode gate, entered EXPLICITLY.**
    #[test]
    fn the_points_tool_survives_review_and_still_retires_in_read() {
        use crate::app::modes::capability::Capabilities;
        let review = Capabilities {
            edit_content: false,
            author_markup: true,
            author_measure: true,
        };
        for (caps, retired, mode) in [
            (Capabilities::FULL, false, "Edit"),
            (review, false, "Review"),
            (Capabilities::NONE, true, "Read"),
        ] {
            let ctx = egui::Context::default();
            crate::canvas::tool::store_capabilities(&ctx, caps);
            crate::canvas::tool::select(&ctx, CanvasTool::Node);
            assert_eq!(
                crate::canvas::tool::retire_forbidden(&ctx, caps),
                retired,
                "the Points tool was handled wrongly in {mode}"
            );
            assert_eq!(
                crate::canvas::tool::selected(&ctx).is_node(),
                !retired,
                "the armed tool after the mode change is wrong in {mode}"
            );
        }
    }
}
