//! # `insert_image` — putting a picture on the page
//!
//! ## The gap this closes
//!
//! `edit.insert_image` was registered, drawn on Edit ▸ Insert, carried a `P3`
//! mark in `shell::commands::reach`'s `SCAFFOLDED` list — and its recorded
//! reason was, verbatim, **"No recorded reason for the missing arm."** One of
//! only three entries in that list of which that was true.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-objectverbs/insert_image.md`.
//!
//! ## conventions: dialogs
//!
//! Corpus: `ui-conventions/dialogs.md`.
//!
//! - G1 is-an-os-window: **GAP, and it is the operator's report of 2026-08-20** —
//!   *"doesn't pop up in its own movable window. It is locked within the
//!   boundaries of the program's window."* Every dialog here is an
//!   `egui::Window`, which is an in-viewport panel. egui can already do the real
//!   thing through `show_viewport_immediate`; the panel was the path of least
//!   resistance and nothing pushed back.
//! - G2 use-the-os-dialog: the file and save pickers are the system's, and
//!   `pdfcer-print` opens the native printer-properties sheet owned by our
//!   window. The dialogs in this directory are pdfcer's own because they carry
//!   choices only pdfcer has — which is the right reason to draw one, and does
//!   not excuse G1.
//! - G3 owned-by-the-app: the native pickers are; an in-viewport panel cannot be
//!   anything else. This becomes a live question the moment G1 is fixed.
//! - G4 enter-accepts-escape-cancels: **PARTIAL** — Escape closes; Enter is not
//!   wired as the affirmative default and no button is drawn as the default, so
//!   an operator who types into the last field and presses Enter gets nothing.
//! - G5 keyboard-reachable: **GAP** — egui's tab order is positional and nothing
//!   here asserts that focus starts in a sensible field or that a modal traps
//!   it.
//! - G6 remembers-position: **GAP** — anchored `CENTER_CENTER` every time, so a
//!   dialog the operator moved comes back to the middle of the window.
//! - G7 destructive-verbs-named: the unsaved-changes dialog names the file and
//!   labels its buttons with verbs rather than Yes/No.
//! - G8 cancel-is-silent: a cancelled picker is a complete, correct,
//!   uninteresting outcome and is never reported as an error.
//! - G9 nothing-blocks-silently: a native picker blocks the UI thread by design,
//!   which is what a modal file dialog is. Long work behind a pdfcer dialog is
//!   not surfaced. **GAP.**

use std::sync::Arc;

use egui::Ui;
use pdfcer_gui_base::entry;
use pdfcer_gui_base::picture::Picture;
use pdfcer_import::image_author::{ImageFit, NewImage};
use pdfcer_model::page_tree::Rect;

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};

use crate::host::Host;
use crate::placing::PlaceHandoff;
use crate::text::images as t;

/// The region this dialog publishes for its body.
pub const REGION_BODY: &str = "dialog:insert-image"; // ui-text-exempt: trace region name, never displayed
/// The region the width field publishes, so a driven check has a numeric
/// control it can move.
pub const REGION_WIDTH: &str = "insert-image.width"; // ui-text-exempt: trace region name, never displayed
/// The **Place it on the page…** button's region — `OPERATOR_REQUESTS.md` O66.
pub const REGION_PLACE: &str = "insert-image.place"; // ui-text-exempt: trace region name, never displayed
/// The region the Insert button publishes.
pub const REGION_INSERT: &str = "insert-image.insert"; // ui-text-exempt: trace region name, never displayed

/// The smallest box that can be placed, in millimetres.
const MIN_MM: f64 = 1.0;

