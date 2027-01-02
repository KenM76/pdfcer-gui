//! # `pdfcer_gui_settings` — where a spec ambiguity becomes a choice
//!
//! ## What this surface is for
//!
//!
//! > Where standards are ambiguous those should become settings that the user
//! > can choose direction one, with the initial installed default as the best
//! > guess of what is usually followed.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-settings/lib.md`.

/// O122 — where Acrobat is. The one group in this window that is about
/// **another program on this machine**, and the only one whose whole purpose
/// is to be reachable while the control it governs is absent from the ribbon.
mod acrobat;
/// The button O173 asks for at the top of this window, and the line that
/// says what Windows actually opens PDFs with. Its header argues why it is
/// above even the presets row and why it is not a collapsible group.
pub use pdfcer_gui_base::defaultappsetting as defaultapp;
pub mod appearance;
/// Every graphics-card switch beside its status on this machine.
pub mod cardswitches;
pub mod colour;
mod comments;
/// The first-run question offering to make pdfcer the default PDF viewer.
pub mod defaultappask;
use pdfcer_gui_base::settingspages::preset;

/// The eighth group, and the only one not about the PDF standard: how pdfcer
/// draws, as distinct from what it draws. Two settings out of seven that were
/// commissioned — its header says which five had nothing behind them.
pub mod display;
/// The Fonts group — where pdfcer may take a font from when it has to embed
/// one. See its header for why the list lives here rather than on the batch
/// pane its blocker named.
mod fonts;
/// The order Tab visits a page in. Its header carries the filing rule:
/// both settings answer *"I pressed Tab and it went to the wrong field"*,
/// and neither is discoverable from anywhere else in the program.
mod forms;
pub mod images;
pub mod keys;
pub mod measuring;
pub mod moving;
/// The page list, the search box and the page pane.
pub mod nav;
/// The extra OCR model folders.
mod ocr;
pub mod pages;
mod printpresets;
/// How much work one page may take before pdfcer stops drawing it.
pub mod rasterchoices;
pub mod redaction;
/// Redrawing the open pages when a Save changed the settings.
pub mod redraw;
mod remote;
pub mod renderlimits;
pub mod saving;
/// May pdfcer read the trust list Acrobat has downloaded, and where is it.
pub mod signatures;
pub mod snapshot;
mod textsize;
pub use pdfcer_gui_base::settingspages::text as textpage;
/// This crate's wording, over the shared catalog it extends.
pub mod text;
pub use pdfcer_gui_base::settingspages::widgets;

use egui::RichText;
use pdfcer_settings::StoreLocation;

use crate::text::settings as t;

/// The region the window publishes for its whole body.
pub const REGION_BODY: &str = "dialog:settings"; // ui-text-exempt: trace region name, never displayed

/// The Cancel button's rect, so a driven check can press the abort path itself
/// rather than pressing Escape and assuming the two agree.
pub const REGION_CANCEL: &str = "dialog:settings.cancel"; // ui-text-exempt: trace region name, never displayed

/// The Save button's rect, so a driven check can commit a change it made.
/// Every check runs in its own profile directory, so pressing it writes that
/// directory's files, never the operator's.
pub const REGION_SAVE: &str = "dialog:settings.save"; // ui-text-exempt: trace region name, never displayed

/// The region each page's entry in the page list publishes, suffixed with its key.
pub const REGION_HEADING_PREFIX: &str = "settings.heading."; // ui-text-exempt: trace region name, never displayed

pub use pdfcer_gui_base::settingspages::REGION_THEME_PREFIX;

pub use pdfcer_gui_base::settingspages::Draft;

/// What the window is asking the application to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing was pressed this frame.
    Idle,
    /// Adopt the working copy and write it.
    Save,
    /// Discard the working copy.
    Cancel,
    /// Replace the working copy with the defaults.
    ///
    /// **Does not save.** The operator still has to confirm, and still has
    /// Cancel. "Restore defaults" is not the kind of button that should be able
    /// to discard a configuration in one click with no way back.
    RestoreDefaults,
}

