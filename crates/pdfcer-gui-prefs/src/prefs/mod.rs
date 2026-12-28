//! # `prefs` — the shell's own preferences, as distinct from the engine's settings
//!
//! ## Why this is not `pdfcer_settings`
//!
//! That store has a stated purpose and this is not it. Its own window says so
//! in its first paragraph: *"The PDF standard leaves some things genuinely
//! undefined … Where that happens, pdfcer asks you rather than deciding
//! quietly."* Every one of its entries exists because a **standard declines to
//! have an opinion**, and each one states what clause is silent.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-prefs/prefs/mod.md`.

/// Where pdfcer looks for a font it has to embed — the input
/// `tools.embed_fonts` needs, and an unrecorded dependency of that command's
/// blocker. See its header.
pub use crate::fontsearch as fonts;

/// How much memory pdfcer may spend so a page it has already drawn does not
/// have to be drawn again.
pub use crate::prefscache as cache;

/// How big the **program's own controls** are drawn — the one accessibility
/// preference, and the only one here that changes nothing about the document.
pub use crate::chromescale as chrome;

/// What an operator is shown when a page **first appears** — read once per
/// document open, never on the hot path.
pub use crate::openingfit as opening;

/// **What the three Export windows open with** — `OPERATOR_REQUESTS.md`
/// **O196**. Its own file for the reason [`printing`] has one: it carries this
/// group's whole file format, parser and writer together, and the judgement
/// about *which* of those windows' settings may be remembered is worth keeping.
/// The DXF scale is the interesting omission; see its header.
pub mod exporting;

pub mod card;
mod families;
pub mod formstyle;
pub mod markuptools;
pub mod ocrmodels;
/// **Whether the canvas grows to show what sits off the sheet — one answer
/// per ribbon mode.** Its own file because *why the answer is per mode at all*
/// is the whole of the operator's request, and because it carries this group's
/// file format — parser and writer together, on [`printing`]'s precedent. See
/// its header.
pub mod offpage;
pub mod overprint;
pub mod pagelabels;
pub mod pictures;
pub mod shortcuts;
pub mod snapshot;
pub mod trust;
pub use pdfcer_gui_foundation::prefkeys::{modelstart, modelview, settingstext, walkeye};

/// Which chord means which form-field paste — O58. Its own file because
/// neither order is obviously right and the argument for each is worth keeping.
pub use crate::pastechords;
/// The Print window's N-up and booklet answers.
pub mod print_colour;
pub mod print_edges;
pub mod print_impose;
pub mod print_route;
/// **What the Print window opens with** — `OPERATOR_REQUESTS.md` **O166**.
/// Its own file because deciding *which* of that window's controls may be
/// remembered is a judgement worth keeping, and because it carries this group's
/// whole file format — parser and writer together. See its header.
pub mod printing;
pub mod printpresets;

/// How sharply a page is drawn, and how long zoom waits before drawing it.
/// The two preferences that change what a **frame costs**.
pub use crate::renderquality as quality;

/// What a plain wheel does when the document is not one long scroll — O30.
pub use crate::wheelpaging as wheel;

/// What colour the recognised text is drawn in over a scan — O229. Its own
/// file because the preferences file's notation for a colour, and the refusal
/// rule behind it, are worth keeping together with their tests.
pub use pdfcer_gui_ocr::ocrlayerpref as ocrlayer;

use std::path::PathBuf;