/// The Insert-image window's live state.
///
/// Existence is the "open" state, as for every dialog.
pub struct InsertImageDialog {
    /// The imported picture or drawing, shared with the `Action` this window
    /// raises so its megabytes are never copied.
    image: Arc<Picture>,
    /// The chosen file's name, for the window's first row.
    ///
    /// The **name**, not the path: the window is about the picture, and a full
    /// path in a narrow row wraps to three lines and buries the size beneath
    /// it.
    name: String,
    /// The page it will go on, frozen at open.
    ///
    /// Frozen for the Insert-pages window's reason, one control smaller: an
    /// operator who opens this window on page 7 and then pages away must not
    /// find the picture landing on page 9. The window says which page, so the
    /// choice is checkable.
    page_index: usize,
    /// The page's own extent in points, for the on-the-sheet check.
    page_size_pt: (f64, f64),
    /// The box, in millimetres from the page's bottom-left.
    /// The operator's offer to point at the page instead of typing —
    /// `OPERATOR_REQUESTS.md` O66. See [`crate::placing`]; it holds
    /// one boolean and derives everything else.
    place: PlaceHandoff,
    x_mm: f64,
    /// See [`Self::x_mm`].
    y_mm: f64,
    /// See [`Self::x_mm`].
    width_mm: f64,
    /// See [`Self::x_mm`].
    height_mm: f64,
    /// What happens when the box's shape differs from the picture's.
    fit: ImageFit,
    /// Set by Insert, consumed after the window's closure returns.
    ///
    /// The same one-statement deferral every dialog here uses: `add_image`
    /// writes an XObject and patches the page, which is a document edit, and
    /// the action funnel's invariant is that no code path runs from a widget to
    /// a document.
    insert_requested: bool,
    /// Set by Cancel, consumed by [`Self::show`].
    close_requested: bool,
    /// What this window asks of the application.
    host: Host,
}

impl InsertImageDialog {
    /// Open the window for an already-imported picture.
    #[must_use]
    pub fn open(image: Arc<Picture>, name: String, doc: &OpenDoc, host: Host) -> Self {
        let page_index = doc.view.page_index;
        let (pw, ph) = doc.pages.get(page_index).map_or((0.0, 0.0), |page| {
            let (w, h) = pdfcer_gui_base::viewer::page_extent_pts(page);
            (f64::from(w), f64::from(h))
        });
        let (nw, nh) = image.natural_size_pt();
        // Fit inside the sheet with a small margin, preserving shape. `min` of
        // the two axis ratios and never above 1.0: a picture smaller than the
        // page keeps its natural size exactly.
        let usable = 0.9;
        let scale = if nw > 0.0 && nh > 0.0 && pw > 0.0 && ph > 0.0 {
            ((pw * usable / nw).min(ph * usable / nh)).min(1.0)
        } else {
            1.0
        };
        let (w, h) = (nw * scale, nh * scale);
        Self {
            image,
            name,
            page_index,
            page_size_pt: (pw, ph),
            place: PlaceHandoff::default(),
            x_mm: pdfcer_gui_base::units::mm_from_points(((pw - w) / 2.0).max(0.0)),
            y_mm: pdfcer_gui_base::units::mm_from_points(((ph - h) / 2.0).max(0.0)),
            width_mm: pdfcer_gui_base::units::mm_from_points(w).max(MIN_MM),
            height_mm: pdfcer_gui_base::units::mm_from_points(h).max(MIN_MM),
            fit: ImageFit::Contain,
            insert_requested: false,
            close_requested: false,
            host,
        }
    }

