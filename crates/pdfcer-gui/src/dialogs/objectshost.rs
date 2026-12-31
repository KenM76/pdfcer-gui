//! # `dialogs::objectshost` — the Insert-image window's [`Host`]
//!
//! The canvas's pending placement, named once for `pdfcer_gui_objects`, whose
//! window cannot reach `canvas::placing`.

use pdfcer_gui_canvas::placing::{self, PlaceKind};
use pdfcer_gui_objectverbs::host::Host;

/// What the Insert-image window is handed when it opens.
pub(super) const HOST: Host = Host {
    image_placement_pending,
};

/// **Whether the window should draw nothing this frame** — derived from the
/// canvas's pending record, never stored, so whatever clears that record
/// brings the window back.
fn image_placement_pending(ctx: &egui::Context) -> bool {
    placing::pending(ctx).map(|p| p.kind) == Some(PlaceKind::Image)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Clearing the pending record un-hides the window, whatever
    /// cleared it.**
    #[test]
    fn hidden_follows_the_pending_record_and_nothing_else() {
        let ctx = egui::Context::default();
        assert!(
            !image_placement_pending(&ctx),
            "nothing pending, so nothing hidden"
        );
        placing::arm(&ctx, PlaceKind::Image, 0);
        assert!(image_placement_pending(&ctx), "armed, so hidden");
        placing::cancel(&ctx);
        assert!(
            !image_placement_pending(&ctx),
            "cancelled through a module the window never calls — and the window is back, \
             because its absence was never a fact of its own"
        );
    }

    /// A window is hidden only by a placement of ITS OWN kind: a Link
    /// placement must not blank the Insert-image window.
    #[test]
    fn a_placement_hides_only_the_window_that_asked_for_it() {
        let ctx = egui::Context::default();
        placing::arm(&ctx, PlaceKind::Link, 0);
        assert!(
            !image_placement_pending(&ctx),
            "a link placement is not this window's"
        );
        placing::cancel(&ctx);
        placing::arm(&ctx, PlaceKind::Image, 0);
        assert!(image_placement_pending(&ctx));
    }
}