pub use cache::PageCache;
pub use chrome::{DEFAULT_UI_SCALE, MAX_UI_SCALE, MIN_UI_SCALE, UI_SCALE_STEP};
// `pub`, unlike [`PrintPrefs`] below: every type these three groups hold --
// `ImageFormat`, `PageScope`, `PageSeparator`, `LineEndings` and the engine's
// own `DxfUnits` and `DxfText` -- is already `pub`, so no visibility chain
// forces them down. Same storage decision, different constraint.
pub use card::CardPrefs;
pub use exporting::{
    ExportDxfPrefs, ExportImagePrefs, ExportPrefs, ExportTablePrefs, ExportTextPrefs,
    MAX_EXPORT_DPI, MAX_JPEG_QUALITY, MIN_EXPORT_DPI, MIN_JPEG_QUALITY,
};
pub use formstyle::FormStylePrefs;
pub use markuptools::MarkupToolPrefs;
pub use ocrmodels::OcrModelPrefs;
pub use offpage::OffPagePrefs;
pub use opening::{OpeningFit, PageChrome};
pub use overprint::OverprintDefault;
pub use pagelabels::PageLabelPolicy;
pub use pastechords::PasteChords;
pub use pictures::PicturePrefs;
pub use shortcuts::ShortcutPrefs;
pub use snapshot::SnapshotPrefs;
pub use trust::TrustPrefs;
// `pub(crate)`, not `pub`: `PrintPrefs` carries `pdfcer_gui_printdialog::print::spooler`'s own
// `pub(crate)` types, so it can be no more visible than they are. `Prefs` stays
// `pub` and holds it on a `pub(crate)` field, which is legal and is what keeps
// `private_interfaces` quiet.
pub use crate::redactreach::RedactionReach;
pub use crate::remotecontrol::RemoteControl;
pub use printing::PrintPrefs;
pub use quality::{DEFAULT_SETTLE_MS, MAX_SETTLE_MS, MIN_SETTLE_MS, RenderQuality};
pub use wheel::WheelPaging;

pub use crate::zoomlimit::{DEFAULT_MAX_ZOOM_PERCENT, MAX_MAX_ZOOM_PERCENT, MIN_MAX_ZOOM_PERCENT};

/// Format a percentage for the preferences file without an exponent or a
/// trailing `.0`.
fn format_percent(value: f32) -> String {
    format!("{value:.0}")
}

/// The file this store is written to, beside `settings.txt`.
// ui-text-exempt: a file name, never displayed.
pub const PREFS_FILE: &str = "preferences.txt";

/// [`Prefs::deskew_min_confidence`]'s default: under 20 % the engine's
/// skew estimate (`pdfcer_core::deskew::SkewEstimate::confidence`) is
/// usually noise.
pub const DEFAULT_DESKEW_MIN_CONFIDENCE: u8 = 20;

/// **A stored `bool` as the shell's own auto-hide setting.**
#[must_use]
pub fn auto_hide(on: bool) -> egui_shell::peek::AutoHide {
    if on {
        egui_shell::peek::AutoHide::OnHover
    } else {
        egui_shell::peek::AutoHide::Off
    }
}

mod model;
pub use model::Prefs;

