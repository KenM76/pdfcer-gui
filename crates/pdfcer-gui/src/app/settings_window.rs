//! # `app::settings_window` — the four things pressing a button in Settings does
//!
//! The host half of [`crate::dialogs::settings`]. That module renders and
//! returns an [`Outcome`]; this one decides what an outcome *means*, and every
//! one of the four consequences below is a decision rather than plumbing.
//!
//! Kept out of `app/dispatch.rs` because it is not a command dispatch: the
//! Settings window raises its verbs from its own buttons, not from the ribbon,
//! and folding them into the command `match` would put three arms there that no
//! command id can reach.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/settings_window.md`.

use egui_shell::theme::Preset;
use pdfcer_settings::Settings;

use super::PdfcerApp;
use crate::dialogs::settings::{self, Outcome};

impl PdfcerApp {
    /// Draw the Settings window if it is open, and act on what was pressed.
    pub(super) fn settings_window(&mut self, ctx: &egui::Context) {
        // Read BEFORE the draft is borrowed mutably, and cloned rather than
        // borrowed: `settings_draft` and `acrobat` are both fields of `self`,
        // and the window needs one mutably and the other by shared reference.
        // A clone of one `PathBuf` and two enums, once per frame the Settings
        // window is open, is not a cost worth a borrow-splitting dance.
        let acrobat_viewer = self.acrobat.clone();
        let Some(draft) = self.settings_draft.as_mut() else {
            return;
        };

        let mut open = true;
        let outcome = settings::show(
            ctx,
            draft,
            &self.settings_store,
            &mut open,
            acrobat_viewer.as_ref(),
        );
        // The text size is how the window is read, not something it
        // configures: kept the moment it changes, and never left for Cancel.
        let scale = draft.working_prefs.settings_text_scale;
        if scale != draft.original_prefs.settings_text_scale {
            draft.original_prefs.settings_text_scale = scale;
            self.prefs.settings_text_scale = scale;
            if let Err(error) = self.prefs.save() {
                crate::diag::trace(|| {
                    format!("prefs-save-failed reason={error}") // ui-text-exempt: diagnostic trace
                });
            }
        }

        if std::mem::take(&mut draft.open_card_switches) {
            self.dialogs.open_card_switches();
        }
        // The card switches window saves `draw_pages` the moment it changes;
        // the draft adopts it so Save and Cancel keep it.
        let pages = self.prefs.card.draw_pages;
        if pages != draft.original_prefs.card.draw_pages {
            draft.original_prefs.card.draw_pages = pages;
            draft.working_prefs.card.draw_pages = pages;
        }

        match outcome {
            Outcome::Save => self.save_settings(),
            Outcome::Cancel => {
                // Nothing else. The theme reverts by itself, because the
                // per-frame token lookup falls back to `self.settings.theme`
                // the moment the draft is gone.
                self.settings_draft = None;
            }
            Outcome::RestoreDefaults => {
                // Replaces the DRAFT only, and does not save or close.
                //
                // "Restore defaults" is not the kind of button that should be
                // able to discard a configuration in one click with no way
                // back — and every other program that makes it immediate has
                // taught operators to expect that it is, which is exactly why
                // this one must not be. The operator still has to press Save,
                // and still has Cancel.
                draft.working = Settings::default();
                // Both stores, because the operator pressed one button. See
                // `Draft::working_prefs`.
                draft.working_prefs = crate::app::prefs::Prefs::default();
            }
            Outcome::Idle => {}
        }

        if !open {
            self.settings_draft = None;
        }
    }

