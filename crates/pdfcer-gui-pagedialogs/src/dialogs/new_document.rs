//! # `dialogs::new_document` — the other half of New
//!
//! `RIBBON_IA.md` §5.1's File band specifies one row as
//! **`New (blank / from template)`**, and only the blank half shipped:
//! `file.new` makes an A4 page with no question asked, which is what Acrobat
//! and a drawing program both do. This is the other half — `file.new_from_template`,
//! the command that asks what kind — and a drawing program's split is the shape being
//! followed: `Ctrl+N` makes a document, `Ctrl+Alt+N` chooses what kind.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/dialogs/new_document.md`.

use crate::dialogs::page_size::mm_box;
use egui::Ui;

use crate::text::new_document as t;
use pdfcer_gui_base::appaction::Action;

/// The dialog body's published region, for `ui-verify`.
const REGION_BODY: &str = "new-document.body";

/// The size combo, closed.
const REGION_SIZE: &str = "new-document.size";

/// The Create button.
const REGION_CREATE: &str = "new-document.create";

/// One region per entry in the OPEN size list, indexed from zero in
/// `pdfcer_model::paper::PaperSize::ALL` order, with `Custom…` last.
const REGION_SIZE_ITEM_PREFIX: &str = "new-document.size.item.";

/// The Portrait radio.
const REGION_PORTRAIT: &str = "new-document.portrait";

/// The Landscape radio. See [`REGION_PORTRAIT`].
const REGION_LANDSCAPE: &str = "new-document.landscape";

/// The smallest custom sheet this dialog will make, in millimetres.
const MIN_CUSTOM_MM: i64 = 2;

/// The largest custom sheet this dialog will make, in millimetres.
const MAX_CUSTOM_MM: i64 = 5080;

/// Which sheet the operator has picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    /// One of `pdfcer_model::paper::PaperSize::ALL`.
    Standard(pdfcer_model::paper::PaperSize),
    /// The two millimetre fields.
    Custom,
}

/// The New-document dialog's state.
pub struct NewDocumentDialog {
    /// Which sheet.
    choice: Choice,
    /// Which way up. Applied to a standard size by transposing it, and to a
    /// custom size by transposing the two fields — one rule, so the summary
    /// line cannot disagree with the document.
    landscape: bool,
    /// The custom width in millimetres, live even while a standard size is
    /// selected so that switching away and back does not lose it. Same
    /// reasoning as the print dialog's `range_text`.
    custom_w_mm: i64,
    /// The custom height in millimetres.
    custom_h_mm: i64,
    /// Set by Create, consumed after the window closure returns.
    ///
    /// Deferred by one statement for the same reason the print dialog's commit
    /// is: the action replaces the open document, which drops the render
    /// worker's texture and rebuilds every panel, and doing that inside
    /// `Window::show`'s closure runs it while egui is part-way through laying
    /// this window out.
    create_requested: bool,
    /// Set by Cancel, consumed by [`Self::show`].
    close_requested: bool,
}

impl NewDocumentDialog {
    /// Open the dialog, on A4 portrait.
    #[must_use]
    pub fn open() -> Self {
        Self {
            choice: Choice::Standard(pdfcer_model::paper::PaperSize::A4),
            landscape: false,
            // A4 in millimetres, so the custom fields open on a size rather
            // than on zeros. Zeros would render the refusal line the instant
            // an operator picked Custom, which reads as the dialog objecting
            // to a choice they have not finished making.
            custom_w_mm: 210,
            custom_h_mm: 297,
            create_requested: false,
            close_requested: false,
        }
    }

