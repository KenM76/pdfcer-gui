//! # `canvas::textedit::installed` — every typed edit may extend the run's
//! embedded subset from the same face in the font folders
//!
//! Contract: [`augmented`] is applied to the options of every commit, preview
//! and keystroke query of a typed edit, so the three agree on which keys the
//! subset can take. The folders are this computer's font folder plus the
//! operator's own ([`augment_folders`]). [`laddered`] is
//! applied only to a commit the operator made by pressing a workaround offer;
//! `docs/modules/pdfcer-gui-base/editmodel/replacementfaces.md` says why.

use pdfcer_core::text_edit::EditOptions;
use pdfcer_gui_base::editmodel::installedfaces::{self, InstalledFaces};
use pdfcer_gui_base::editmodel::replacementfaces;

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_prefs::prefs::Prefs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// A font folder supplied by the harness, in addition to the operator's.
///
/// **Additional, never a replacement.** A variable that *replaced* the
/// preference would let a check pass on a build whose preference plumbing was
/// broken end to end — the harness would be testing its own environment
/// variable. Appending means the operator's folders are still read on the same
/// run, so the check exercises the real path and only adds to its input.
// ui-text-exempt: an environment variable name, never displayed.
pub const FONT_DIR_ENV: &str = "PDFCER_DIAG_FONT_DIR";

static OS_FONTS: AtomicBool = AtomicBool::new(false);

/// Whether [`augment_folders`] reads this computer's font folder. The
/// application turns it on at start-up; unset, it is off, so tests never read
/// the machine's fonts.
pub fn search_os_fonts(on: bool) {
    OS_FONTS.store(on, Ordering::Relaxed);
}

/// Where a typed letter's embedded subset may be extended from: this
/// computer's font folder whatever `use_os_fonts` says, because a face there
/// is used only once the engine has proved it is the subset's own font —
/// unless [`search_os_fonts`] was never called, so a suite never reads the
/// machine's fonts.
#[must_use]
pub fn augment_folders(prefs: &Prefs) -> Vec<PathBuf> {
    search(prefs, OS_FONTS.load(Ordering::Relaxed))
}

#[must_use]
/// The operator's font folders, this computer's when `os`, then the
/// harness's ([`FONT_DIR_ENV`]).
pub fn search(prefs: &Prefs, os: bool) -> Vec<PathBuf> {
    // The operator's own folders, then this computer's if they asked for
    // them (`OPERATOR_REQUESTS.md` O50), then anything the harness named.
    //
    // `search_path` owns the second step, including the rule that a folder
    // already listed by hand is not added twice -- so an operator who typed
    // `C:\Windows\Fonts` into the list and then ticked the box does not spend
    // two of their `prefs::fonts::MAX_FOLDERS` slots saying one thing.
    let mut out = pdfcer_gui_prefs::prefs::fonts::search_path(&prefs.font_folders, os);
    if let Ok(extra) = std::env::var(FONT_DIR_ENV) {
        // Semicolon-separated, matching the platform's own `PATH` convention
        // rather than inventing one. A colon would be ambiguous with a drive
        // letter on the platform this ships on.
        for part in extra.split(';') {
            if let Some(path) = pdfcer_gui_prefs::prefs::fonts::parse_one(part) {
                pdfcer_gui_prefs::prefs::fonts::add(&mut out, &path);
            }
        }
    }
    out
}

/// `options`, able to extend the run's subset from a same-name installed face.
#[must_use]
pub fn augmented(doc: &OpenDoc, options: EditOptions) -> EditOptions {
    installedfaces::augmenting(options, warm(&doc.prefs))
}

/// `options` with the same folders as the replacement-face ladder's source.
#[must_use]
pub fn laddered(doc: &OpenDoc, options: EditOptions) -> EditOptions {
    let folders = augment_folders(&doc.prefs);
    replacementfaces::laddered(options, replacementfaces::for_folders(&folders))
}

/// The commit that types `character` at the caret of the open draft on
/// `page`'s `run`, with the replacement-face ladder to set it in an installed
/// face. `None` when no draft is open on that run, a face is already planned
/// for it (`super::reface`), or there are no font folders.
#[must_use]
pub fn letter_commit(
    ctx: &egui::Context,
    doc: &OpenDoc,
    page: usize,
    run: usize,
    character: char,
) -> Option<Action> {
    let draft = super::read(ctx)?;
    let super::Anchor::Run { run: at, original } = &draft.anchor else {
        return None;
    };
    if draft.page != page || *at != run || super::reface::face(ctx, page, run).is_some() {
        return None;
    }
    if augment_folders(&doc.prefs).is_empty() {
        return None;
    }
    let mut text: Vec<char> = draft.text.chars().collect();
    text.insert(draft.caret.min(text.len()), character);
    Some(Action::CommitTextEdit {
        page,
        run,
        original: original.clone(),
        replacement: text.into_iter().collect(),
        reface: None,
        workarounds: true,
    })
}

/// The installed faces for `prefs`' folders, indexed in the background the
/// first time they are asked for.
#[must_use]
pub fn warm(prefs: &Prefs) -> &'static InstalledFaces {
    installedfaces::for_folders(&augment_folders(prefs))
}
