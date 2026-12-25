//! # `links` — a link that leaves the document
//!
//! Decides, from Security ▸ Trust and the operator's remembered answers,
//! whether a clicked web link opens, is refused with a sentence saying where
//! to change that, or raises the Security Warning; whether a `/Launch` file
//! opens or raises the Launch File prompt; and applies every prompt's answer,
//! the 3D prompt's included.
//! A `/GoToR` to a PDF opens it here at its place without asking, because
//! opening a PDF in this viewer runs nothing. Nothing is refused that the
//! operator did not refuse.
//!
//! The app implements [`LinkHost`] over its prefs, the active document, the
//! two prompts' slots, opening a file and applying actions.
//!
//! Design and rationale: `DESIGNS.md` § O320.

use std::path::{Path, PathBuf};

use pdfcer_annot::outline::{Destination, DestinationReader};
use pdfcer_gui_base::outward;
use pdfcer_gui_base::outwardaction::{ModelTrust, OutwardAction, RemoteGoTo};
use pdfcer_gui_base::prefs::trust::WebDecision;
use pdfcer_model::object::{Dict, Name, Object};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_base::prefs::Prefs;
use pdfcer_gui_base::text::outward as t;

/// What deciding a link needs from the app.
pub trait LinkHost {
    /// The operator's preferences; trust answers are written through them.
    fn prefs(&mut self) -> &mut Prefs;
    /// The active document's slot.
    fn status(&mut self) -> &mut Status;
    /// Raise the Security Warning for `uri`.
    fn ask_web(&mut self, uri: String);
    /// Raise the Launch File prompt for `file`.
    fn ask_launch(&mut self, file: PathBuf);
    /// Open the PDF at `path` in its own tab, or show its tab.
    fn open_pdf(&mut self, path: PathBuf);
    /// Apply `steps` to the active document.
    fn run(&mut self, steps: Vec<Action>, pixels_per_point: f32);
}

/// Act on a link leaving the document, or on a prompt's answer.
pub fn apply(h: &mut impl LinkHost, action: OutwardAction, pixels_per_point: f32) {
    match action {
        OutwardAction::WebLink { uri } => web_link(h, uri),
        OutwardAction::WebAnswer {
            uri,
            allow,
            remember,
        } => web_answer(h, &uri, allow, remember),
        OutwardAction::FileLink { file, target } => {
            file_link(h, &file, &target, pixels_per_point);
        }
        OutwardAction::Launch { file } => launch(h, file, pixels_per_point),
        OutwardAction::LaunchAnswer {
            file,
            open,
            dont_ask,
        } => launch_answer(h, &file, open, dont_ask, pixels_per_point),
        OutwardAction::ModelAnswer { trust } => model_answer(h, trust),
        OutwardAction::SetWebTrust { mode, sites } => {
            h.prefs().trust.web_links = mode;
            h.prefs().trust.set_sites(&sites);
            let _ = h.prefs().save();
        }
    }
}

/// Record the 3D prompt's answer for the active document. The model itself
/// is shown by the `ViewModel` the prompt raises after a trusting answer.
fn model_answer(h: &mut impl LinkHost, trust: ModelTrust) {
    let Status::Open(doc) = h.status() else {
        return;
    };
    match trust {
        ModelTrust::No => note(h, t::model_not_shown().to_owned()),
        ModelTrust::Once => doc.models_trusted_once = true,
        ModelTrust::Always => {
            let path = doc.path.clone();
            h.prefs().trust.trust_3d(&path);
            // As `web_answer`: one decision, written now.
            let _ = h.prefs().save();
        }
    }
}

fn web_link(h: &mut impl LinkHost, uri: String) {
    let site = outward::site(&uri);
    let decision = h.prefs().trust.web_decision(&site);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "weblink-decision decision={} site={site}",
            decision_word(decision)
        )
    });
    match decision {
        WebDecision::Open => open_web(h, &uri),
        WebDecision::Refuse => note(h, t::web_refused(&site)),
        WebDecision::Ask => h.ask_web(uri),
    }
}

fn web_answer(h: &mut impl LinkHost, uri: &str, allow: bool, remember: bool) {
    let site = outward::site(uri);
    if remember {
        h.prefs().trust.remember_site(&site, allow);
        // One discrete decision, written once, now; a failed write costs
        // the answer at restart and is not worth a modal.
        let _ = h.prefs().save();
    }
    if allow {
        open_web(h, uri);
    } else {
        note(h, t::web_blocked(&site));
    }
}

fn open_web(h: &mut impl LinkHost, uri: &str) {
    let said = match outward::open("web", uri) {
        Ok(_) => t::web_opened(uri),
        Err(why) => t::web_failed(uri, &why),
    };
    note(h, said);
}

/// `/GoToR`: a PDF opens here at its place; any other file is a launch.
fn file_link(h: &mut impl LinkHost, file: &Path, target: &RemoteGoTo, pixels_per_point: f32) {
    if !file_exists(h, file) {
        return;
    }
    if outward::is_pdf(file) {
        open_here(h, file, target, pixels_per_point);
    } else {
        launch(h, file.to_path_buf(), pixels_per_point);
    }
}