    /// Adopt the working copy, write it, and make the change visible.
    fn save_settings(&mut self) {
        let Some(draft) = self.settings_draft.take() else {
            return;
        };

        // 1 + 2. BOTH stores adopted, and both before either write is
        // attempted — the window edits two files and the operator pressed one
        // button, so a half-adopted state would be a state they cannot see and
        // cannot have asked for.
        self.settings = draft.working;
        self.prefs = draft.working_prefs;

        // AND THE KEYMAP FOLLOWS THE PASTE-ORDER PREFERENCE — O58.
        //
        // `Prefs` is data; the shell's keymap is what a keystroke actually
        // consults. Adopting the preference without rewriting the binding would
        // give the operator a radio button that saves correctly, reloads
        // correctly, reads correctly in the pane — and changes nothing when they
        // press the key. That is precisely the silently-inert control this call
        // exists to prevent, and the same reason `wheel_paging` carries its own
        // live-apply branch in `frame.rs`.
        //
        // Unconditional rather than guarded on a change. `apply_paste_chords`
        // clears both chords and rewrites both, so its result depends only on
        // the preference — running it when nothing changed costs two map
        // operations and removes the need for a before/after snapshot that could
        // itself go stale.
        if let Some(shell) = self.shell.as_mut() {
            let prefs = &self.prefs;
            pdfcer_gui_chrome::manifest::keys::apply(shell, prefs.paste_chords, &prefs.shortcuts);
        }
        let _ = pdfcer_gui_textedit::installed::warm(&self.prefs);

        // AND THE ACROBAT PATH IS RE-RESOLVED — `OPERATOR_REQUESTS.md`
        // O122, and this is the paste-chord paragraph above applied to a
        // second setting for the identical reason.
        //
        // `Prefs::acrobat_path` is data; `PdfcerApp::acrobat` is what decides
        // whether the button is drawn and which program it starts. Adopting the
        // preference without re-resolving would give the operator a text field
        // that saves correctly, reloads correctly, reads back correctly — and
        // changes nothing until pdfcer is restarted: the same silently-inert
        // control again.
        //
        // It matters more here than it does for the paste chords, because
        // this setting's WHOLE PURPOSE is to be used by somebody who is looking
        // at an interface with no Acrobat button in it. If typing the path does
        // not make the button appear, they have no way to tell whether they got
        // the path right.
        //
        // After `self.prefs` is adopted, necessarily. `refresh_acrobat`
        // reads it.
        self.refresh_acrobat();

        // AND THE FIND STATE FOLLOWS THE BLANK-TRIMMING PREFERENCE —
        // `OPERATOR_REQUESTS.md` **O180**. The third instance of the paragraph
        // above, and it is written out a third time rather than summarised
        // because the failure it prevents is the same one each time and the
        // shape keeps recurring.
        //
        // `Prefs::find_trim_query` is the FILE. What a search actually
        // consults is `FindState::trim_query`, seeded once at construction
        // from the file. Adopting the preference without writing it across
        // would give the operator a tick that saves correctly, reloads
        // correctly, reads back correctly in this window — and changes
        // nothing about the next search until pdfcer is restarted. That is the
        // shape this shell guards against most often, and it is the precise
        // reason `apply_paste_chords` and `refresh_acrobat` are called here.
        //
        // `set_trim_query` clears any standing result set, and only when
        // the value actually changed — see its own doc. So pressing Save
        // without touching this tick does not throw away the hits the
        // operator is stepping through, while changing it does, because a
        // hit list computed under the old answer is wrong rather than stale.
        //
        // After `self.prefs` is adopted, necessarily.
        self.find.set_trim_query(self.prefs.find_trim_query);

        // Trace before the write, so a harness can see the adopted values
        // even if the write is what fails. `theme` is named separately because
        // it is the one setting whose effect is already on screen by now.
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "settings-save theme={:?} preset={:?} cmyk={:?} mask={:?} minify={:?} \
                 polarity={:?} unmappable={:?} actual_text={:?} missing_as={:?} \
                 separations={:?} xref_eol={:?} trailing_eol={:?} word_gap={} \
                 parallel_deg={} store={:?}",
                self.settings.theme,
                Preset::from_key(&self.settings.theme),
                self.settings.cmyk_intent,
                self.settings.mask_resample,
                self.settings.image_minify,
                self.settings.cmyk_jpeg_polarity,
                self.settings.unmappable_code,
                self.settings.actual_text,
                self.settings.missing_as,
                self.settings.separations,
                self.settings.xref_entry_eol,
                self.settings.trailing_eol,
                self.settings.word_gap_ratio,
                self.settings.parallel_epsilon_degrees,
                self.settings_store.kind,
            )
        });

        // 4 — the write, and its report.
        //
        // Success is SILENT, and that is this shell's convention rather than
        // an omission. `pdfcer_gui_decline`'s own note on the
        // save-a-copy path states it: there is deliberately no matching "it
        // worked" call, because the operator pressed a button in a window they
        // were looking at and the window closed. A sentence would narrate what
        // they just did — and a status bar that speaks on every success is one
        // an operator stops reading before the failure arrives.
        //
        // The store's `Display` is a developer's sentence, so it goes to the
        // trace beside the store kind rather than to the bar. The operator's
        // actionable half is *which folder*, and the settings window states
        // that on a line it draws every time it opens.
        match self.settings.save(&self.settings_store) {
            Ok(()) => {
                crate::diag::trace(|| {
                    format!(
                        // ui-text-exempt: diagnostic trace, never displayed in the UI
                        "settings-saved path={:?}",
                        self.settings_store.path
                    )
                });
            }
            Err(error) => {
                crate::diag::trace(|| {
                    format!(
                        // ui-text-exempt: diagnostic trace, never displayed in the UI
                        "settings-save-failed store={:?} path={:?} reason={error}",
                        self.settings_store.kind, self.settings_store.path,
                    )
                });
                // Recorded AFTER the adoption above, which is what makes the
                // sentence true. See the variant's own documentation.
                pdfcer_gui_decline::record_settings_not_saved();
            }
        }

        // The shell's own preferences, written to their own file.
        //
        // Separate from the engine's store and reported separately, because
        // they can fail separately — a settings write can succeed while a
        // preferences write fails, and telling the operator "settings were not
        // saved" when nearly all of them were would be worse than useless.
        //
        // The failure sentence is deliberately the SAME one, though: from the
        // operator's side both are "the choices I made in that window", they
        // pressed one button, and what they need to know is identical — this is
        // in force now and will be gone when pdfcer restarts. Two sentences
        // would be pdfcer explaining its own file layout.
        if let Err(error) = self.prefs.save() {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "prefs-save-failed reason={error}"
                )
            });
            pdfcer_gui_decline::record_settings_not_saved();
        } else {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "prefs-saved quality={:?} settle_ms={}",
                    self.prefs.render_quality, self.prefs.zoom_settle_ms,
                )
            });
        }

        // 3 — hand the new configuration to the open document and drop
        // everything derived under the old one, LAST, so a failed write still
        // leaves the session rendering under the settings it adopted.
        self.adopt_settings();
    }

    /// Adopt the word-gap settings from the ribbon: every open document's
    /// text is re-extracted under them and the settings file keeps them.
    /// Rasters stay — the gap changes what extraction reads, never what is
    /// drawn.
    pub(crate) fn adopt_word_gap(&mut self, ratio: f32, auto: bool) {
        self.settings.word_gap_ratio = ratio;
        self.settings.word_gap_auto = auto;
        let adopt_one = |status: &mut crate::app::state::Status| {
            if let crate::app::state::Status::Open(doc) = status {
                doc.settings.word_gap_ratio = ratio;
                doc.settings.word_gap_auto = auto;
                doc.invalidate_derived_text();
            }
        };
        adopt_one(&mut self.status);
        for parked in &mut self.parked {
            adopt_one(parked);
        }
        if let Err(error) = self.settings.save(&self.settings_store) {
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "settings-save-failed store={:?} path={:?} reason={error}",
                    self.settings_store.kind, self.settings_store.path,
                )
            });
            pdfcer_gui_decline::record_settings_not_saved();
        }
    }

    /// **Give the open document the current settings, and make stale
    /// everything that was derived under the previous ones.**
    pub(crate) fn adopt_settings(&mut self) {
        let settings = self.settings.clone();
        let prefs = self.prefs.clone();
        // **Every open document, not only the one on screen.**
        //
        // The snapshot-plus-caches argument above is a property of an
        // `OpenDoc`, not of the active one: a parked document keeps its page
        // texture and its strip cache (`crate::app::documents` §4 says why),
        // so a parked document left un-adopted would be a cached picture drawn
        // under the operator's *previous* colour answers, revealed the moment
        // they clicked its tab. That is the same "a control that reads back
        // what you set and does not do it" failure this function exists to
        // prevent, delayed by one click and therefore harder to attribute.
        //
        // Written as one closure over `status` and every parked slot rather
        // than as two copies of the body, so a fourth thing to invalidate
        // cannot be added to one and missed on the other.
        let adopt_one = |status: &mut crate::app::state::Status| {
            let crate::app::state::Status::Open(doc) = status else {
                return;
            };
            doc.settings = settings.clone();
            // The shell's own preferences ride along, because `render_quality`
            // is baked into a cached texture exactly as the engine's rendering
            // settings are. Two stores, one snapshot point, one invalidation —
            // see `OpenDoc::prefs`.
            doc.prefs = prefs.clone();
            pdfcer_gui_settings::redraw::every_page(doc);
            // Derived text: the page-text cache and everything computed from
            // it. Three settings change what an extraction produces, and one of
            // them can make a whole run vanish — so a stale extraction is not
            // merely differently-spaced, it can be missing content that a
            // find or a redaction-by-pattern would then fail to see.
            doc.invalidate_derived_text();
        };
        adopt_one(&mut self.status);
        for parked in &mut self.parked {
            adopt_one(parked);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::PdfcerApp;
    use crate::app::state::Status;
    use pdfcer_gui_base::opendoc::fixtures::engine_fixture;
    use pdfcer_gui_base::settings::SettingsExt;
    use pdfcer_settings::{CmykIntent, UnmappableCode};

    /// A four-page fixture from the engine's own corpus, as the other
    /// lifecycle tests use.
    const FIXTURE: &str = "pageops/four-pages.pdf";

    /// **Opening a document gives it the operator's settings.**
    #[test]
    fn opening_a_document_adopts_the_operators_settings() {
        let mut app = PdfcerApp::new();
        app.settings.cmyk_intent = CmykIntent::Calibrated;
        app.settings.unmappable_code = UnmappableCode::Omit;

        app.open_path(engine_fixture(FIXTURE));

        let Status::Open(doc) = &app.status else {
            panic!("the fixture did not open");
        };
        assert_eq!(
            doc.settings.cmyk_intent,
            CmykIntent::Calibrated,
            "the document was opened under pdfcer's own colour answer rather than the operator's"
        );
        assert_eq!(doc.settings.unmappable_code, UnmappableCode::Omit);
    }

    /// **Adopting settings drops everything derived under the old ones.**
    #[test]
    fn adopting_settings_drops_the_text_derived_under_the_old_ones() {
        let mut app = PdfcerApp::new();
        app.open_path(engine_fixture(FIXTURE));

        // Fill the cache, and prove it filled — a test that asserted a cache
        // was empty afterwards would pass on a cache that had never worked.
        let filled = match &app.status {
            Status::Open(doc) => {
                let _ = doc.page_text();
                doc.page_text.built_for.get().is_some()
            }
            _ => panic!("the fixture did not open"),
        };
        assert!(
            filled,
            "the page-text cache never filled, so this proves nothing"
        );

        app.settings.unmappable_code = UnmappableCode::QuestionMark;
        app.adopt_settings();

        match &app.status {
            Status::Open(doc) => {
                assert!(
                    doc.page_text.built_for.get().is_none(),
                    "the extraction cached under the previous settings survived the change"
                );
                assert_eq!(doc.settings.unmappable_code, UnmappableCode::QuestionMark);
            }
            _ => panic!("the document closed itself"),
        }
    }

    /// **A changed render limit or drawing choice makes every page's picture stale, and no
    /// render of the old settings survives it.**
    #[test]
    fn adopting_settings_redraws_every_page_under_the_new_limits() {
        let mut app = PdfcerApp::new();
        app.open_path(engine_fixture(FIXTURE));
        let Status::Open(doc) = &mut app.status else {
            panic!("the fixture did not open");
        };
        let before: Vec<u64> = (0..4).map(|p| doc.page_epochs.get(p)).collect();
        // A picture of the current page under the old settings.
        doc.page_texture_epoch = before[0];
        let request = doc
            .render_request_for(0, 1.0)
            .expect("the fixture's first page can be asked for");
        let _ = doc.render_worker.spawn(request);

        app.settings
            .render_limits
            .set("max_coverage", pdfcer_settings::LimitSetting::At(0));
        let choice = app
            .settings
            .raster_choices
            .set("image_edges", "antialiased");
        choice.expect("a known choice");
        app.adopt_settings();

        let Status::Open(doc) = &app.status else {
            panic!("the document closed itself");
        };
        for (page, old) in before.iter().enumerate() {
            assert_ne!(
                doc.page_epochs.get(page),
                *old,
                "page {page} still counts as drawn under the new settings"
            );
        }
        assert_ne!(
            doc.page_texture_epoch,
            doc.page_epochs.get(0),
            "the page on screen would not be redrawn"
        );
        assert!(
            !doc.render_worker.is_rendering(),
            "a render of the old settings would be shown as the new page"
        );
        let options = doc.settings.render_options();
        assert_eq!(options.render_limits.max_coverage, Some(0));
        assert_eq!(options.image_edges, pdfcer_render::ImageEdges::Antialiased);
    }
}