    /// Draw it. Returns `false` when it should close.
    pub fn show(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
        // **Step aside while the operator points** — `OPERATOR_REQUESTS.md`
        // O66. The FIRST line, before the window is built, so nothing of this
        // dialog exists on a frame where a placement is pending for it.
        //
        // It returns `true` — *still open* — while drawing nothing. The
        // dialog is not closed: its typed numbers, its chosen fit and its
        // position are all exactly where they were, and they come back with it.
        // That is the difference between stepping aside and being dismissed,
        // and it is why his numbers survive the trip.
        //
        // The answer is DERIVED from `canvas::placing`'s pending record, so
        // whatever clears that record brings this window back — Escape, a mode
        // change, another tool, the document closing. There is no flag here to
        // forget to clear, which is the bug the Set-scale round trip has.
        if (self.host.image_placement_pending)(ctx) {
            return true;
        }
        let (frame, ()) = pdfcer_gui_base::dialoghost::Host::new(
            "insert-image", // ui-text-exempt: a viewport key, never displayed.
            t::window_title(),
            egui::vec2(480.0, 620.0),
            egui::vec2(380.0, 320.0),
        )
        .show(ctx, |ui| {
            pdfcer_gui_base::diag::ui_rect(REGION_BODY, ui.max_rect());
            self.body(ui);
        });
        let open = !frame.closed;

        if std::mem::take(&mut self.insert_requested) {
            let rect = self.rect_pt();
            // The PREVIEWED resolution is traced, and it is here for a driven
            // check rather than for a human reading a log.
            //
            // `add_image`'s own disclosure carries the same number, from the
            // same producer, and a harness comparing the two proves this window
            // is still ASKING the engine rather than computing its own. The
            // engine held up its half by deleting its copy of the formula so
            // there is one derivation left; the shell can only hold up its half
            // by making the equality observable.
            //
            // The failure it catches is specific and quiet: a re-derivation
            // here would be low by exactly the letterbox ratio under `Contain`,
            // which is the default, and both numbers would look perfectly
            // reasonable.
            let dpi = self.spec(rect).map_or_else(
                || "none".to_owned(),
                |s| format!("{:.0}", s.effective_dpi().0),
            );
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "insert-image-requested kind={} page={} llx={:.2} lly={:.2} urx={:.2} ury={:.2} fit={:?} dpi={dpi}",
                    self.image.kind(),
                    self.page_index,
                    rect.llx,
                    rect.lly,
                    rect.urx,
                    rect.ury,
                    self.fit
                )
            });
            actions.push(Action::InsertImage {
                page: self.page_index,
                rect,
                fit: self.fit,
                image: Arc::clone(&self.image),
            });
            return false;
        }
        open && !std::mem::take(&mut self.close_requested)
    }

    /// The box, in PDF points, as the engine wants it.
    pub fn take_place_request(&mut self) -> bool {
        self.place.take_request()
    }

    /// **Write a placed rectangle back into the four millimetre fields** — O66.
    pub fn place(&mut self, rect: Rect) {
        self.x_mm = pdfcer_gui_base::units::mm_from_points(rect.llx);
        self.y_mm = pdfcer_gui_base::units::mm_from_points(rect.lly);
        let (w, h) = (rect.urx - rect.llx, rect.ury - rect.lly);
        if w > 0.0 && h > 0.0 {
            self.width_mm = pdfcer_gui_base::units::mm_from_points(w).max(MIN_MM);
            self.height_mm = pdfcer_gui_base::units::mm_from_points(h).max(MIN_MM);
        }
    }

    fn rect_pt(&self) -> Rect {
        rect_pt(self.x_mm, self.y_mm, self.width_mm, self.height_mm)
    }

    /// A raster's placement spec, built the one way; `None` for a drawing,
    /// which has no fit or resolution.
    fn spec<'a>(&'a self, rect: Rect) -> Option<NewImage<'a>> {
        let spec = NewImage::new(self.page_index, rect, self.image.raster()?);
        Some(match self.fit {
            ImageFit::Stretch => spec.stretching(),
            // `Contain` is the constructor's default; the wildcard is forced
            // by `#[non_exhaustive]` and lands a new mode on the side that
            // never distorts.
            _ => spec,
        })
    }

    /// Whether the current box can be placed, and what is wrong if not.
    fn refusal(&self) -> Option<&'static str> {
        refusal(
            self.x_mm,
            self.y_mm,
            self.width_mm,
            self.height_mm,
            self.page_size_pt,
        )
    }

    /// The whole window body.
    fn body(&mut self, ui: &mut Ui) {
        ui.label(t::intro());
        ui.add_space(8.0);

        // --- what the picture is -----------------------------------------
        self.source_rows(ui);
        ui.add_space(8.0);

        self.placement_rows(ui);

        // --- how it fits ---------------------------------------------------
        if self.image.raster().is_none() {
            ui.weak(t::drawing_fills_the_box());
            ui.add_space(8.0);
            self.commit_row(ui);
            return;
        }
        ui.label(t::fit_heading());
        for option in [ImageFit::Contain, ImageFit::Stretch] {
            ui.radio_value(&mut self.fit, option, t::fit_name(option));
        }
        ui.weak(t::fit_hint(self.fit));
        let Some(spec) = self.spec(self.rect_pt()) else {
            return;
        };

        // The landing, from the ENGINE's own arithmetic. Shown only when it
        // differs from the box, which under `Stretch` is never.
        let placed = spec.placed_rect();
        let asked = self.rect_pt();
        let differs = (placed.urx - placed.llx - (asked.urx - asked.llx)).abs() > 0.5
            || (placed.ury - placed.lly - (asked.ury - asked.lly)).abs() > 0.5;
        if differs {
            ui.weak(t::placed_note(
                pdfcer_gui_base::units::mm_from_points(placed.urx - placed.llx),
                pdfcer_gui_base::units::mm_from_points(placed.ury - placed.lly),
            ));
        }
        // The resolution, previewed — the number that decides whether the
        // sheet plots, shown beside the spinners that set it rather than after
        // the commit that fixes it.
        //
        // From `effective_dpi()` and `below_screen_resolution()`, which are the
        // SAME calls `add_image` makes to build its own disclosure. Nothing
        // here computes a resolution: the naive four-liner would have measured
        // `rect` rather than the placed rectangle and reported a figure low by
        // exactly the letterbox ratio under `Contain`.
        //
        // Not `weak` when it is soft. This is the one line in the window that
        // changes what an operator should do, and a quiet grey sentence is the
        // one they skip.
        let dpi = t::dpi_preview(spec.effective_dpi(), spec.below_screen_resolution());
        if spec.below_screen_resolution() {
            ui.label(dpi);
        } else {
            ui.weak(dpi);
        }
        ui.add_space(8.0);

        self.commit_row(ui);
    }

    /// Where the picture goes: the page, the four millimetre fields, and
    /// the offer to point at the page instead.
    fn placement_rows(&mut self, ui: &mut Ui) {
        // --- where it goes ------------------------------------------------
        // No `.strong()` — R84 / DEFECTS.md D11.
        ui.label(t::placement_heading());
        ui.label(t::placement_page(self.page_index.saturating_add(1)));
        ui.weak(t::placement_page_hint());
        ui.add_space(4.0);

        let max_mm = {
            let (pw, ph) = self.page_size_pt;
            pdfcer_gui_base::units::mm_from_points(pw.max(ph)).max(MIN_MM)
        };
        ui.horizontal(|ui| {
            ui.label(t::placement_x());
            spinner(ui, &mut self.x_mm, -max_mm..=max_mm);
            ui.label(t::placement_y());
            spinner(ui, &mut self.y_mm, -max_mm..=max_mm);
        });
        ui.horizontal(|ui| {
            ui.label(t::placement_width());
            let response = spinner(ui, &mut self.width_mm, MIN_MM..=max_mm);
            pdfcer_gui_base::diag::ui_rect(REGION_WIDTH, response.rect);
            ui.label(t::placement_height());
            spinner(ui, &mut self.height_mm, MIN_MM..=max_mm);
        });
        ui.add_space(6.0);
        // **The second route to the same four numbers** —
        // `OPERATOR_REQUESTS.md` O66: *"anything we are inserting like this
        // should have an option in its dialogue box to place it with the mouse
        // instead of by positional co-ordinates."*
        //
        // Beside the spinners rather than beneath the whole form, because it is
        // an alternative to THEM specifically — not to the fit, not to the
        // picture, not to Insert. An operator reading the four fields and
        // wondering how to know what to type finds the answer on the next line.
        //
        // Neither route is the real one. This fills the fields in and the
        // operator can correct them afterwards, which the note under the button
        // says out loud.
        self.place.button(ui, REGION_PLACE);
        ui.add_space(8.0);
    }

    /// The source file's name, then what the picture or drawing is and its
    /// own size on paper.
    fn source_rows(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(t::source_label());
            ui.label(&self.name);
        });
        let (nw, nh) = self.image.natural_size_pt();
        let (w_mm, h_mm) = (
            pdfcer_gui_base::units::mm_from_points(nw),
            pdfcer_gui_base::units::mm_from_points(nh),
        );
        let Some(raster) = self.image.raster() else {
            ui.horizontal(|ui| {
                ui.label(t::source_size_label());
                ui.label(t::drawing_source(self.image.kind()));
            });
            ui.weak(t::drawing_natural_size(w_mm, h_mm));
            if let Some(notes) = self.image.drawing_notes() {
                ui.label(t::drawing_not_exact(&notes));
            }
            return;
        };
        let (px_w, px_h) = raster.display_size_px();
        ui.horizontal(|ui| {
            ui.label(t::source_size_label());
            ui.label(t::source_size(raster.format, px_w, px_h));
        });
        ui.weak(t::natural_size(w_mm, h_mm, raster.dpi));
    }

    /// The Insert and Cancel row; Insert is absent while the box cannot be
    /// placed, with the reason in its place.
    fn commit_row(&mut self, ui: &mut Ui) {
        ui.separator();
        ui.horizontal(|ui| {
            match self.refusal() {
                // The commit control is ABSENT while the box cannot be placed,
                // not greyed — the standing rule, and the same choice the
                // Insert-from-file dialog makes for an unparseable range. The
                // sentence beside it says what to change.
                Some(reason) => {
                    ui.colored_label(ui.visuals().error_fg_color, reason);
                }
                None => {
                    let response = ui.button(t::insert_button());
                    pdfcer_gui_base::diag::ui_rect(REGION_INSERT, response.rect);
                    if response.clicked() {
                        self.insert_requested = true;
                    }
                }
            }
            if ui.button(t::cancel_button()).clicked() {
                self.close_requested = true;
            }
        });
    }
}