/// `/Launch`: ask first unless the operator turned asking off.
fn launch(h: &mut impl LinkHost, file: PathBuf, pixels_per_point: f32) {
    if !file_exists(h, &file) {
        return;
    }
    let ask = h.prefs().trust.ask_before_files;
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "launch-decision decision={} file={}",
            if ask { "ask" } else { "open" }, // ui-text-exempt: trace tokens
            file.display()
        )
    });
    if ask {
        h.ask_launch(file);
    } else {
        open_file(h, &file, pixels_per_point);
    }
}

fn launch_answer(
    h: &mut impl LinkHost,
    file: &Path,
    open: bool,
    dont_ask: bool,
    pixels_per_point: f32,
) {
    if !open {
        note(h, t::file_not_opened(&file.display().to_string()));
        return;
    }
    if dont_ask {
        h.prefs().trust.ask_before_files = false;
        // As `web_answer`: one decision, written now.
        let _ = h.prefs().save();
    }
    open_file(h, file, pixels_per_point);
}

/// Open a launched file: a PDF here, anything else in its Windows program.
fn open_file(h: &mut impl LinkHost, file: &Path, pixels_per_point: f32) {
    if outward::is_pdf(file) {
        open_here(h, file, &RemoteGoTo::Start, pixels_per_point);
        return;
    }
    let shown = file.display().to_string();
    let said = match outward::open("file", &shown) {
        Ok(_) => t::file_opened(&shown),
        Err(why) => t::file_failed(&shown, &why),
    };
    note(h, said);
}

/// Open the PDF at `file` in a tab of its own, or show its tab, and arrive
/// at `target`. A place the file does not have is said, and the file stays
/// at its first page.
fn open_here(h: &mut impl LinkHost, file: &Path, target: &RemoteGoTo, pixels_per_point: f32) {
    h.open_pdf(file.to_path_buf());
    let Status::Open(doc) = h.status() else {
        // The tab says why it did not open.
        return;
    };
    if doc.path != file {
        return;
    }
    let mut steps = Vec::new();
    let arrived = match target {
        RemoteGoTo::Start => Some(0),
        RemoteGoTo::Page(index) => (*index < doc.pages.len()).then(|| {
            steps.push(Action::GoToPage(*index));
            *index
        }),
        RemoteGoTo::Named(name) => named_page(doc, name).map(|(index, view)| {
            pdfcer_gui_bookmarks::destination::actions_for(index, &view, &mut steps);
            index
        }),
    };
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "filelink-open page={} path={}",
            arrived.map_or_else(|| "missing".to_owned(), |p| p.to_string()), // ui-text-exempt: trace token
            file.display(),
        )
    });
    if arrived.is_none() {
        let place = match target {
            RemoteGoTo::Page(index) => t::place_page(index.saturating_add(1)),
            RemoteGoTo::Named(name) => t::place_named(&String::from_utf8_lossy(name)),
            RemoteGoTo::Start => String::new(),
        };
        note(
            h,
            t::file_place_missing(&file.display().to_string(), &place),
        );
    }
    h.run(steps, pixels_per_point);
}

/// Whether `file` is there; when it is not, say so.
fn file_exists(h: &mut impl LinkHost, file: &Path) -> bool {
    let there = file.is_file();
    if !there {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("filelink-missing path={}", file.display())
        });
        note(h, t::file_missing(&file.display().to_string()));
    }
    there
}

/// One sentence on the status line, stamped with the active document's revision.
fn note(h: &mut impl LinkHost, said: String) {
    let epoch = match h.status() {
        Status::Open(doc) => doc.edit_epoch,
        _ => 0,
    };
    pdfcer_gui_base::editdisclosure::record_note(epoch, said);
}

/// The page and view `name` names in `doc`'s own destinations.
///
/// Resolved by handing the engine's `DestinationReader::destination` a carrier
/// holding only `/Dest (name)`, the one reader entry point that resolves a
/// single name.
fn named_page(doc: &OpenDoc, name: &[u8]) -> Option<(usize, pdfcer_annot::outline::DestView)> {
    let view = doc.session.view();
    let reader = DestinationReader::new(&view);
    let mut carrier = Dict::new();
    carrier.insert(Name::from(b"Dest"), Object::String(name.to_vec()));
    match reader.destination(&view, &carrier)? {
        Destination::Page { page_index, view } => Some((page_index, view)),
        _ => None,
    }
}

/// The trace's word for a decision.
const fn decision_word(decision: WebDecision) -> &'static str {
    match decision {
        WebDecision::Open => "open",     // ui-text-exempt: trace token
        WebDecision::Refuse => "refuse", // ui-text-exempt: trace token
        WebDecision::Ask => "ask",       // ui-text-exempt: trace token
    }
}