/// Draw one frame of the window. Returns what the operator asked for.
pub fn show(
    ctx: &egui::Context,
    draft: &mut Draft,
    store: &StoreLocation,
    open: &mut bool,
    acrobat_viewer: Option<&pdfcer_gui_acrobat::viewer::Viewer>,
) -> Outcome {
    // Taken, not read: it selects the page once, and the operator can move on.
    let focus = draft.focus.take();
    let screen = ctx.input(egui::InputState::content_rect);
    let width = 860.0_f32.min(screen.width() - 40.0).max(560.0);
    let height = (screen.height() * 0.82).clamp(420.0, 900.0);

    // Its own OS window. `open` is the caller's flag; `frame.closed` is
    // written into it.
    let mut outcome = Outcome::Idle;
    /// The footer's height at text scale 1, points.
    const FOOTER: f32 = 40.0;
    let (frame, ()) = pdfcer_gui_dialoghost::Host::new(
        "settings", // ui-text-exempt: a viewport key, never displayed.
        t::window_title(),
        egui::vec2(width, height),
        egui::vec2(560.0, 420.0),
    )
    .show(ctx, |ui| {
        let scale = header(ui, draft, store);
        // The bottom bar is a separator and one row of buttons, both grown
        // by the window's text scale.
        let height = (ui.available_height() - FOOTER * scale).max(180.0);
        nav::show(ui, height, draft, focus, acrobat_viewer);
        ui.separator();
        outcome = footer(ui, draft);
    });

    if frame.closed {
        *open = false;
    }
    outcome
}

/// The text scale, applied, and the store line above the pages. Returns the
/// scale.
fn header(ui: &mut egui::Ui, draft: &mut Draft, store: &StoreLocation) -> f32 {
    pdfcer_gui_base::diag::ui_rect(REGION_BODY, ui.max_rect());
    let scale = &mut draft.working_prefs.settings_text_scale;
    textsize::wheel(ui, scale);
    let scale = *scale;
    textsize::apply(ui, scale);
    let small = egui::TextStyle::Small.resolve(ui.style()).size;
    pdfcer_gui_base::diag::trace_changed("settings-small-text", || {
        format!("settings-small-text pts={small:.2}") // ui-text-exempt: diagnostic trace
    });
    pdfcer_gui_base::diag::trace_changed("settings-text-scale", || {
        format!("settings-text-scale scale={scale:.2}") // ui-text-exempt: diagnostic trace
    });
    // Always shown, never a control: an operator who does not know which of
    // the two homes is live cannot follow the update instructions. Laid out
    // here rather than by `ui.label`, so the trace reads the size of the
    // galley actually drawn: every `small()` text shares this style.
    let store_line = egui::WidgetText::from(RichText::new(t::store_location(store)).small().weak())
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Wrap),
            ui.available_width(),
            egui::FontSelection::Default,
        );
    let small_pts = store_line
        .job
        .sections
        .first()
        .map_or(0.0, |s| s.format.font_id.size);
    pdfcer_gui_base::diag::trace_changed("settings-small-text", || {
        format!("settings-small-text pts={small_pts}") // ui-text-exempt: diagnostic trace
    });
    ui.label(store_line);
    ui.separator();
    scale
}

/// Save, Cancel and Restore defaults. Returns what was pressed.
fn footer(ui: &mut egui::Ui, draft: &mut Draft) -> Outcome {
    let mut outcome = Outcome::Idle;
    ui.horizontal(|ui| {
        let dirty = draft.is_dirty();
        let save = ui.add_enabled(dirty, egui::Button::new(t::save()));
        pdfcer_gui_base::diag::ui_rect(REGION_SAVE, save.rect);
        if save.clicked() {
            // Retire a stored choice the settings no longer express, before
            // it is written: `preset::live_choice` already declines to SHOW
            // it, and the display rule and the stored value retire together.
            if !preset::still_chosen(draft) {
                draft.chosen_preset = None;
                draft.working_prefs.chosen_standard = None;
            }
            outcome = Outcome::Save;
        }
        if !dirty {
            save.on_disabled_hover_text(t::save_disabled_tooltip());
        }
        // Cancel publishes its rect so `settings_theme_takes_effect` can press
        // it rather than Escape, and never mis-aim at Save, which writes the
        // operator's real `settings.txt`. `ui_rect`, not `ui_rect_visible`: the
        // footer is outside the body's scroll area.
        let cancel = ui.button(t::cancel()).on_hover_text(t::cancel_tooltip());
        pdfcer_gui_base::diag::ui_rect(REGION_CANCEL, cancel.rect);
        if cancel.clicked() {
            outcome = Outcome::Cancel;
        }
        // Set apart from Save and Cancel: it is the destructive one.
        ui.add_space(12.0);
        let all_default = draft.is_all_default();
        let restore = ui.add_enabled(!all_default, egui::Button::new(t::restore_defaults()));
        if restore.clicked() {
            outcome = Outcome::RestoreDefaults;
        }
        if all_default {
            restore.on_disabled_hover_text(t::restore_defaults_disabled_tooltip());
        } else {
            restore.on_hover_text(t::restore_defaults_tooltip());
        }
    });
    outcome
}