    /// Draw it. Returns `false` when it should close.
    pub fn show(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
        let (frame, ()) = pdfcer_gui_base::dialoghost::Host::new(
            "new-document", // ui-text-exempt: a viewport key, never displayed.
            t::window_title(),
            egui::vec2(460.0, 520.0),
            egui::vec2(380.0, 300.0),
        )
        .show(ctx, |ui| {
            crate::diag::ui_rect(REGION_BODY, ui.max_rect());
            self.body(ui);
        });
        let open = !frame.closed;

        if std::mem::take(&mut self.create_requested) {
            let (width_pt, height_pt) = self.sheet_pt();
            crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "new-document-create choice={:?} landscape={} w_pt={width_pt:.2} \
                     h_pt={height_pt:.2}",
                    self.choice, self.landscape,
                )
            });
            actions.push(Action::NewSized {
                width_pt,
                height_pt,
            });
            return false;
        }
        open && !std::mem::take(&mut self.close_requested)
    }

    /// The sheet this dialog currently describes, in points, **after**
    /// orientation.
    fn sheet_pt(&self) -> (f64, f64) {
        let orientation = if self.landscape {
            pdfcer_model::paper::Orientation::Landscape
        } else {
            pdfcer_model::paper::Orientation::Portrait
        };
        match self.choice {
            Choice::Standard(size) => {
                let rect = size.rect_with(orientation);
                (rect.width(), rect.height())
            }
            Choice::Custom => {
                let (w, h) = if self.landscape {
                    (self.custom_h_mm, self.custom_w_mm)
                } else {
                    (self.custom_w_mm, self.custom_h_mm)
                };
                #[allow(
                    clippy::cast_precision_loss,
                    reason = "a millimetre count bounded by MAX_CUSTOM_MM is exact in f64" // ui-text-exempt: lint justification, never displayed
                )]
                (
                    crate::units::points_from_mm(w as f64),
                    crate::units::points_from_mm(h as f64),
                )
            }
        }
    }

    /// Whether the current choice can be made.
    const fn is_valid(&self) -> bool {
        match self.choice {
            Choice::Standard(_) => true,
            Choice::Custom => {
                self.custom_w_mm >= MIN_CUSTOM_MM
                    && self.custom_w_mm <= MAX_CUSTOM_MM
                    && self.custom_h_mm >= MIN_CUSTOM_MM
                    && self.custom_h_mm <= MAX_CUSTOM_MM
            }
        }
    }

    /// The controls, the summary and the two buttons.
    fn body(&mut self, ui: &mut Ui) {
        ui.label(t::intro());
        ui.add_space(8.0);
        self.size_combo(ui);
        ui.add_space(8.0);
        self.orientation(ui);
        self.custom_fields(ui);
        ui.add_space(8.0);
        self.summary(ui);
        ui.separator();
        self.buttons(ui);
    }

    /// The paper-size picker, in the engine's order, then Custom.
    fn size_combo(&mut self, ui: &mut Ui) {
        ui.label(t::size_heading());
        let selected_text = match self.choice {
            Choice::Standard(size) => t::size_entry(&t::size_name(size), size.size_pt()),
            Choice::Custom => t::size_custom().to_owned(),
        };
        let combo = egui::ComboBox::from_id_salt("new-document-size")
            .selected_text(selected_text)
            .show_ui(ui, |ui| {
                // The engine's own order: the A series largest-first, then the
                // US sizes, then ANSI. Largest-first is deliberate on their
                // side and right on ours — this operator's sheets are A1 and
                // A3, and burying them under A4 would make the common case the
                // hard one. Reusing `PaperSize::ALL` rather than listing the
                // sizes here also means a size the engine adds appears without
                // a shell change, which is what `size_name`'s wildcard is for.
                for (index, size) in pdfcer_model::paper::PaperSize::ALL.iter().enumerate() {
                    let entry = ui.selectable_value(
                        &mut self.choice,
                        Choice::Standard(*size),
                        t::size_entry(&t::size_name(*size), size.size_pt()),
                    );
                    crate::diag::ui_rect(&format!("{REGION_SIZE_ITEM_PREFIX}{index}"), entry.rect);
                }
                let custom =
                    ui.selectable_value(&mut self.choice, Choice::Custom, t::size_custom());
                crate::diag::ui_rect(
                    &format!(
                        "{REGION_SIZE_ITEM_PREFIX}{}",
                        pdfcer_model::paper::PaperSize::ALL.len()
                    ),
                    custom.rect,
                );
            });
        crate::diag::ui_rect(REGION_SIZE, combo.response.rect);
    }

    /// Portrait or landscape.
    fn orientation(&mut self, ui: &mut Ui) {
        ui.label(t::orientation_heading());
        // A pair of radios rather than a doubled 32-entry list, which is
        // `pdfcer_model::paper`'s own argument for keeping `Orientation` a
        // separate type: *"orientation is orthogonal to size, every size
        // supports both, and a front end almost always wants the two as
        // separate controls."*
        let portrait = ui.radio(!self.landscape, t::orientation_portrait());
        crate::diag::ui_rect(REGION_PORTRAIT, portrait.rect);
        if portrait.clicked() {
            self.landscape = false;
        }
        let landscape = ui.radio(self.landscape, t::orientation_landscape());
        crate::diag::ui_rect(REGION_LANDSCAPE, landscape.rect);
        if landscape.clicked() {
            self.landscape = true;
        }
    }

    /// The two millimetre fields.
    fn custom_fields(&mut self, ui: &mut Ui) {
        // The two millimetre fields, present ONLY on Custom.
        //
        // Absent rather than greyed: R9's own distinction. Greying is for
        // *temporarily* unavailable, and these fields are not unavailable when
        // A4 is selected — they are irrelevant, which is a different thing and
        // is expressed by their not being there.
        if self.choice == Choice::Custom {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(t::custom_width());
                let (widget, refusal) = mm_box(ui, &mut self.custom_w_mm);
                refusal.show(ui.add(widget.range(0..=MAX_CUSTOM_MM)));
            });
            ui.horizontal(|ui| {
                ui.label(t::custom_height());
                let (widget, refusal) = mm_box(ui, &mut self.custom_h_mm);
                refusal.show(ui.add(widget.range(0..=MAX_CUSTOM_MM)));
            });
        }
    }

    /// The sheet that will land, or why none will.
    fn summary(&self, ui: &mut Ui) {
        // The summary reports the sheet that will land, or says why none
        // will. One line, two states, never both — an operator whose numbers
        // are out of range does not also need to be told what 0 × 0 mm would
        // be in points.
        if self.is_valid() {
            let (w, h) = self.sheet_pt();
            ui.label(egui::RichText::new(t::sheet_summary(w, h)).small().weak());
        } else {
            ui.label(
                egui::RichText::new(t::custom_refused(MIN_CUSTOM_MM, MAX_CUSTOM_MM))
                    .small()
                    .color(ui.visuals().error_fg_color),
            );
        }
    }

    /// Cancel, and Create while the size is in range.
    fn buttons(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button(t::cancel()).clicked() {
                self.close_requested = true;
            }
            // ABSENT, not greyed, when the size is out of range — and this is
            // the one place in this dialog where that rule is arguable, so the
            // argument is written down.
            //
            // R9 reserves greying for *temporarily* unavailable, and this IS
            // temporary: two keystrokes make it act. The case for greying is
            // therefore real. What decides it the other way is that the
            // refusal line is already on screen, immediately above, naming both
            // limits — so a greyed button would be a second, quieter statement
            // of a fact already made loudly, which is the print dialog's
            // reasoning for its own absent commit button.
            //
            // The button reappearing as the number crosses the bound is also a
            // clearer signal than a button changing shade, because it is
            // visible from the field the operator's eye is already on.
            if self.is_valid() {
                let create = ui.button(t::create());
                crate::diag::ui_rect(REGION_CREATE, create.rect);
                if create.on_hover_text(t::create_tooltip()).clicked() {
                    self.create_requested = true;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Landscape transposes, and it transposes both kinds of sheet.
    #[test]
    fn landscape_transposes_a_standard_size_and_a_custom_one() {
        let mut dialog = NewDocumentDialog::open();
        dialog.choice = Choice::Standard(pdfcer_model::paper::PaperSize::A1);
        let portrait = dialog.sheet_pt();
        dialog.landscape = true;
        let landscape = dialog.sheet_pt();
        assert!(
            portrait.0 < portrait.1,
            "A1 portrait must be taller than wide: {portrait:?}"
        );
        assert!(
            (portrait.0 - landscape.1).abs() < 0.01 && (portrait.1 - landscape.0).abs() < 0.01,
            "landscape A1 must be portrait A1 transposed: {portrait:?} vs {landscape:?}"
        );

        dialog.choice = Choice::Custom;
        dialog.custom_w_mm = 300;
        dialog.custom_h_mm = 500;
        dialog.landscape = false;
        let portrait = dialog.sheet_pt();
        dialog.landscape = true;
        let landscape = dialog.sheet_pt();
        assert!(
            (portrait.0 - landscape.1).abs() < 0.01 && (portrait.1 - landscape.0).abs() < 0.01,
            "a custom sheet must turn the same way a standard one does: {portrait:?} vs {landscape:?}"
        );
    }

    /// A standard size comes from the ENGINE's table, to the last decimal.
    #[test]
    fn a_standard_sheet_is_the_engines_own_number() {
        let mut dialog = NewDocumentDialog::open();
        dialog.choice = Choice::Standard(pdfcer_model::paper::PaperSize::A1);
        let (w, h) = dialog.sheet_pt();
        let expected = pdfcer_model::paper::PaperSize::A1.size_pt();
        assert!(
            (w - expected.0).abs() < f64::EPSILON && (h - expected.1).abs() < f64::EPSILON,
            "A1 must be exactly the engine's {expected:?}, not {:?}",
            (w, h)
        );
    }

    /// The bounds are checked on the millimetres the operator typed.
    #[test]
    fn an_out_of_range_custom_size_is_refused_in_both_directions() {
        let mut dialog = NewDocumentDialog::open();
        dialog.choice = Choice::Custom;

        dialog.custom_w_mm = 0;
        dialog.custom_h_mm = 297;
        assert!(!dialog.is_valid(), "a zero-width sheet must be refused");

        dialog.custom_w_mm = 210;
        dialog.custom_h_mm = MAX_CUSTOM_MM + 1;
        assert!(
            !dialog.is_valid(),
            "a sheet past the ceiling must be refused"
        );

        dialog.custom_h_mm = MAX_CUSTOM_MM;
        assert!(dialog.is_valid(), "the ceiling itself must be allowed");

        dialog.custom_w_mm = MIN_CUSTOM_MM;
        dialog.custom_h_mm = MIN_CUSTOM_MM;
        assert!(dialog.is_valid(), "the floor itself must be allowed");
    }

    /// The dialog opens on exactly what `file.new` makes.
    #[test]
    fn it_opens_on_the_size_the_plain_new_command_makes() {
        let dialog = NewDocumentDialog::open();
        let (w, h) = dialog.sheet_pt();
        let (doc, pages) = pdfcer_gui_base::blank::document().expect("the template parses");
        drop(doc);
        let media = pages[0].media_box;
        assert!(
            (w - (media.urx - media.llx)).abs() < 0.1 && (h - (media.ury - media.lly)).abs() < 0.1,
            "this dialog opens on {:?} while `file.new` makes {} x {}",
            (w, h),
            media.urx - media.llx,
            media.ury - media.lly,
        );
    }
}
