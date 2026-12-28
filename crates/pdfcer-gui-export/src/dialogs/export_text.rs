//! # `dialogs::export_text` — the words on the page, in a file anything can
//! read
//!
//! Design and rationale: `docs/modules/pdfcer-gui-export/dialogs/export_text.md`.

use egui::Ui;

use crate::text::export_text as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::exporttext::{OcrLayerFilter, TextExportPlan, ocr_layer_key};
use pdfcer_gui_base::imageexport::resolve_pages;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_prefs::exportoptions::PageScope;
use pdfcer_gui_prefs::exportoptions::{LineEndings, PageSeparator, TextOrder};

/// The region this dialog publishes for its body.
pub const REGION_BODY: &str = "dialog:export-text"; // ui-text-exempt: trace region name, never displayed
/// The region ONE page-scope radio publishes.
#[must_use]
pub const fn region_for_scope(scope: PageScope) -> &'static str {
    match scope {
        // ui-text-exempt: trace region names, matched by tools/ui-verify and
        // never displayed.
        PageScope::AllPages => "export-text.pages.all",
        PageScope::CurrentPage => "export-text.pages.current",
        PageScope::Typed => "export-text.pages.typed",
    }
}
/// The region the page-scope radio GROUP publishes — all three together, plus
/// the range box.
pub const REGION_PAGES: &str = "export-text.pages"; // ui-text-exempt: trace region name, never displayed
/// The region ONE separator radio publishes. Same argument as
/// [`region_for_scope`], and the same reason: **which one is ticked on open**
/// is now a question worth asking.
#[must_use]
pub const fn region_for_separator(separator: PageSeparator) -> &'static str {
    match separator {
        // ui-text-exempt: trace region names, matched by tools/ui-verify and
        // never displayed.
        PageSeparator::FormFeed => "export-text.separator.form-feed",
        PageSeparator::Marker => "export-text.separator.marker",
    }
}
/// The region ONE text-order radio publishes.
#[must_use]
pub const fn region_for_order(order: TextOrder) -> &'static str {
    match order {
        // ui-text-exempt: trace region names, matched by tools/ui-verify and
        // never displayed.
        TextOrder::AsDrawn => "export-text.order.as-drawn",
        TextOrder::Reading => "export-text.order.reading",
    }
}
/// The region ONE recognised-text radio publishes.
#[must_use]
pub const fn region_for_recognised(filter: OcrLayerFilter) -> &'static str {
    match filter {
        // ui-text-exempt: trace region names, never displayed.
        OcrLayerFilter::OnlyOcrLayer => "export-text.recognised.only",
        OcrLayerFilter::WithoutOcrLayer => "export-text.recognised.without",
        _ => "export-text.recognised.all",
    }
}
/// The region the Windows-line-endings checkbox publishes.
pub const REGION_LINE_ENDINGS: &str = "export-text.line-endings"; // ui-text-exempt: trace region name, never displayed
/// The region the byte-order-mark checkbox publishes.
pub const REGION_BOM: &str = "export-text.bom"; // ui-text-exempt: trace region name, never displayed
/// The region the Export button publishes.
pub const REGION_EXPORT: &str = "export-text.export"; // ui-text-exempt: trace region name, never displayed