impl Default for Prefs {
    fn default() -> Self {
        Self {
            render_quality: RenderQuality::default(),
            redaction_reach: RedactionReach::default(),
            paste_chords: PasteChords::default(),
            ribbon_tab_face: crate::tabface::TabLabel::default(),
            dock_tab_face: crate::tabface::TabLabel::default(),
            off_page: OffPagePrefs::default(),
            shortcuts: ShortcutPrefs::default(),
            snapshot: SnapshotPrefs::default(),
            ocr_models: OcrModelPrefs::default(),
            trust: TrustPrefs::default(),
            pictures: PicturePrefs::default(),
            card: CardPrefs::default(),
            form_style: FormStylePrefs::default(),
            markup_tools: MarkupToolPrefs::default(),
            overprint_default: OverprintDefault::default(),
            page_labels: PageLabelPolicy::default(),
            walk_eye_mm: Some(walkeye::DEFAULT_MM),
            flick_glide: pdfcer_gui_touch::glide::Glide::default(),
            model_start_walk: true,
            model_view: std::collections::BTreeMap::new(),
            settings_text_scale: settingstext::DEFAULT,
            print_presets: printpresets::PrintPresetFolders::default(),
            page_cache: PageCache::default(),
            zoom_settle_ms: DEFAULT_SETTLE_MS,
            max_zoom_percent: DEFAULT_MAX_ZOOM_PERCENT,
            font_folders: Vec::new(),
            use_os_fonts: true,
            opening_fit: OpeningFit::default(),
            wheel_paging: WheelPaging::default(),
            remote_control: RemoteControl::default(),
            shade_form_fields: true,
            ocr_layer_colour: pdfcer_gui_ocr::ocrlayerpref::DEFAULT_COLOUR,
            deskew_min_confidence: DEFAULT_DESKEW_MIN_CONFIDENCE,
            ocr_engine: None,
            sign_timestamp_server: None,
            default_page_display: None,
            smart_select: true,
            text_chunks: true,
            open_paragraphs: true,
            find_zoom_on_jump: true,
            find_trim_query: true,
            page_previews: true,
            page_preview_budget_ms: crate::pagebudget::millis_from_budget(
                crate::pagebudget::PAGE_BUDGET_DEFAULT,
            ),
            ribbon_auto_hide: false,
            rail_auto_hide: false,
            chrome: PageChrome::default(),
            ui_scale: DEFAULT_UI_SCALE,
            colour_icons: true,
            remember_tab_mode: false,
            reopen_where_left: false,
            chosen_standard: None,
            author_name: String::new(),
            ask_default_app: true,
            acrobat_path: String::new(),
            acrobat_trust_store_path: String::new(),
            export: ExportPrefs::default(),
            print: PrintPrefs::default(),
        }
    }
}

/// Why a preference was not applied as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefNote {
    /// A key this build does not know. Left in the file, never deleted — it
    /// may belong to a newer pdfcer the operator also runs from this folder.
    UnknownKey {
        /// The key as written.
        key: String,
        /// Its 1-based line.
        line: usize,
    },
    /// A value this build could not read. That key alone falls back.
    BadValue {
        /// The key.
        key: String,
        /// What was written.
        value: String,
        /// Its 1-based line.
        line: usize,
    },
    /// A value outside the accepted range, clamped.
    Clamped {
        /// The key.
        key: String,
        /// What was written.
        value: String,
        /// Its 1-based line.
        line: usize,
    },
    /// A line that is not `name = value`. Skipped.
    Malformed {
        /// Its 1-based line.
        line: usize,
    },
}

impl Prefs {
    /// Where the preferences file lives, or `None` if there is nowhere
    /// writable.
    #[must_use]
    pub fn path() -> Option<PathBuf> {
        pdfcer_settings::resolve_store()
            .directory()
            .map(|dir| dir.join(PREFS_FILE))
    }

    /// Load, never failing.
    #[must_use]
    pub fn load() -> (Self, Vec<PrefNote>) {
        let Some(path) = Self::path() else {
            return (Self::default(), Vec::new());
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            // Unreadable and absent are collapsed here, unlike in the engine's
            // store, and the reason is proportion: that store holds thirteen
            // choices whose blast radius includes saved bytes, so it owes the
            // operator a distinct sentence. This holds four display
            // preferences, and the honest cost of an unreadable file is that
            // the page is drawn at the shipped sharpness.
            return (Self::default(), Vec::new());
        };
        Self::parse(&text)
    }

    /// Write, reporting failure.
    pub fn save(&self) -> Result<(), String> {
        let path = Self::path().ok_or_else(|| {
            // ui-text-exempt: a trace/diagnostic string, never displayed.
            "no writable location for preferences".to_owned()
        })?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, self.write_to_string()).map_err(|e| e.to_string())
    }
}

/// The on-disk format — the parser and the writer, which are two spellings of
/// one vocabulary and must be read together.
///
mod file;
mod fileread;
mod filewrite;

/// The preference file's own tests — the round trips, the notes a bad value
/// produces, and the seeding of a fresh view.
///
#[cfg(test)]
mod tests;
