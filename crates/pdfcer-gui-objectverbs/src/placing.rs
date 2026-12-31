//! # `placing` — **how a window offers to step aside**
//!
//! `OPERATOR_REQUESTS.md` **O66**:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/placing.md`.

use crate::text::placing as t;

/// A dialog's offer to step aside, and its one piece of state.
#[derive(Default)]
pub struct PlaceHandoff {
    /// Set by [`Self::button`], drained by [`Self::take_request`].
    requested: bool,
}

impl std::fmt::Debug for PlaceHandoff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlaceHandoff")
            .field("requested", &self.requested)
            .finish()
    }
}

impl PlaceHandoff {
    /// Draw the offer: a button, its tooltip, and the note under it.
    pub fn button(&mut self, ui: &mut egui::Ui, region: &'static str) {
        let button = ui
            .button(t::place_button())
            .on_hover_text(t::place_tooltip());
        pdfcer_gui_base::diag::ui_rect(region, button.rect);
        if button.clicked() {
            self.requested = true;
        }
        ui.label(egui::RichText::new(t::place_note()).small().weak());
    }

    /// Take the operator's request, if they made one this frame.
    pub fn take_request(&mut self) -> bool {
        std::mem::take(&mut self.requested)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The request is an edge and is drained once.
    #[test]
    fn a_request_fires_once() {
        let mut handoff = PlaceHandoff { requested: true };
        assert!(handoff.take_request());
        assert!(
            !handoff.take_request(),
            "a request left set re-arms the placement the frame after the window returns"
        );
    }
}