/// The Export-text window's live state.
pub struct ExportTextDialog {
    /// The page on screen when the window opened.
    ///
    /// **Frozen at open**, for the reason every page-scoped window here freezes
    /// it: an operator who opens this on page 7 and pages away behind it must
    /// not export page 9. The radio label says which page, so the choice stays
    /// checkable.
    page_index: usize,
    /// How many pages the document has, frozen with the above and for the same
    /// reason.
    page_count: usize,
    /// Which pages.
    ///
    /// # Why this window opens on **every page** where the image window
    /// opens on *this page only*
    ///
    /// The shipped value lives in [`pdfcer_gui_prefs::prefs::ExportTextPrefs`] as of
    /// **O196** and the operator can now change it by exporting; the *argument*
    /// stays here, because it is an argument about this window's verb and the
    /// preferences file cites this file for it by name.
    ///
    /// The two verbs are asked for in different moods. A picture of a page is a
    /// picture of *a* page — fifty PNGs is a directory nobody wanted, and the
    /// image window's own multi-file naming rule exists because that scope is
    /// the unusual one. The text of a document is asked for to search it, to
    /// diff it, or to paste it into a specification, and all three want the
    /// whole thing. The verb one group over that already answers *"the text of
    /// THIS page"* is `file.copy_page_text`, and it is one keystroke.
    scope: PageScope,
    /// The typed range, kept across scope changes so switching to **Every
    /// page** and back does not lose what was typed.
    ///
    /// ⚠ **Not remembered between jobs**, and that is O196's one deliberate
    /// omission here: a typed range is a statement about *this document's* page
    /// numbering. See [`Self::open`].
    range_text: String,
    /// What goes between one page and the next.
    ///
    /// The shipped default is the engine's own separator — see
    /// `PageSeparator::FormFeed`. Defaulting to the marker would make the
    /// departure from the clipboard's bytes the thing an operator has to notice
    /// and undo, and the argument for that is now on
    /// [`pdfcer_gui_prefs::prefs::ExportTextPrefs`] with the value it argues for.
    separator: PageSeparator,
    /// As drawn, or in inferred reading order.
    order: TextOrder,
    /// How lines end.
    line_endings: LineEndings,
    /// Whether the file opens with a UTF-8 byte-order mark.
    byte_order_mark: bool,
    /// Pages carrying an OCR layer pdfcer wrote, counted at open; zero hides
    /// the recognised-text choice.
    layer_pages: usize,
    /// The recognised-text choice. Not remembered between jobs: it is a
    /// statement about this document's layer.
    ocr_layer: OcrLayerFilter,
    /// Set by Export, consumed after the window's closure returns.
    export_requested: bool,
    /// Set by Cancel, consumed by [`Self::show`].
    close_requested: bool,
}

