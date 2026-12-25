//! # `dialogs::textannot::stamps` — the stamp gallery and its size chooser
//!
//! The seven standard stamps, the operator's own (grouped by the category
//! their collection declares, as Acrobat's stamp menu shows them), and the
//! label-size chooser a standard stamp carries.

use egui::Ui;
use pdfcer_forms::annot_author::StampName;
use pdfcer_gui_base::stamps::library::CustomStamp;
use pdfcer_gui_base::wordmarkup::{STAMP_SIZES, STAMPS};

use super::{REGION_CUSTOM_STAMPS, REGION_STAMP_SIZE, TextAnnotDialog, st, t};

impl TextAnnotDialog {
    /// The stamp gallery: the seven standard stamps, then the operator's own.
    pub(super) fn gallery(&mut self, ui: &mut Ui) {
        // Radios rather than a combo: seven entries read at a glance, and the
        // window has the room.
        for stamp in STAMPS {
            let selected = self.custom.is_none() && self.stamp == *stamp;
            if ui.radio(selected, t::stamp_label(*stamp)).clicked() {
                self.select_standard(*stamp);
            }
        }
        ui.add_space(4.0);
        ui.label(egui::RichText::new(t::stamp_bound()).small().weak());
        let _ = self.custom_stamps(ui);
        // The size sets the label text the engine draws for a standard stamp;
        // a custom stamp's words are pixels in its artwork, so for one the
        // chooser governs nothing and is absent (R9).
        if self.custom.is_none() {
            self.sizes(ui);
        }
    }

    /// **The stamp's label-size chooser**, so the size is chosen before the
    /// box is drawn.
    pub(super) fn sizes(&mut self, ui: &mut Ui) {
        ui.add_space(8.0);
        ui.label(t::stamp_size_heading());
        let top = ui.cursor().min;
        let response = egui::ComboBox::from_id_salt("text-annot-stamp-size") // ui-text-exempt: internal widget id
            .selected_text(t::stamp_size_label(self.stamp_size))
            .show_ui(ui, |ui| self.size_entries(ui))
            .response;
        // The region covers the heading and the control, not the popup, which
        // has its own layer and exists only while open. Published through
        // `ui_rect_visible` because a check presses it, and a region scrolled
        // out of view is not a control the operator can use.
        crate::diag::ui_rect_visible(
            REGION_STAMP_SIZE,
            egui::Rect::from_min_max(top, ui.cursor().min).union(response.rect),
            ui.clip_rect(),
        );
        // The window reports what it shows, a separate fact from the size
        // reaching the engine (`stamp-style size=`). Keyed on
        // [`StampSize::trace_token`](pdfcer_gui_base::wordmarkup::StampSize::trace_token),
        // never on the operator copy, and de-duplicated because this runs
        // every frame.
        crate::diag::trace_changed("stamp-size-chooser", || {
            let token = self.stamp_size.trace_token();
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("stamp-size-chooser selected={token}")
        });
        ui.label(egui::RichText::new(t::stamp_size_bound()).small().weak());
    }

    /// The open chooser's entries. Each declares `…stamp-size.<token>`, the
    /// token the commit's `stamp-style size=` carries, so a driven check
    /// presses an entry by name rather than by row arithmetic. They exist only
    /// while the popup is open.
    fn size_entries(&mut self, ui: &mut Ui) {
        for size in STAMP_SIZES {
            let entry =
                ui.selectable_value(&mut self.stamp_size, *size, t::stamp_size_label(*size));
            crate::diag::ui_rect(
                // ui-text-exempt: diagnostic region name, never displayed.
                &format!("{REGION_STAMP_SIZE}.{}", size.trace_token()),
                entry.rect,
            );
        }
    }

    /// **Select a standard stamp**, and clear whatever custom one was live.
    pub(super) fn select_standard(&mut self, stamp: StampName) {
        self.stamp = stamp;
        self.custom = None;
    }

    /// **Select one of the operator's own stamps.**
    pub(super) fn select_custom(&mut self, stamp: CustomStamp) {
        self.custom = Some(stamp);
    }

    /// **The operator's own stamps**, grouped by the category their collection
    /// declares — which is the same heading Acrobat's stamp menu shows.
    pub(super) fn custom_stamps(&mut self, ui: &mut Ui) -> bool {
        if self.library.is_empty() {
            return false;
        }
        let top = ui.cursor().min;
        // Applied before the note below, so the disclosure for a dynamic stamp
        // appears on the same frame the operator chooses one.
        if let Some(stamp) = self.custom_rows(ui) {
            self.select_custom(stamp);
        }
        // The pre-commit disclosure for a dynamic stamp (R8b): in the window,
        // only once one is chosen, while the choice is still reversible.
        if self.custom.as_ref().is_some_and(|c| c.dynamic) {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(st::gallery_dynamic_note())
                    .small()
                    .weak(),
            );
        }
        // The census region: everything drawn above, headings included, down
        // to where the next widget would go. Unclipped, because it answers
        // "are his stamps offered?" and may run past the viewport; the
        // ordinal-keyed rows are the press targets.
        crate::diag::ui_rect(
            REGION_CUSTOM_STAMPS,
            egui::Rect::from_min_max(top, egui::pos2(ui.min_rect().max.x, ui.cursor().min.y)),
        );
        true
    }

    /// One heading per category and one radio per stamp; the stamp clicked
    /// this frame, if any. The caller applies it once the borrow of the
    /// library ends, so the pressed radio draws unselected for this frame only.
    fn custom_rows(&self, ui: &mut Ui) -> Option<CustomStamp> {
        let mut index = 0usize;
        let mut picked = None;
        for category in &self.library.categories {
            ui.add_space(6.0);
            let heading = if category.name.is_empty() {
                st::gallery_category_unnamed().to_owned()
            } else {
                st::gallery_category(&category.name)
            };
            // Not `RichText::strong()` (D11): no colour it resolves to is
            // correct on both an accent fill and a panel.
            ui.label(egui::RichText::new(heading).small());
            for stamp in &category.stamps {
                let selected = self
                    .custom
                    .as_ref()
                    .is_some_and(|c| c.file == stamp.file && c.page_index == stamp.page_index);
                let response = ui.radio(selected, &stamp.label);
                // Clipped: a row in the scrolled content below the viewport is
                // not on the screen, and a check must not press it there.
                crate::diag::ui_rect_visible(
                    // ui-text-exempt: diagnostic region name, never displayed.
                    &format!("{REGION_CUSTOM_STAMPS}.{index}"),
                    response.rect,
                    ui.clip_rect(),
                );
                index += 1;
                if response.clicked() {
                    picked = Some(stamp.clone());
                    crate::diag::trace(|| {
                        // ui-text-exempt: diagnostic trace, never displayed in the UI
                        format!(
                            "custom-stamp-chosen name={} page={} dynamic={}",
                            stamp.label, stamp.page_index, stamp.dynamic
                        )
                    });
                }
            }
        }
        picked
    }
}
