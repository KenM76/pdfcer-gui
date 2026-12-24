//! The app's side of a link leaving the document: [`LinkHost`] over its
//! prefs, the active document, the two prompts' slots, opening and applying.

use std::path::PathBuf;

use pdfcer_gui_base::outwardaction::OutwardAction;
use pdfcer_gui_outward::links::{self, LinkHost};

use crate::app::PdfcerApp;
use crate::app::actions::Action;
use crate::app::prefs::Prefs;
use crate::app::state::Status;

impl PdfcerApp {
    /// Act on a link leaving the document, or on a prompt's answer.
    pub(super) fn apply_outward(&mut self, action: OutwardAction, pixels_per_point: f32) {
        links::apply(self, action, pixels_per_point);
    }
}

impl LinkHost for PdfcerApp {
    fn prefs(&mut self) -> &mut Prefs {
        &mut self.prefs
    }
    fn status(&mut self) -> &mut Status {
        &mut self.status
    }
    fn ask_web(&mut self, uri: String) {
        self.dialogs.open_weblink(uri);
    }
    fn ask_launch(&mut self, file: PathBuf) {
        self.dialogs.open_launch(file);
    }
    fn open_pdf(&mut self, path: PathBuf) {
        self.open_path(path);
    }
    fn run(&mut self, steps: Vec<Action>, pixels_per_point: f32) {
        self.apply_actions(steps, pixels_per_point);
    }
}