/// Draw one page's settings. `nav::PAGES` names the pages; a key it does not
/// name draws nothing.
fn page_body(
    ui: &mut egui::Ui,
    key: &str,
    draft: &mut Draft,
    acrobat_viewer: Option<&pdfcer_gui_acrobat::viewer::Viewer>,
) {
    // Within a page the order is an argument: what the operator adjusts while
    // looking comes before what applies to the next document, and a setting
    // comes after the one it qualifies.
    match key {
        "general" => {
            ui.label(t::intro());
            ui.add_space(10.0);
            defaultapp::group(ui, &mut draft.default_app);
        }
        "presets" => preset::row(ui, draft),
        "appearance" => {
            // The only settings that change the program's appearance rather
            // than the document's, and the only ones applied before Save.
            appearance::theme(ui, draft);
            ui.add_space(10.0);
            appearance::ui_scale(ui, &mut draft.working_prefs);
            ui.add_space(10.0);
            appearance::colour_icons(ui, &mut draft.working_prefs);
        }
        "colour" => colour_page(ui, draft),
        "fonts" => {
            // Where pdfcer looks for a face, then what it does when looking
            // has failed.
            fonts::folders(ui, &mut draft.working_prefs);
            ui.add_space(10.0);
            ui.separator();
            fonts::style_policy(ui, draft);
        }
        "images" => images_page(ui, draft),
        "drawing" => rasterchoices::group(ui, draft),
        "limits" => renderlimits::group(ui, draft),
        "text" => text_page(ui, draft),
        "ocr" => ocr::folders(ui, &mut draft.working_prefs),
        "printing" => printpresets::folders(ui, &mut draft.working_prefs),
        #[cfg(feature = "3d")]
        "model3d" => pdfcer_gui_3d::model3d::settingspage::page(ui, &mut draft.working_prefs),
        "measuring" => measuring::parallel(ui, draft),
        "comments" => {
            comments::author_name(ui, &mut draft.working_prefs);
            ui.add_space(10.0);
            comments::free_text_c(ui, draft);
        }
        "forms" => forms_page(ui, draft),
        "pages" => {
            pages::separations(ui, draft);
            ui.add_space(10.0);
            pages::missing_as(ui, draft);
            ui.add_space(10.0);
            pages::page_labels(ui, draft);
        }
        "signatures" => {
            // The permission before the location: a path typed with the
            // permission off would look broken.
            signatures::use_store(ui, draft);
            ui.add_space(10.0);
            signatures::store_path(ui, draft);
        }
        "display" => display_page(ui, draft),
        // Drawn whether or not an Acrobat was found: the ribbon control is
        // absent when discovery failed, so this page is where the operator
        // learns the feature exists.
        "acrobat" => acrobat::path(ui, &mut draft.working_prefs, acrobat_viewer),
        "saving" => saving_page(ui, draft),
        "redaction" => redaction::residual_reach(ui, &mut draft.working_prefs),
        "shortcuts" => crate::keys::page(ui, draft),
        "remote" => remote::remote_control(ui, &mut draft.working_prefs),
        _ => {}
    }
}

/// The *Forms* page: where a tab goes next, what counts as one row, styled text.
fn forms_page(ui: &mut egui::Ui, draft: &mut Draft) {
    forms::tab_tail(ui, draft);
    ui.add_space(10.0);
    forms::row_tolerance(ui, draft);
    ui.add_space(10.0);
    forms::rich_style(ui, draft);
}

/// The Colour page.
fn colour_page(ui: &mut egui::Ui, draft: &mut Draft) {
    colour::intent(ui, draft);
    ui.add_space(10.0);
    colour::polarity(ui, draft);
    ui.add_space(10.0);
    colour::page_blend_space(ui, draft);
    ui.add_space(10.0);
    // After `page_blend_space`: that decides whether a page is
    // composited in ink, these decide what the ink rules then reach.
    colour::zero_tint(ui, draft);
    colour::spot_model(ui, draft);
    ui.add_space(10.0);
    colour::cmyk_ceiling(ui, draft);
    ui.add_space(10.0);
    colour::mesh_patch_padding(ui, draft);
    ui.add_space(10.0);
    colour::black_point(ui, draft);
    ui.add_space(10.0);
    colour::calibrated_cmyk(ui, draft);
}

