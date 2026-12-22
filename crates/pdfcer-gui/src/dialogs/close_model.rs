//! The document side of the question asked before a 3D window's document
//! closes; the question itself is `pdfcer_gui_3d::model3d::closeask`.

use std::path::{Path, PathBuf};

#[cfg(feature = "3d")]
pub use pdfcer_gui_3d::model3d::closeask::{CloseModelAsk, REGION_BODY};

/// What is closing while the viewer is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Closing {
    /// The tab of the document at this path.
    Tab(PathBuf),
    /// The program.
    Quit,
}

impl Closing {
    /// The trace token for it.
    pub const fn reason(&self) -> &'static str {
        match self {
            Self::Tab(_) => "tab", // ui-text-exempt: trace token, never displayed
            Self::Quit => "quit",  // ui-text-exempt: trace token, never displayed
        }
    }
}

impl super::DialogsState {
    /// The document the open 3D viewer belongs to: its path and serial.
    pub(crate) fn model_view_owner(&self) -> Option<(&Path, u64)> {
        #[cfg(feature = "3d")]
        return self.model3d.as_ref().map(super::model3d::ModelView::owner);
        #[cfg(not(feature = "3d"))]
        None
    }

    /// Follow the viewer's document to its new path or serial.
    pub(crate) fn rebind_model_view(&mut self, path: PathBuf, serial: u64) {
        #[cfg(feature = "3d")]
        if let Some(view) = self.model3d.as_mut() {
            view.rebind(path, serial);
        }
        #[cfg(not(feature = "3d"))]
        let _ = (path, serial);
    }

    /// Whether the close question is up.
    pub(crate) fn close_model_asking(&self) -> bool {
        #[cfg(feature = "3d")]
        return self
            .model3d
            .as_ref()
            .is_some_and(super::model3d::ModelView::asking);
        #[cfg(not(feature = "3d"))]
        false
    }

    /// Ask before `closing` goes ahead. `false` when no viewer is open, so
    /// there is nothing to ask.
    pub(crate) fn ask_close_model(&mut self, closing: Closing) -> bool {
        #[cfg(feature = "3d")]
        if let Some(view) = self.model3d.as_mut() {
            view.ask_close(match closing {
                Closing::Tab(_) => pdfcer_gui_3d::model3d::closeask::Closing::Tab,
                Closing::Quit => pdfcer_gui_3d::model3d::closeask::Closing::Quit,
            });
            self.close_pending = Some(closing);
            return true;
        }
        let _ = closing;
        false
    }

    /// The close question's answer, once given.
    pub(crate) fn take_close_model_answer(&mut self) -> Option<(Closing, bool)> {
        #[cfg(feature = "3d")]
        return self
            .model3d
            .as_mut()
            .and_then(super::model3d::ModelView::take_close_answer)
            .and_then(|close| self.close_pending.take().map(|c| (c, close)));
        #[cfg(not(feature = "3d"))]
        None
    }

    /// **Close the 3D viewer with its document**, returning the settings
    /// write it queues.
    pub(crate) fn close_model_view(
        &mut self,
        ctx: &egui::Context,
    ) -> Vec<crate::app::actions::Action> {
        #[cfg_attr(not(feature = "3d"), allow(unused_mut))]
        let mut actions = Vec::new();
        #[cfg(feature = "3d")]
        if let Some(mut view) = self.model3d.take() {
            view.shut(ctx, &mut actions);
        }
        let _ = ctx;
        actions
    }
}
