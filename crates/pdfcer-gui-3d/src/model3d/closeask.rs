//! # `model3d::closeask` — asking before a 3D window's document closes
//!
//! The 3D model viewer is a window of its own, beside the document it was
//! opened from. Closing that document's tab, or the program, asks first:
//! *Close both* or *Cancel* for a tab, *Close* or *Cancel* for the program.
//! No answer keeps the viewer open on its own, because it reads its saved
//! views from the document and writes into it. Closing the viewer itself
//! asks nothing and leaves the document open.
//!
//! Design: `docs/modules/pdfcer-gui/dialogs/close_model.md`.

use std::path::Path;

/// What is closing while the viewer is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// The tab of the viewer's document.
    Tab,
    /// The program.
    Quit,
}

impl Closing {
    /// The trace token for it.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::Tab => "tab",   // ui-text-exempt: trace token, never displayed
            Self::Quit => "quit", // ui-text-exempt: trace token, never displayed
        }
    }
}

/// The region the question's body publishes.
pub const REGION_BODY: &str = "dialog:close_model"; // ui-text-exempt: trace region name, never displayed

/// The question, while it is up.
pub struct CloseModelAsk {
    closing: Closing,
    /// The sentence it asks, built once from the document's file name.
    question: String,
}

impl CloseModelAsk {
    /// Ask about `closing`, for the viewer of the document at `owner`.
    pub fn new(closing: Closing, owner: &Path) -> Self {
        use crate::text::model3dclose as t;
        let question = match &closing {
            Closing::Tab => t::question_tab(&owner.file_name().map_or_else(
                || t::untitled().to_owned(),
                |n| n.to_string_lossy().into_owned(),
            )),
            Closing::Quit => t::question_quit().to_owned(),
        };
        Self { closing, question }
    }

    /// What it asks about.
    pub const fn closing(&self) -> Closing {
        self.closing
    }

    /// Draw it. `Some(true)` once the operator chose to close, `Some(false)`
    /// on Cancel, Escape or the window's ✕.
    pub fn show(&self, ctx: &egui::Context) -> Option<bool> {
        use crate::text::model3dclose as t;
        let (accept, hover) = match self.closing {
            Closing::Tab => (t::close_both(), t::close_both_hover()),
            Closing::Quit => (t::close(), t::close_hover()),
        };
        let (frame, (close, cancel)) = pdfcer_gui_base::dialoghost::Host::new(
            "close-model", // ui-text-exempt: a viewport key, never displayed
            t::title(),
            egui::vec2(420.0, 170.0),
            egui::vec2(380.0, 150.0),
        )
        .show(ctx, |ui| {
            pdfcer_gui_base::diag::ui_rect(REGION_BODY, ui.max_rect());
            ui.label(&self.question);
            ui.add_space(4.0);
            ui.small(t::why_not_kept());
            ui.add_space(8.0);
            let (close, cancel, _) = pdfcer_gui_base::dialoghost::Host::footer(
                ui,
                (accept, hover),
                (t::cancel(), t::cancel_hover()),
                None,
            );
            (close, cancel)
        });
        if close {
            Some(true)
        } else {
            (cancel || frame.closed).then_some(false)
        }
    }
}