/// The box, in PDF points, from millimetres.
#[must_use]
fn rect_pt(x_mm: f64, y_mm: f64, width_mm: f64, height_mm: f64) -> Rect {
    Rect {
        llx: pdfcer_gui_base::units::points_from_mm(x_mm),
        lly: pdfcer_gui_base::units::points_from_mm(y_mm),
        urx: pdfcer_gui_base::units::points_from_mm(x_mm + width_mm),
        ury: pdfcer_gui_base::units::points_from_mm(y_mm + height_mm),
    }
}

/// Whether a box can be placed on a sheet of `page_size_pt`, and what is wrong
/// if not.
#[must_use]
fn refusal(
    x_mm: f64,
    y_mm: f64,
    width_mm: f64,
    height_mm: f64,
    page_size_pt: (f64, f64),
) -> Option<&'static str> {
    if width_mm < MIN_MM || height_mm < MIN_MM {
        return Some(t::no_area());
    }
    let rect = rect_pt(x_mm, y_mm, width_mm, height_mm);
    let (pw, ph) = page_size_pt;
    if rect.urx <= 0.0 || rect.ury <= 0.0 || rect.llx >= pw || rect.lly >= ph {
        return Some(t::off_the_page());
    }
    None
}

/// A millimetre spinner: shows `mm`, reads a typed unit or arithmetic.
fn spinner(ui: &mut Ui, value: &mut f64, range: std::ops::RangeInclusive<f64>) -> egui::Response {
    let (widget, refusal) = entry::drag_value(
        ui,
        value,
        entry::Kind::Length(entry::LengthUnit::Of(pdfcer_dimension::Unit::Millimeter)),
    );
    refusal.show(ui.add(widget.speed(0.1).range(range)))
}