impl ExportTextDialog {
    /// Open the window for the document on screen, seeded from what the last
    /// text export asked for.
    #[must_use]
    pub fn open(doc: &OpenDoc, remembered: &pdfcer_gui_prefs::prefs::ExportTextPrefs) -> Self {
        let page_index = doc.view.page_index;
        let page_count = doc.pages.len();
        let dialog = Self {
            page_index,
            page_count,
            scope: remembered.scope,
            // Deliberately empty — see the note on this function.
            range_text: String::new(),
            separator: remembered.separator,
            order: remembered.order,
            line_endings: remembered.line_endings,
            byte_order_mark: remembered.byte_order_mark,
            layer_pages: crate::dialogs::recognised::layer_pages(doc),
            ocr_layer: OcrLayerFilter::All,
            export_requested: false,
            close_requested: false,
        };

        // **Traced from the BUILT dialog, and the position of these lines
        // is the whole point of them.**
        //
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "export-text-open page={} pages={} scope={} separator={} order={} endings={} bom={} \
                 ocr_layer_pages={}",
                dialog.page_index,
                dialog.page_count,
                // Stable lowercase tokens, never `{:?}`. This project's
                // standing lesson, and the preferences file's own `*_key`
                // functions are what produce them, so the token a check reads
                // here and the token on disk cannot drift.
                pdfcer_gui_prefs::prefs::exporting::page_scope_key_or(
                    dialog.scope,
                    pdfcer_gui_prefs::prefs::ExportTextPrefs::default().scope,
                ),
                pdfcer_gui_prefs::prefs::exporting::separator_key(dialog.separator),
                pdfcer_gui_prefs::prefs::exporting::text_order_key(dialog.order),
                pdfcer_gui_prefs::prefs::exporting::line_endings_key(dialog.line_endings),
                u8::from(dialog.byte_order_mark),
                dialog.layer_pages,
            )
        });
        dialog
    }

    /// **This window's state, reduced to what a different document would still
    /// want** — the producing half of `OPERATOR_REQUESTS.md` **O196**.
    fn habits(&self) -> pdfcer_gui_prefs::prefs::ExportTextPrefs {
        pdfcer_gui_prefs::prefs::ExportTextPrefs {
            scope: self.scope,
            separator: self.separator,
            order: self.order,
            line_endings: self.line_endings,
            byte_order_mark: self.byte_order_mark,
        }
    }

    /// Draw it. Returns `false` when it should close.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        actions: &mut Vec<Action>,
        prefs: &mut pdfcer_gui_prefs::prefs::Prefs,
    ) -> bool {
        let (frame, ()) = pdfcer_gui_base::dialoghost::Host::new(
            "export-text", // ui-text-exempt: a viewport key, never displayed.
            t::window_title(),
            egui::vec2(460.0, 600.0),
            egui::vec2(360.0, 320.0),
        )
        .show(ctx, |ui| {
            pdfcer_gui_base::diag::ui_rect(REGION_BODY, ui.max_rect());
            pdfcer_gui_base::dialoghost::Host::scrolled(
                ui,
                self,
                |ui, me| me.body(ui),
                |ui, me| {
                    me.buttons(ui);
                },
            );
        });
        let open = !frame.closed;

        if std::mem::take(&mut self.export_requested)
            && let Some(plan) = self.plan()
        {
            // O196, and the POSITION is the decision: the habits are
            // written when the operator presses Export, never when the window
            // closes. Closing without exporting is how a person says *"not
            // this"*. The argument is in
            // [`crate::exportremembered`], stated once for all three
            // export windows.
            crate::exportremembered::remember_text(self.habits(), prefs);
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "export-text-requested pages={} separator={} endings={} bom={} recognised={}",
                    plan.pages.len(),
                    // Tokens, never `{:?}`: the same reduction the preferences
                    // file performs, so a check reading this line and a check
                    // reading the file cannot disagree. A `{:?}` on a
                    // payload-carrying variant prints the payload too, and the
                    // failure message then quotes the truth while the assertion
                    // reports the opposite.
                    pdfcer_gui_prefs::prefs::exporting::separator_key(plan.separator),
                    pdfcer_gui_prefs::prefs::exporting::line_endings_key(plan.line_endings),
                    u8::from(plan.byte_order_mark),
                    ocr_layer_key(plan.ocr_layer),
                )
            });
            actions.push(Action::Write(
                pdfcer_gui_base::writeaction::WriteAction::Text { plan },
            ));
            return false;
        }
        open && !std::mem::take(&mut self.close_requested)
    }

    /// The pages this window is currently offering, or `None` when the typed
    /// range names none.
    fn pages(&self) -> Option<Vec<usize>> {
        resolve_pages(
            self.scope,
            &self.range_text,
            self.page_count,
            self.page_index,
        )
    }

    /// The plan, or `None` when there is nothing to export.
    fn plan(&self) -> Option<TextExportPlan> {
        Some(TextExportPlan {
            pages: self.pages()?,
            separator: self.separator,
            order: self.order,
            line_endings: self.line_endings,
            byte_order_mark: self.byte_order_mark,
            ocr_layer: self.ocr_layer,
        })
    }

    /// The whole window body.
    fn body(&mut self, ui: &mut Ui) {
        ui.label(t::intro());
        ui.add_space(8.0);

        self.pages_group(ui);
        ui.add_space(8.0);
        self.order_group(ui);
        ui.add_space(8.0);
        if self.layer_pages > 0 {
            crate::dialogs::recognised::section(
                ui,
                &mut self.ocr_layer,
                self.layer_pages,
                region_for_recognised,
            );
            ui.add_space(8.0);
        }
        self.separator_group(ui);
        ui.add_space(8.0);
        self.file_group(ui);
        ui.add_space(8.0);
        self.losses_group(ui);
    }

    /// Export and Cancel, pinned below the scrolling options so both stay
    /// reachable however short the window is.
    fn buttons(&mut self, ui: &mut Ui) {
        let pages = self.pages();
        ui.horizontal(|ui| {
            // Disabled rather than absent when the typed range names no page —
            // P3's rule: a greyed control beside the sentence saying why teaches
            // what to change; a control that vanishes teaches that the window is
            // unpredictable.
            let response = ui.add_enabled(pages.is_some(), egui::Button::new(t::export_button()));
            pdfcer_gui_base::diag::ui_rect(REGION_EXPORT, response.rect);
            if response.clicked() {
                self.export_requested = true;
            }
            if ui.button(t::cancel_button()).clicked() {
                self.close_requested = true;
            }
        });
    }

    /// Which pages, and — live — whether the typed range names any.
    fn pages_group(&mut self, ui: &mut Ui) -> Option<Vec<usize>> {
        // No `.strong()` anywhere in this window — R84 / DEFECTS.md D11.
        ui.label(t::pages_heading());
        let start = ui.cursor();
        // Each radio's OWN rectangle, for O196 — see [`region_for_scope`].
        let response = ui.radio_value(
            &mut self.scope,
            PageScope::AllPages,
            t::pages_all(self.page_count),
        );
        pdfcer_gui_base::diag::ui_rect(region_for_scope(PageScope::AllPages), response.rect);
        let response = ui.radio_value(
            &mut self.scope,
            PageScope::CurrentPage,
            t::pages_current(self.page_index.saturating_add(1)),
        );
        pdfcer_gui_base::diag::ui_rect(region_for_scope(PageScope::CurrentPage), response.rect);
        ui.horizontal(|ui| {
            let response = ui.radio_value(&mut self.scope, PageScope::Typed, t::pages_range());
            pdfcer_gui_base::diag::ui_rect(region_for_scope(PageScope::Typed), response.rect);
            // Typing in the box selects the radio. Without it an operator types
            // a range, presses Export and gets every page — the classic shape of
            // this control getting it wrong, and one the print dialog already
            // avoids.
            if ui.text_edit_singleline(&mut self.range_text).changed() {
                self.scope = PageScope::Typed;
            }
        });
        ui.weak(t::pages_range_hint());

        let pages = self.pages();
        // Drawn only for the typed case: the other two scopes can fail solely on
        // an empty document, which the command's own `doc.pages` predicate
        // already excludes, and a sentence explaining an unreachable state
        // trains the operator to skip the bar.
        if pages.is_none() && self.scope == PageScope::Typed {
            ui.label(t::pages_range_invalid(self.page_count));
        }
        pdfcer_gui_base::diag::ui_rect(REGION_PAGES, start.union(ui.cursor()));
        pages
    }

    /// In what order each page's words are written.
    fn order_group(&mut self, ui: &mut Ui) {
        ui.label(t::order_heading());
        for (order, label, hint) in [
            (
                TextOrder::AsDrawn,
                t::order_as_drawn(),
                t::order_as_drawn_hint(),
            ),
            (
                TextOrder::Reading,
                t::order_reading(),
                t::order_reading_hint(),
            ),
        ] {
            let response = ui.radio_value(&mut self.order, order, label);
            pdfcer_gui_base::diag::ui_rect(region_for_order(order), response.rect);
            ui.weak(hint);
        }
    }

    /// What goes between one page and the next.
    fn separator_group(&mut self, ui: &mut Ui) {
        ui.label(t::separator_heading());
        // Each radio's OWN rectangle, for O196 — see
        // [`region_for_separator`].
        let response = ui.radio_value(
            &mut self.separator,
            PageSeparator::FormFeed,
            t::separator_form_feed(),
        );
        pdfcer_gui_base::diag::ui_rect(
            region_for_separator(PageSeparator::FormFeed),
            response.rect,
        );
        ui.weak(t::separator_form_feed_hint());
        let response = ui.radio_value(
            &mut self.separator,
            PageSeparator::Marker,
            t::separator_marker(),
        );
        pdfcer_gui_base::diag::ui_rect(region_for_separator(PageSeparator::Marker), response.rect);
        // Not `weak`. This is the one hint in the window that says pdfcer will
        // put words of its own into the operator's file, and a quiet grey line
        // is the thing an operator skips.
        ui.label(t::separator_marker_hint());
    }

    /// How the bytes are written.
    fn file_group(&mut self, ui: &mut Ui) {
        ui.label(t::file_heading());
        // The encoding is a STATEMENT, not a control. There is no code-page
        // option and there will not be one: a CAD drawing carries degree signs
        // and diameter marks, and offering an encoding that cannot represent
        // them is offering a way to lose them silently.
        ui.weak(t::encoding_line());
        let response = ui.checkbox(&mut self.byte_order_mark, t::bom());
        pdfcer_gui_base::diag::ui_rect(REGION_BOM, response.rect);
        ui.weak(t::bom_hint());

        // Read and written through the enum rather than mirrored into a local
        // `bool` — `dialogs::export_dxf`'s rule for `DxfText`: a shadow copy is
        // how a window comes to show one thing and write another.
        let mut windows = matches!(self.line_endings, LineEndings::Windows);
        let response = ui.checkbox(&mut windows, t::line_endings_windows());
        pdfcer_gui_base::diag::ui_rect(REGION_LINE_ENDINGS, response.rect);
        if response.changed() {
            self.line_endings = if windows {
                LineEndings::Windows
            } else {
                LineEndings::AsExtracted
            };
        }
        ui.weak(t::line_endings_hint());
    }

    /// The standing losses — true of every text export of every document, and
    /// therefore sayable before the press.
    fn losses_group(&mut self, ui: &mut Ui) {
        ui.label(t::loses_heading());
        ui.label(t::loses_layout());
        ui.label(t::loses_breaks());
        ui.label(t::loses_style());
    }
}

/// Open the window for `status`, or decline.
#[must_use]
pub fn open_for(
    status: &Status,
    remembered: &pdfcer_gui_prefs::prefs::ExportTextPrefs,
) -> Option<ExportTextDialog> {
    match status {
        Status::Open(doc) if !doc.pages.is_empty() => Some(ExportTextDialog::open(doc, remembered)),
        _ => None,
    }
}
