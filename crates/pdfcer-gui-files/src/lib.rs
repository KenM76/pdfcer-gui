//! # `app::files` — how a path gets from an operator (or a harness) to
//! [`pdfcer_gui_base::appaction::Action::Open`]
//!
//! Design and rationale: `docs/modules/pdfcer-gui-files/lib.md`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::PathBuf;

/// The `PDFCER_DIAG_*` variables a harness answers each picker through.
mod seams;
pub use seams::*;
/// The pickers that ask where to write a file.
mod targets;
pub use targets::*;

/// The certificate and digital-ID pickers and their seams.
#[cfg(feature = "signing")]
mod signing;
#[cfg(feature = "signing")]
pub use signing::*;

/// The environment variable that answers the dialog instead of opening it.
const DIAG_INSERT_PATH: &str = "PDFCER_DIAG_INSERT_PATH"; // ui-text-exempt: an environment variable name, never displayed
/// What asking for a document produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picked {
    /// The operator (or the diagnostic seam) named this file.
    Path(PathBuf),
    /// The operator dismissed the dialog. Nothing happens, and nothing is
    /// traced beyond the fact — a cancelled Open is a complete, correct,
    /// uninteresting outcome.
    Cancelled,
    /// This build has no way to ask.
    ///
    /// **[`native_pick`] can no longer produce this** — `rfd::FileDialog`
    /// answers `Some` or `None` and has no third case. It survives because
    /// [`from_env`] can still answer it, and because the distinction is worth
    /// more than the variant costs: the moment a build appears that cannot
    /// open a picker (a headless target, a feature-stripped build under the
    /// capability-modularity rule), the alternative is silence that looks
    /// exactly like a cancelled dialog.
    ///
    /// Deleting it would be the sort of tidying that removes the only
    /// difference between "the button does nothing" and "the operator changed
    /// their mind" — which is the distinction this whole enum exists for.
    Unavailable,
}

/// **Ask for the documents to open** — `file.open`. Every file selected in
/// the dialog (Shift, Ctrl, Ctrl+Shift) is answered, in the dialog's order;
/// one [`Picked::Cancelled`] when the operator dismissed it.
#[must_use]
pub fn pick_documents() -> Vec<Picked> {
    if let Some(raw) = std::env::var_os(DIAG_OPEN_PATHS) {
        let answer = several(&raw);
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("open-picked source=env-many n={}", answer.len())
        });
        return answer;
    }
    if std::env::var_os(DIAG_OPEN_PATH).is_some() {
        return vec![pick_document()];
    }
    let answer = native_pick_many();
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("open-picked source=native-many n={}", answer.len())
    });
    answer
}

/// A `;`-separated list as one multi-selection; empty entries are skipped,
/// and a list with none left is a dismissed dialog.
fn several(raw: &OsString) -> Vec<Picked> {
    let answer: Vec<Picked> = raw
        .to_string_lossy()
        .split(';')
        .filter(|part| !part.is_empty())
        .map(|part| Picked::Path(PathBuf::from(part)))
        .collect();
    if answer.is_empty() {
        vec![Picked::Cancelled]
    } else {
        answer
    }
}

/// **Ask for a document to open** — one file, for a caller that can take
/// only one (Compile hand edits).
#[must_use]
pub fn pick_document() -> Picked {
    if let Some(raw) = std::env::var_os(DIAG_OPEN_PATH) {
        let answer = match queued(&raw, &OPEN_QUEUE_POS) {
            Some(answer) => answer,
            // Not a queue, so the single-valued seam answers exactly as it
            // always has. `from_env` cannot return `None` for a value that is
            // `Some`; the fallback is spelled rather than unwrapped because a
            // seam is not worth a panic.
            None => from_env(Some(raw)).unwrap_or(Picked::Cancelled),
        };
        pdfcer_gui_base::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed.
                "open-picked source=env answer={answer:?}"
            )
        });
        return answer;
    }
    if let Some(answer) = seeded(DIAG_OPEN_PATH) {
        return answer;
    }
    let answer = native_pick();
    pdfcer_gui_base::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed.
            "open-picked source=native answer={answer:?}"
        )
    });
    answer
}