/// The Images page.
fn images_page(ui: &mut egui::Ui, draft: &mut Draft) {
    images::mask_resample(ui, draft);
    ui.add_space(10.0);
    images::minify(ui, draft);
    ui.add_space(10.0);
    images::limits(ui, draft);
    ui.add_space(10.0);
    crate::snapshot::dpi(ui, &mut draft.working_prefs);
    ui.add_space(10.0);
    crate::snapshot::form(ui, &mut draft.working_prefs);
}

/// The Text page.
fn text_page(ui: &mut egui::Ui, draft: &mut Draft) {
    textpage::word_gap(ui, draft);
    ui.add_space(10.0);
    textpage::unmappable(ui, draft);
    ui.add_space(10.0);
    textpage::actual_text(ui, draft);
    ui.add_space(10.0);
    textpage::find_trim(ui, &mut draft.working_prefs);
    ui.add_space(10.0);
    textpage::open_paragraphs(ui, &mut draft.working_prefs);
}

/// The Display page.
fn display_page(ui: &mut egui::Ui, draft: &mut Draft) {
    let prefs = &mut draft.working_prefs;
    display::render_quality(ui, prefs);
    ui.add_space(10.0);
    display::smooth_pictures(ui, prefs);
    ui.add_space(10.0);
    display::graphics_card(ui, prefs, &mut draft.open_card_switches);
    ui.add_space(10.0);
    display::overprint_default(ui, prefs);
    ui.add_space(10.0);
    moving::zoom_settle(ui, prefs);
    ui.add_space(10.0);
    moving::flick_glide(ui, prefs);
    ui.add_space(10.0);
    display::page_cache(ui, prefs);
    ui.add_space(10.0);
    display::opening_fit(ui, prefs);
    display::wheel_paging(ui, prefs);
    display::paste_chords(ui, prefs);
    ui.add_space(10.0);
    display::field_shade(ui, prefs);
    ui.add_space(10.0);
    display::ocr_colour(ui, prefs);
    display::auto_hide(ui, prefs);
    display::tab_faces(ui, prefs);
    display::tab_mode(ui, prefs);
    display::reopen(ui, prefs);
    display::page_chrome(ui, prefs);
}

/// The Saving page.
fn saving_page(ui: &mut egui::Ui, draft: &mut Draft) {
    saving::xref_entry_eol(ui, draft);
    ui.add_space(10.0);
    saving::trailing_eol(ui, draft);
    ui.add_space(10.0);
    saving::edited_stream_compression(ui, draft);
    ui.add_space(10.0);
    saving::quad_point_order(ui, draft);
}