/// Open the window for `status`, or decline.
#[must_use]
pub fn open_for(
    status: &Status,
    image: Arc<Picture>,
    name: String,
    host: Host,
) -> Option<InsertImageDialog> {
    match status {
        Status::Open(doc) if !doc.pages.is_empty() => {
            Some(InsertImageDialog::open(image, name, doc, host))
        }
        _ => None,
    }
}

#[cfg(test)]
#[allow(
    clippy::float_cmp,
    reason = "exact conversion is the property under test"
)] // ui-text-exempt: lint justification, never displayed
mod tests {
    use super::*;

    /// The millimetre conversion is the definition, not a rounded copy.
    #[test]
    fn a_millimetre_is_the_definition() {
        // A4's width, to the precision a placement needs.
        assert!((pdfcer_gui_base::units::points_from_mm(210.0) - 595.2755905511812).abs() < 1e-9);
        // And back, because this dialogue round-trips: the operator drags in
        // points and types in millimetres, in the same session, on one box.
        assert!((pdfcer_gui_base::units::mm_from_points(595.2755905511812) - 210.0).abs() < 1e-9);
    }

    /// A4 in points, the sheet every case below is measured against.
    const A4: (f64, f64) = (595.276, 841.89);

    /// A box wholly off the sheet is refused; one that overhangs is not.
    #[test]
    fn off_the_sheet_is_refused_and_an_overhang_is_not() {
        assert!(refusal(50.0, 50.0, 40.0, 20.0, A4).is_none(), "ordinary");
        assert!(
            refusal(-20.0, 50.0, 40.0, 20.0, A4).is_none(),
            "an overhang past the left edge is a deliberate bleed, not an error"
        );
        assert!(
            refusal(500.0, 50.0, 40.0, 20.0, A4).is_some(),
            "wholly right of an A4 sheet"
        );
        assert!(
            refusal(50.0, -400.0, 40.0, 20.0, A4).is_some(),
            "wholly below the sheet"
        );
    }

    /// A box with no area is refused with its OWN sentence.
    #[test]
    fn a_sizeless_box_gets_its_own_refusal() {
        let none = refusal(50.0, 50.0, 0.0, 20.0, A4);
        assert_eq!(none, Some(t::no_area()));
        assert_ne!(none, Some(t::off_the_page()));
    }
}