thread_local! {
    /// How many answers this process has already taken from the open queue.
    static OPEN_QUEUE_POS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// How many answers this process has already taken from the save queue.
    static SAVE_QUEUE_POS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Take this call's answer from a `;`-separated queue, one entry per call,
/// counting in `position`.
fn queued(
    raw: &OsString,
    position: &'static std::thread::LocalKey<std::cell::Cell<usize>>,
) -> Option<Picked> {
    let text = raw.to_string_lossy();
    if !text.contains(';') {
        return None;
    }
    let entries: Vec<&str> = text.split(';').collect();
    let taken = position.with(|pos| {
        let index = pos.get();
        pos.set(index + 1);
        entries.get(index).copied()
    });
    Some(match taken {
        Some(entry) if !entry.is_empty() => Picked::Path(PathBuf::from(entry)),
        _ => Picked::Cancelled,
    })
}

/// Read the diagnostic seam, if it is set. Pure, so it can be tested.
/// The answer `env` already has: the diagnostic seam's, or one Android's
/// picker returned on a later frame (`filedialog::keyed`). With neither,
/// names the native pick that follows `env`, so its answer is kept under it.
#[must_use]
pub fn seeded(env: &'static str) -> Option<Picked> {
    if let Some(answer) = from_env(std::env::var_os(env)) {
        return Some(answer);
    }
    if let Some(path) =
        pdfcer_gui_filedialog::keyed::take_answer(env).and_then(|p| p.into_iter().next())
    {
        // ui-text-exempt: diagnostic trace, never displayed.
        pdfcer_gui_base::diag::trace(|| format!("pick-answered-later key={env}"));
        return Some(Picked::Path(path));
    }
    pdfcer_gui_filedialog::keyed::ask_as(env);
    None
}

/// Whether the pick named `env` has an answer waiting: a Browse button that
/// draws every frame takes it as a second click.
#[must_use]
pub fn answered(env: &str) -> bool {
    pdfcer_gui_filedialog::keyed::has_answer(env)
}

#[must_use]
pub fn from_env(value: Option<OsString>) -> Option<Picked> {
    let value = value?;
    if value.is_empty() {
        // A deliberate, reachable answer rather than an oversight: it is how
        // a harness drives the branch in which the operator says no, without
        // which "Open changed nothing" cannot be distinguished from "Open was
        // never reached".
        return Some(Picked::Cancelled);
    }
    Some(Picked::Path(PathBuf::from(value)))
}

/// [`raise`] for each answer: every picked file opens in a tab of its own.
pub fn raise_all(picked: Vec<Picked>, actions: &mut Vec<pdfcer_gui_base::appaction::Action>) {
    for one in picked {
        raise(one, actions);
    }
}

/// **Turn what the picker said into what the application does about it.**
pub fn raise(picked: Picked, actions: &mut Vec<pdfcer_gui_base::appaction::Action>) {
    match picked {
        Picked::Path(path) => actions.push(pdfcer_gui_base::appaction::Action::Open(path)),
        Picked::Cancelled => {}
        Picked::Unavailable => pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            "open-unavailable reason=no-picker-in-this-build".to_owned()
        }),
    }
}