#[cfg(test)]
mod catalog_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_pageops::SeparationPolicy;
    use pdfcer_settings::{CmykIntent, Settings};

    /// Every settings-page source, here and in the base crate's
    /// `settingspages`, paired with its module name.
    const SOURCES: &[(&str, &str)] = &[
        ("mod", include_str!("lib.rs")),
        // The base crate's half of this window: `Draft` and the pages that
        // need no document state.
        (
            "settingspages",
            include_str!("../../pdfcer-gui-base/src/settingspages/mod.rs"),
        ),
        ("appearance", include_str!("appearance.rs")),
        ("colour", include_str!("colour.rs")),
        ("acrobat", include_str!("acrobat.rs")),
        ("comments", include_str!("comments.rs")),
        // Binds no `Settings` field at all - its one stored value is a
        // `Prefs` field, and the act it performs is outside pdfcer entirely -
        // so listing it changes no verdict today. It is listed anyway: the
        // check is about the DIRECTORY being fully scanned, and a module
        // exempted because it happens to bind nothing is a module nobody
        // re-checks when it starts binding something.
        (
            "defaultapp",
            include_str!("../../pdfcer-gui-base/src/defaultappsetting.rs"),
        ),
        // Two windows of their own, not pages of this one: listed so a
        // control either binds is still seen.
        ("cardswitches", include_str!("cardswitches.rs")),
        ("defaultappask", include_str!("defaultappask.rs")),
        ("display", include_str!("display.rs")),
        ("fonts", include_str!("fonts.rs")),
        ("forms", include_str!("forms.rs")),
        ("images", include_str!("images.rs")),
        ("measuring", include_str!("measuring.rs")),
        ("nav", include_str!("nav.rs")),
        ("ocr", include_str!("ocr.rs")),
        ("printpresets", include_str!("printpresets.rs")),
        ("textsize", include_str!("textsize.rs")),
        ("moving", include_str!("moving.rs")),
        ("pages", include_str!("pages.rs")),
        (
            "preset",
            include_str!("../../pdfcer-gui-base/src/settingspages/preset.rs"),
        ),
        // Binds no `Settings` field either — its one stored value is a `Prefs`
        // field — and is listed for `defaultapp`'s reason above.
        ("redaction", include_str!("redaction.rs")),
        ("remote", include_str!("remote.rs")),
        ("rasterchoices", include_str!("rasterchoices.rs")),
        ("renderlimits", include_str!("renderlimits.rs")),
        ("redraw", include_str!("redraw.rs")),
        ("saving", include_str!("saving.rs")),
        // Its absence would make the completeness test report
        // `Settings::acrobat_trust_store` as uncontrolled with the control
        // written and working — the failure that
        // `every_source_in_this_directory_is_listed` exists to catch, and the
        // reason a module is listed in the edit that creates it rather than
        // afterwards.
        ("signatures", include_str!("signatures.rs")),
        ("keys", include_str!("keys.rs")),
        ("snapshot", include_str!("snapshot.rs")),
        (
            "keyscatalog",
            include_str!("../../pdfcer-gui-base/src/settingspages/keyscatalog.rs"),
        ),
        (
            "text",
            include_str!("../../pdfcer-gui-base/src/settingspages/text.rs"),
        ),
        (
            "widgets",
            include_str!("../../pdfcer-gui-base/src/settingspages/widgets.rs"),
        ),
    ];

    /// EVERY MODULE THIS DIRECTORY OR `settingspages` DECLARES IS IN [`SOURCES`].
    #[test]
    fn every_source_in_this_directory_is_listed() {
        let mut declared: Vec<String> = Vec::new();
        for src in [
            include_str!("lib.rs"),
            include_str!("../../pdfcer-gui-base/src/settingspages/mod.rs"),
        ] {
            let file = syn::parse_file(src).expect("a settings mod.rs did not parse");
            declared.extend(file.items.iter().filter_map(|item| match item {
                syn::Item::Mod(m) if m.content.is_none() && m.ident != "catalog_tests" => {
                    Some(m.ident.to_string())
                }
                _ => None,
            }));
        }
        assert!(
            declared.len() >= 8,
            "parsed {} module declaration(s) — the PARSER is stale, not the list.",
            declared.len()
        );
        let listed: Vec<&str> = SOURCES.iter().map(|(name, _)| *name).collect();
        for name in declared {
            assert!(
                listed.contains(&name.as_str()),
                "`{name}.rs` is not in SOURCES, so any control it binds is invisible to \
                 `every_setting_the_store_carries_has_a_control_in_this_window` — which will \
                 then report that setting as having no control at all, whether or not it has \
                 one. Add it."
            );
        }
    }

    /// **Every setting `pdfcer-core` carries has a control in this window.**
    #[test]
    fn every_setting_the_store_carries_has_a_control_in_this_window() {
        let file = Settings::default().write_to_string();
        let keys: Vec<&str> = file
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with('#') && !line.is_empty())
            .filter_map(|line| line.split_once('='))
            .map(|(key, _)| key.trim())
            .collect();

        // A floor, so a change to the file format that stopped this parser
        // finding anything reports ITSELF rather than reporting that every
        // setting is covered. An instrument that can only return one answer
        // cannot detect the thing it was added to detect.
        assert!(
            keys.len() >= 10,
            "parsed {} key(s) out of the settings file — the PARSER is stale, not the window. \
             `Settings::write_to_string` no longer emits `key = value` lines this test can read.",
            keys.len()
        );

        // Collected rather than asserted one at a time: an engine pin bump
        // commonly adds a related PAIR of settings, and a test that stops at
        // the first makes the operator discover the second on the next run.
        let missing: Vec<&str> = keys
            .into_iter()
            .filter(|key| {
                // The render limits are one field holding a table, and so are
                // the drawing choices, so a key is bound where that field is
                // edited AND the key is named; `renderlimits::tests` and
                // `rasterchoices::tests` click each one to prove it.
                let (needle, quoted) = if pdfcer_settings::RENDER_LIMIT_KEYS.contains(key) {
                    ("working.render_limits".to_owned(), format!("\"{key}\""))
                } else if pdfcer_settings::RASTER_CHOICE_KEYS.contains(key) {
                    ("working.raster_choices".to_owned(), format!("\"{key}\""))
                } else {
                    (format!("working.{key}"), String::new())
                };
                !SOURCES
                    .iter()
                    .any(|(_, src)| src.contains(&needle) && src.contains(&quoted))
            })
            .collect();
        assert!(
            missing.is_empty(),
            "{} setting(s) honoured by the engine have NO control in this window, so an \
             operator can only change them by hand-editing settings.txt — which is not a user \
             interface: {}. Add each to whichever group matches the SYMPTOM that would send \
             somebody looking for it (see the module header), rather than to whichever group \
             is shortest.",
            missing.len(),
            missing.join(", ")
        );
    }

    /// The shell's own preferences are **not** covered by the sweep above, and
    /// this records why rather than leaving the gap implied.
    #[test]
    fn the_sweep_is_scoped_to_the_engines_store_on_purpose() {
        let draft = Draft::new(
            &Settings::default(),
            &pdfcer_gui_prefs::prefs::Prefs::default(),
        );
        // Both halves exist and are distinct fields; the assertion is that this
        // test's premise is still true, so its doc comment is not describing a
        // structure that has since changed.
        let _ = &draft.working;
        let _ = &draft.working_prefs;
    }

    /// Opening the window is not an edit.
    #[test]
    fn a_fresh_draft_is_not_dirty() {
        let draft = Draft::new(
            &Settings::default(),
            &pdfcer_gui_prefs::prefs::Prefs::default(),
        );
        assert!(!draft.is_dirty());
        assert!(draft.is_all_default());
    }

    /// Changing a value makes Save live and Restore live.
    #[test]
    fn changing_a_value_makes_the_draft_dirty() {
        let mut draft = Draft::new(
            &Settings::default(),
            &pdfcer_gui_prefs::prefs::Prefs::default(),
        );
        // ⇒ **A test that names a specific value to prove "something changed"
        // is coupled to what the default is.** Assign the value that is
        // currently the default and the draft does not move, and the test fails
        // on a build where the dirty flag works perfectly. The assertion below
        // states the premise, so a move in the engine's defaults fails with
        // *"the test needs a CHANGE"* rather than with *"the dirty flag is
        // broken"*.
        draft.working.cmyk_intent = CmykIntent::NeutralBlack;
        assert_ne!(
            draft.working.cmyk_intent,
            Settings::default().cmyk_intent,
            "the test needs a CHANGE"
        );
        assert!(draft.is_dirty());
        assert!(!draft.is_all_default());
    }

    /// The dirty flag does not latch.
    #[test]
    fn changing_a_value_back_makes_it_clean_again() {
        let mut draft = Draft::new(
            &Settings::default(),
            &pdfcer_gui_prefs::prefs::Prefs::default(),
        );
        let was = draft.working.cmyk_intent;
        // Any value other than the default works here — the test is about the
        // flag not latching, not about colour — and the one requirement is that
        // it differs from `was`, which the assertion two lines down enforces.
        draft.working.cmyk_intent = CmykIntent::NeutralBlack;
        assert_ne!(draft.working.cmyk_intent, was, "the test needs a CHANGE");
        assert!(draft.is_dirty());
        draft.working.cmyk_intent = was;
        assert!(!draft.is_dirty(), "the dirty flag latched");
    }

    /// The two predicates must not collapse into one.
    #[test]
    fn a_draft_started_from_non_default_settings_is_clean_but_not_all_default() {
        // `Settings` is `#[non_exhaustive]`, so a struct expression is illegal
        // out of crate: the only shape available is start-from-default and
        // assign, which is what this seeds through.
        let mut seed = Settings::default();
        seed.separations = SeparationPolicy::Refuse;
        let draft = Draft::new(&seed, &pdfcer_gui_prefs::prefs::Prefs::default());
        assert!(!draft.is_dirty(), "loading is not editing");
        assert!(
            !draft.is_all_default(),
            "Restore defaults must stay available"
        );
    }

    /// Restore defaults reaches all-default without going through Save.
    #[test]
    fn restoring_defaults_is_a_draft_edit_and_nothing_else() {
        let mut seed = Settings::default();
        seed.separations = SeparationPolicy::Refuse;
        let mut draft = Draft::new(&seed, &pdfcer_gui_prefs::prefs::Prefs::default());
        draft.working = Settings::default();
        assert!(draft.is_all_default());
        // …and it is an *edit*, so Save is offered. The operator must confirm.
        assert!(
            draft.is_dirty(),
            "restoring defaults must leave something to save"
        );
    }
}