/// The platform's own picker, with multi-selection on.
fn native_pick_many() -> Vec<Picked> {
    let chosen = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::files::open_dialog_title())
        .add_filter(pdfcer_gui_base::text::files::filter_pdf(), &["pdf"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_files()
        .unwrap_or_default();
    if chosen.is_empty() {
        vec![Picked::Cancelled]
    } else {
        chosen.into_iter().map(Picked::Path).collect()
    }
}

/// Ask the platform for its own file picker.
fn native_pick() -> Picked {
    pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::files::open_dialog_title())
        .add_filter(pdfcer_gui_base::text::files::filter_pdf(), &["pdf"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path)
}

/// **Ask which PDF to take pages from** — `pages.insert_from_file`.
#[must_use]
pub fn pick_image_source(title: &str) -> Picked {
    if let Some(answer) = seeded(DIAG_IMAGE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("image-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(title)
        .add_filter(
            pdfcer_gui_base::text::files::filter_image(),
            &pdfcer_gui_base::picture::EXTENSIONS,
        )
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("image-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask which form-data file to read.**
#[must_use]
pub fn pick_form_data_source() -> Picked {
    if let Some(answer) = seeded(DIAG_FORM_DATA_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("form-data-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::export_form::import_dialog_title())
        .add_filter(
            pdfcer_gui_base::text::files::filter_form_data(),
            &["fdf", "xfdf", "csv"],
        )
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("form-data-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask which text file to import as pages** — `file.import_text`,
/// `pdfcer-core` `Pass 252.0`.
pub fn pick_text_source() -> Picked {
    if let Some(answer) = seeded(DIAG_TEXT_IMPORT_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("text-import-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::import_text::window_title())
        .add_filter(pdfcer_gui_base::text::files::filter_text(), &["txt"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("text-import-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask which file to embed in the document** (ISO 32000-1 §7.11.4.1).
#[must_use]
pub fn pick_attachment_source() -> Picked {
    if let Some(answer) = seeded(DIAG_ATTACH_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("attach-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::panels::attachments::attach_dialog_title())
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("attach-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask which WAV recording to attach to a page** (§12.5.6.16).
#[must_use]
pub fn pick_sound_source() -> Picked {
    if let Some(answer) = seeded(DIAG_SOUND_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("sound-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::soundannot::pick_title())
        .add_filter(pdfcer_gui_base::text::soundannot::filter_wav(), &["wav"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("sound-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask which video or audio clip to place in a page region** (§12.5.6.18).
#[must_use]
pub fn pick_media_source() -> Picked {
    if let Some(answer) = seeded(DIAG_MEDIA_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("media-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::screenannot::pick_title())
        .add_filter(
            pdfcer_gui_base::text::screenannot::filter_media(),
            &pdfcer_gui_base::text::screenannot::media_extensions(),
        )
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("media-picked source=native answer={answer:?}")
    });
    answer
}

/// The Insert 3D model filter: glTF too where the `3d` feature converts it.
fn model_filter() -> (&'static str, &'static [&'static str]) {
    if cfg!(feature = "3d") {
        (
            pdfcer_gui_base::text::panels::models::insert_filter_with_gltf(),
            &["u3d", "prc", "gltf", "glb"],
        )
    } else {
        (
            pdfcer_gui_base::text::panels::models::insert_filter(),
            &["u3d", "prc"],
        )
    }
}

/// **Ask which 3D model file to place on the page.**
#[must_use]
pub fn pick_model_source() -> Picked {
    if let Some(answer) = seeded(DIAG_MODEL_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("model-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::panels::models::insert_dialog_title())
        .add_filter(model_filter().0, model_filter().1)
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("model-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask which font file to restyle text into.**
#[must_use]
pub fn pick_font_file() -> Picked {
    if let Some(answer) = seeded(DIAG_FONT_FILE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("font-file-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::panels::face::font_file_dialog_title())
        .add_filter(
            pdfcer_gui_base::text::panels::face::font_file_filter(),
            &["ttf", "otf"],
        )
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("font-file-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask which folder pdfcer may take fonts from.**
#[must_use]
pub fn pick_font_folder() -> Picked {
    if let Some(answer) = seeded(DIAG_FONT_FOLDER_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("font-folder-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::settings::font_folder_dialog_title())
        .pick_folder()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("font-folder-picked source=native answer={answer:?}")
    });
    answer
}

/// Ask for a folder Recognise text may find OCR models in.
#[must_use]
pub fn pick_ocr_folder() -> Picked {
    pick_folder_traced(
        DIAG_OCR_FOLDER_PATH,
        pdfcer_gui_base::text::settings::ocrmodels::dialog_title(),
        "ocr-folder-picked", // ui-text-exempt: a trace event name, never displayed
    )
}

/// Ask for a pdfcer OCR add-on zip to install.
#[must_use]
pub fn pick_ocr_addon_zip() -> Picked {
    if let Some(answer) = seeded(DIAG_OCR_ADDON_ZIP) {
        // ui-text-exempt: diagnostic trace, never displayed.
        pdfcer_gui_base::diag::trace(|| {
            format!("ocr-addon-zip-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::ocrmanage::pick_zip_title())
        .add_filter(pdfcer_gui_base::text::ocrmanage::zip_filter(), &["zip"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    // ui-text-exempt: diagnostic trace, never displayed.
    pdfcer_gui_base::diag::trace(|| {
        format!("ocr-addon-zip-picked source=native answer={answer:?}")
    });
    answer
}

/// Ask for an unpacked pdfcer OCR add-on folder to install.
#[must_use]
pub fn pick_ocr_addon_folder() -> Picked {
    pick_folder_traced(
        DIAG_OCR_ADDON_FOLDER,
        pdfcer_gui_base::text::ocrmanage::pick_folder_title(),
        "ocr-addon-folder-picked", // ui-text-exempt: a trace event name, never displayed
    )
}

/// Ask for the folder Pages ▸ Split… writes its files to.
#[must_use]
pub fn pick_split_folder() -> Picked {
    pick_folder_traced(
        DIAG_SPLIT_FOLDER_PATH,
        pdfcer_gui_base::text::split_pages::folder_dialog_title(),
        "split-folder-picked", // ui-text-exempt: a trace event name, never displayed
    )
}

/// A folder picker answered by `env` when it is set, else the native dialog,
/// tracing `<event> source=<env|native> path=<path|none>`.
pub fn pick_folder_traced(env: &'static str, title: &str, event: &str) -> Picked {
    let (answer, source) = match seeded(env) {
        Some(answer) => (answer, "env"), // ui-text-exempt: trace token
        None => (
            pdfcer_gui_filedialog::FileDialog::new()
                .set_title(title)
                .pick_folder()
                .map_or(Picked::Cancelled, Picked::Path),
            "native", // ui-text-exempt: trace token
        ),
    };
    pdfcer_gui_base::diag::trace(|| {
        let path = match &answer {
            Picked::Path(p) => p.display().to_string(),
            _ => String::from("none"), // ui-text-exempt: trace token
        };
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("{event} source={source} path={path}")
    });
    answer
}

/// **Ask which program is Acrobat** — `OPERATOR_REQUESTS.md` O122's Browse
/// button.
#[must_use]
pub fn pick_acrobat() -> Picked {
    if let Some(answer) = seeded(DIAG_ACROBAT_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("acrobat-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::acrobat::path_dialog_title())
        .add_filter(pdfcer_gui_base::text::acrobat::path_filter_name(), &["exe"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("acrobat-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask where Acrobat's downloaded trust list is** — the Settings ▸ Digital
/// signatures Browse button.
#[must_use]
pub fn pick_trust_store() -> Picked {
    if let Some(answer) = seeded(DIAG_TRUST_STORE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("trust-store-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::trust::store_path_browse())
        .add_filter(
            pdfcer_gui_base::text::trust::store_path_filter(),
            &["acrodata"],
        )
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("trust-store-picked source=native answer={answer:?}")
    });
    answer
}

/// **Ask for the older version** Tools > Compare compares the open document to.
#[must_use]
pub fn pick_compare_source() -> Picked {
    if let Some(answer) = seeded(DIAG_COMPARE_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("compare-picked source=env answer={answer:?}")
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::panels::compare::pick_title())
        .add_filter(pdfcer_gui_base::text::files::filter_pdf(), &["pdf"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("compare-picked source=native answer={answer:?}")
    });
    answer
}

#[must_use]
pub fn pick_insert_source() -> Picked {
    if let Some(answer) = seeded(DIAG_INSERT_PATH) {
        pdfcer_gui_base::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed.
                "insert-picked source=env answer={answer:?}"
            )
        });
        return answer;
    }
    let answer = pdfcer_gui_filedialog::FileDialog::new()
        .set_title(pdfcer_gui_base::text::pages::insert_dialog_title())
        .add_filter(pdfcer_gui_base::text::files::filter_pdf(), &["pdf"])
        .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
        .pick_file()
        .map_or(Picked::Cancelled, Picked::Path);
    pdfcer_gui_base::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed.
            "insert-picked source=native answer={answer:?}"
        )
    });
    answer
}

/// **Ask for several PDFs to combine into a new one** —
/// `OPERATOR_REQUESTS.md` O68.
#[must_use]
pub fn pick_merge_sources() -> Vec<PathBuf> {
    pick_pdfs_traced(
        DIAG_MERGE_SOURCES,
        pdfcer_gui_base::text::files::merge_dialog_title(),
        "merge-picked", // ui-text-exempt: a trace event name, never displayed
    )
}

/// Ask for the PDFs Tools ▸ Batch ▸ Bates numbering… numbers.
#[must_use]
pub fn pick_bates_sources() -> Vec<PathBuf> {
    pick_pdfs_traced(
        DIAG_BATES_SOURCES,
        pdfcer_gui_base::text::bates_batch::pick_title(),
        "bates-batch-picked", // ui-text-exempt: a trace event name, never displayed
    )
}

/// Ask for the PDFs Tools ▸ Batch ▸ Batch print… prints.
#[must_use]
pub fn pick_batch_print_sources() -> Vec<PathBuf> {
    pick_pdfs_traced(
        DIAG_BATCH_PRINT_SOURCES,
        pdfcer_gui_base::text::print::batch::pick_title(),
        "print-batch-picked", // ui-text-exempt: a trace event name, never displayed
    )
}

/// Ask for the folder the Bates batch writes its copies to.
#[must_use]
pub fn pick_bates_folder() -> Picked {
    pick_folder_traced(
        DIAG_BATES_FOLDER,
        pdfcer_gui_base::text::bates_batch::folder_title(),
        "bates-batch-folder-picked", // ui-text-exempt: a trace event name, never displayed
    )
}

/// A several-PDF picker answered by `env` (`;`-separated) when it is set, else
/// the native dialog, tracing `<event> source=<env|native> n=<count>`.
fn pick_pdfs_traced(env: &'static str, title: &str, event: &str) -> Vec<PathBuf> {
    let (answer, source) = if let Some(raw) = std::env::var_os(env) {
        let text = raw.to_string_lossy().into_owned();
        let answer: Vec<PathBuf> = text
            .split(';')
            .filter(|part| !part.is_empty())
            .map(PathBuf::from)
            .collect();
        (answer, "env") // ui-text-exempt: trace token
    } else if let Some(answer) = pdfcer_gui_filedialog::keyed::take_answer(env) {
        (answer, "later") // ui-text-exempt: trace token
    } else {
        pdfcer_gui_filedialog::keyed::ask_as(env);
        let answer = pdfcer_gui_filedialog::FileDialog::new()
            .set_title(title)
            .add_filter(pdfcer_gui_base::text::files::filter_pdf(), &["pdf"])
            .add_filter(pdfcer_gui_base::text::files::filter_all(), &["*"])
            .pick_files()
            .unwrap_or_default();
        (answer, "native") // ui-text-exempt: trace token
    };
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("{event} source={source} n={}", answer.len())
    });
    answer
}

/// Whether two paths name one file, by canonical path when both exist and
/// case-insensitively otherwise (Windows file names are).
#[must_use]
pub fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a
            .to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_gui_base::appaction::Action;

    #[test]
    fn a_multi_selection_opens_every_file_it_names() {
        let picked = several(&OsString::from("D:\\a.pdf;;D:\\b.pdf"));
        let mut actions = Vec::new();
        raise_all(picked, &mut actions);
        assert_eq!(
            actions,
            vec![
                Action::Open(PathBuf::from("D:\\a.pdf")),
                Action::Open(PathBuf::from("D:\\b.pdf")),
            ]
        );
        assert_eq!(several(&OsString::from(";")), vec![Picked::Cancelled]);
    }

    /// A value with no separator is not a queue, so the old seam is untouched.
    #[test]
    fn a_single_path_is_not_a_queue_and_never_runs_out() {
        let raw = OsString::from("C:/drawings/one.pdf");
        assert_eq!(queued(&raw, &OPEN_QUEUE_POS), None);
        assert_eq!(queued(&raw, &OPEN_QUEUE_POS), None);
    }

    /// Entries come back in order, one per call.
    #[test]
    fn a_joined_list_answers_one_document_per_call_in_order() {
        let raw = OsString::from("a.pdf;b.pdf;c.pdf");
        assert_eq!(
            queued(&raw, &OPEN_QUEUE_POS),
            Some(Picked::Path(PathBuf::from("a.pdf")))
        );
        assert_eq!(
            queued(&raw, &OPEN_QUEUE_POS),
            Some(Picked::Path(PathBuf::from("b.pdf")))
        );
        assert_eq!(
            queued(&raw, &OPEN_QUEUE_POS),
            Some(Picked::Path(PathBuf::from("c.pdf")))
        );
    }

    /// Past the end the answer is a declined dialog, not a native picker.
    #[test]
    fn an_exhausted_queue_declines_rather_than_opening_a_dialog() {
        let raw = OsString::from("only.pdf;");
        assert_eq!(
            queued(&raw, &OPEN_QUEUE_POS),
            Some(Picked::Path(PathBuf::from("only.pdf")))
        );
        assert_eq!(queued(&raw, &OPEN_QUEUE_POS), Some(Picked::Cancelled));
        assert_eq!(queued(&raw, &OPEN_QUEUE_POS), Some(Picked::Cancelled));
    }

    /// **The picker's answer becomes an action, and only a path does.**
    #[test]
    fn only_a_picked_path_becomes_an_action() {
        let mut actions = Vec::new();
        raise(Picked::Path(PathBuf::from("D:\\sheet.pdf")), &mut actions);
        assert_eq!(actions, vec![Action::Open(PathBuf::from("D:\\sheet.pdf"))]);

        let mut actions = Vec::new();
        raise(Picked::Cancelled, &mut actions);
        assert!(actions.is_empty(), "a dismissed dialog opens nothing");

        let mut actions = Vec::new();
        raise(Picked::Unavailable, &mut actions);
        assert!(actions.is_empty(), "a build with no picker opens nothing");
    }

    /// **The diagnostic seam answers the dialog, in all three shapes.**
    #[test]
    fn the_diagnostic_seam_answers_the_dialog() {
        assert_eq!(from_env(None), None, "unset must not answer at all");
        assert_eq!(
            from_env(Some(OsString::from("D:\\drawings\\sheet.pdf"))),
            Some(Picked::Path(PathBuf::from("D:\\drawings\\sheet.pdf")))
        );
        assert_eq!(
            from_env(Some(OsString::new())),
            Some(Picked::Cancelled),
            "an empty value is how a harness drives the cancel path without a dialog"
        );
    }

    /// A path with a space, and one that is not ASCII, both survive the seam.
    #[test]
    fn the_seam_does_not_mangle_a_real_path() {
        for raw in [
            "C:\\Program Files\\a drawing.pdf",
            "D:\\Zeichnungen\\Übersicht.pdf",
        ] {
            assert_eq!(
                from_env(Some(OsString::from(raw))),
                Some(Picked::Path(PathBuf::from(raw)))
            );
        }
    }
}
