//! # `dialogs::page_size` — **changing the paper an open drawing sits on**
//!
//! `pages.resize`, the Pages tab's Transform band. The window that answers *"my
//! sheets are A1 and I want them A3"* — and, before it does anything, tells the
//! operator which of two very different things he is about to get.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-pagedialogs/dialogs/page_size.md`.

use egui::Ui;
use pdfcer_gui_base::entry;
use pdfcer_pageops::ScaleMode;

use crate::actions::pagesize::{SheetSurvey, survey};
use crate::text::page_size as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::subactions::PageAction;

mod shared_scale;

/// The dialog body's published region, for `ui-verify`.
const REGION_BODY: &str = "page-size.body";

/// The size combo, closed.
const REGION_SIZE: &str = "page-size.size";

/// One region per entry in the OPEN size list, indexed from zero in
/// `pdfcer_model::paper::PaperSize::ALL` order, with `Custom…` last.
const REGION_SIZE_ITEM_PREFIX: &str = "page-size.size.item.";

/// The Portrait radio.
const REGION_PORTRAIT: &str = "page-size.portrait";

/// The Landscape radio. See [`REGION_PORTRAIT`].
const REGION_LANDSCAPE: &str = "page-size.landscape";

/// The commit button.
const REGION_APPLY: &str = "page-size.apply";

/// The line that says what happens to the drawing — the one control in this
/// window whose *content* is the product.
const REGION_OUTCOME: &str = "page-size.outcome";

/// The scale diagram.
const REGION_DIAGRAM: &str = "page-size.diagram";

/// The three "what happens to the drawing" radios.
const REGION_DRAWING_STAYS: &str = "page-size.drawing.stays";
const REGION_DRAWING_FIT: &str = "page-size.drawing.fit";
const REGION_DRAWING_FILL: &str = "page-size.drawing.fill";

/// The smallest custom sheet this window will make, in millimetres.
const MIN_CUSTOM_MM: i64 = 2;

/// The largest custom sheet this window will make, in millimetres.
const MAX_CUSTOM_MM: i64 = 5080;

/// How many sheets the `page-size-document` census lists before truncating.
const DOCUMENT_SURVEY_CAP: usize = 128;

/// The diagram's height, in points. Wide enough to read an A1-versus-A4
/// proportion at a glance and short enough not to push the outcome line below
/// the fold in the window's opening size.
const DIAGRAM_HEIGHT: f32 = 110.0;

/// Which sheet the operator has picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    /// One of `pdfcer_model::paper::PaperSize::ALL`.
    Standard(pdfcer_model::paper::PaperSize),
    /// The two millimetre fields.
    Custom,
}

/// The sheet-size window's state.
pub struct PageSizeDialog {
    /// What the picked sheets are and what is drawn on them, read **once**
    /// when the window opened.
    ///
    /// # Why a snapshot rather than a live read
    ///
    /// Two reasons, and the second is the load-bearing one. It is cheap —
    /// nothing is re-walked per frame while the operator scrolls a size list.
    /// And it is *honest about what it measured*: the numbers on screen were
    /// taken from a state the operator can see, so an undo behind this window
    /// cannot silently change the measurement under a sentence he has already
    /// read. The window is document-scoped, so closing the document closes it;
    /// an edit that changes the sheets while it is open is the residual, and it
    /// is named rather than papered over.
    survey: SheetSurvey,
    /// Which sheet.
    choice: Choice,
    /// Which way up.
    landscape: bool,
    /// The custom width in millimetres, live even while a standard size is
    /// selected so that switching away and back does not lose it.
    custom_w_mm: i64,
    /// The custom height in millimetres.
    custom_h_mm: i64,
    /// What happens to the drawing: `None` leaves it where it is and changes
    /// only the media box; `Some` scales it onto the new sheet.
    scale: Option<ScaleMode>,
    /// The shared-measurement-scale question a scale may owe; read live,
    /// unlike `survey`, because its answer depends on the sheet being chosen.
    shared: shared_scale::SharedScale,
    /// Set by the commit button, consumed after the window closure returns.
    ///
    /// Deferred by one statement for the reason every other committing dialog
    /// defers: the action rewrites the document, drops the render worker's
    /// texture and rebuilds every panel, and doing that inside `Window::show`'s
    /// closure runs it while egui is part-way through laying this window out.
    apply_requested: bool,
    /// Set by Cancel, consumed by [`Self::show`].
    close_requested: bool,
}

impl PageSizeDialog {
    /// Open the window over `pages`, the operand sheets.
    #[must_use]
    pub fn open(doc: &OpenDoc, pages: &[usize]) -> Option<Self> {
        let survey = survey(doc, pages);
        let current = survey.uniform();

        let (choice, landscape) = opening_choice(current.as_ref());

        // The millimetre fields open on the sheets' own size when there is one
        // to open on, so Custom is a correction rather than a blank form. A4's
        // millimetres otherwise, for `new_document`'s reason: zeros would draw
        // the refusal line the instant Custom was picked, which reads as the
        // window objecting to a choice nobody has finished making.
        // Rounded through the one table, half away from zero. This is a
        // pt -> mm round trip whose other half is `size_pt` below; when the two
        // halves spelled the constant differently, reopening this window on a
        // sheet it had just made could seed a millimetre that was not the one
        // typed.
        let (custom_w_mm, custom_h_mm) = current.map_or((210, 297), |rect| {
            (
                crate::units::whole_mm_from_points(rect.width()),
                crate::units::whole_mm_from_points(rect.height()),
            )
        });

        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-size-opened sheets={} distinct={} unread={} drawn={} \
                 open_choice={choice:?} landscape={landscape} extent={}",
                survey.pages.len(),
                survey.distinct_sizes(),
                survey.unread,
                u8::from(survey.drawn.is_some()),
                survey.drawn.map_or_else(
                    || "none".to_owned(), // ui-text-exempt: trace value, never displayed
                    |r| format!("{:.2},{:.2},{:.2},{:.2}", r.llx, r.lly, r.urx, r.ury)
                ),
            )
        });

        trace_document(doc);

        (!survey.pages.is_empty()).then_some(Self {
            survey,
            choice,
            landscape,
            custom_w_mm,
            custom_h_mm,
            scale: None,
            shared: shared_scale::SharedScale::default(),
            apply_requested: false,
            close_requested: false,
        })
    }

    /// Draw it. Returns `false` when it should close.
    pub fn show(&mut self, ctx: &egui::Context, doc: &OpenDoc, actions: &mut Vec<Action>) -> bool {
        if let Some(mode) = self.scale
            && self.is_valid()
        {
            let (w, h) = self.sheet_pt();
            let request = self.survey.scale_request(w, h, mode);
            self.shared.refresh(doc, &self.survey.pages, &request);
        }
        let (frame, ()) = pdfcer_gui_base::dialoghost::Host::new(
            "page-size", // ui-text-exempt: a viewport key, never displayed.
            t::window_title(),
            egui::vec2(520.0, 620.0),
            egui::vec2(400.0, 360.0),
        )
        .show(ctx, |ui| {
            crate::diag::ui_rect(REGION_BODY, ui.max_rect());
            self.body(ui);
        });
        let open = !frame.closed;

        if std::mem::take(&mut self.apply_requested) {
            actions.push(self.commit());
            return false;
        }
        open && !std::mem::take(&mut self.close_requested)
    }

    /// The action the commit button stands for, traced as `page-size-commit`.
    fn commit(&self) -> Action {
        let (w, h) = self.sheet_pt();
        let rect = self.survey.target_rect(w, h);
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-size-commit n={} size_id={} landscape={} w_pt={w:.2} h_pt={h:.2} \
                 llx={:.2} lly={:.2} choice={:?} drawing={}",
                self.survey.pages.len(),
                self.size_id(),
                self.landscape,
                rect.llx,
                rect.lly,
                self.choice,
                drawing_id(self.scale),
            )
        });
        let pages = self.survey.pages.clone();
        match self.scale {
            None => Action::Page(PageAction::SetPageSize { pages, rect }),
            Some(mode) => Action::Page(PageAction::ScalePages {
                pages,
                request: self.shared.apply(self.survey.scale_request(w, h, mode)),
            }),
        }
    }

    /// The sheet this window currently describes, in points, **after**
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

    /// The engine's **stable machine identifier** for the chosen size —
    /// `"a6"`, `"ansi-d"` — or `"custom"`.
    fn size_id(&self) -> &'static str {
        match self.choice {
            Choice::Standard(size) => size.id(),
            // ui-text-exempt: a machine-facing identifier on a diagnostic
            // trace line, never displayed in the UI.
            Choice::Custom => "custom",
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

    /// Whether committing would write anything at all.
    fn would_change(&self) -> bool {
        let (w, h) = self.sheet_pt();
        let target = self.survey.target_rect(w, h);
        let tol = pdfcer_model::paper::PaperSize::CLASSIFY_TOLERANCE;
        !self.survey.boxes.iter().all(|r| {
            (r.width() - target.width()).abs() <= tol && (r.height() - target.height()).abs() <= tol
        })
    }

    /// The controls, the diagram, the measurement and the two buttons.
    fn body(&mut self, ui: &mut Ui) {
        ui.label(t::intro());
        ui.add_space(8.0);

        self.now_line(ui);
        ui.add_space(8.0);

        self.size_controls(ui);
        ui.add_space(8.0);

        // The sheet that will land, or why none will. One line, two states,
        // never both — an operator whose numbers are out of range does not also
        // need to be told what 0 × 0 mm would be in points.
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

        ui.add_space(8.0);
        ui.separator();
        ui.label(t::outcome_heading());
        self.drawing_choice(ui);
        if let Some(mode) = self.scale {
            self.scaled_outcome(ui, mode);
            self.shared.show(ui);
        } else {
            self.diagram(ui);
            self.outcome(ui);
            if self.survey.common_origin.is_none() {
                ui.label(
                    egui::RichText::new(t::origin_differs())
                        .small()
                        .color(ui.visuals().warn_fg_color),
                );
            }
        }

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(t::cancel()).clicked() {
                self.close_requested = true;
            }
            // ABSENT, not greyed, when the size is out of range — R9, and
            // `new_document`'s argument in full: the refusal line naming both
            // limits is already on screen immediately above, so a greyed button
            // would be a second, quieter statement of a fact already made
            // loudly. The button reappearing as the number crosses the bound is
            // also visible from the field the operator's eye is on.
            //
            // It is PRESENT for an unchanged size, deliberately. That is not
            // an invalid choice, it is a no-op the engine handles correctly, and
            // hiding the control would leave an operator who opened the window
            // to look rather than to change with nothing to press but Cancel —
            // which reads as the window having refused him.
            if self.is_valid() {
                let apply = ui.button(t::apply());
                crate::diag::ui_rect(REGION_APPLY, apply.rect);
                let tooltip = if self.scale.is_some() {
                    t::apply_scaled_tooltip()
                } else {
                    t::apply_tooltip()
                };
                if apply.on_hover_text(tooltip).clicked() {
                    self.apply_requested = true;
                }
            }
        });
    }

    /// *"These sheets now …"* — one line, three shapes.
    fn now_line(&self, ui: &mut Ui) {
        ui.label(t::now_heading());
        let count = self.survey.pages.len();
        let line = match self.survey.uniform() {
            None => t::now_mixed(count, self.survey.distinct_sizes()),
            Some(rect) => match pdfcer_model::paper::PaperSize::classify(
                &rect,
                pdfcer_model::paper::PaperSize::CLASSIFY_TOLERANCE,
            ) {
                Some((size, orientation)) => t::now_uniform_named(
                    count,
                    &t::size_name_oriented(
                        &t::size_name(size),
                        orientation == pdfcer_model::paper::Orientation::Landscape,
                    ),
                    rect.width(),
                    rect.height(),
                ),
                None => t::now_uniform_unnamed(count, rect.width(), rect.height()),
            },
        };
        ui.label(egui::RichText::new(line).small().weak());
    }

    /// The size list, the orientation pair and the two millimetre fields.
    fn size_controls(&mut self, ui: &mut Ui) {
        ui.label(t::size_heading());
        let selected_text = match self.choice {
            Choice::Standard(size) => t::size_entry(&t::size_name(size), size.size_pt()),
            Choice::Custom => t::size_custom().to_owned(),
        };
        let combo = egui::ComboBox::from_id_salt("page-size-size")
            .selected_text(selected_text)
            .show_ui(ui, |ui| {
                // The engine's own order — the A series largest-first, then the
                // US sizes, then ANSI. Reusing `PaperSize::ALL` rather than
                // listing sizes here also means a size the engine adds appears
                // without a shell change, which is what `size_name`'s wildcard
                // arm is for.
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

        ui.add_space(6.0);
        ui.label(t::orientation_heading());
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

        // Absent rather than greyed on a standard size — R9's own distinction.
        // These fields are not *unavailable* when A4 is selected, they are
        // irrelevant, which is a different thing and is expressed by their not
        // being there.
        if self.choice == Choice::Custom {
            ui.add_space(6.0);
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

    /// Leave the drawing where it is, or scale it to fit or fill the sheet.
    fn drawing_choice(&mut self, ui: &mut Ui) {
        for (mode, label, region) in [
            (None, t::drawing_stays(), REGION_DRAWING_STAYS),
            (Some(ScaleMode::Fit), t::drawing_fit(), REGION_DRAWING_FIT),
            (
                Some(ScaleMode::Fill),
                t::drawing_fill(),
                REGION_DRAWING_FILL,
            ),
        ] {
            let radio = ui.radio(self.scale == mode, label);
            crate::diag::ui_rect(region, radio.rect);
            if radio.clicked() {
                self.scale = mode;
            }
        }
        ui.add_space(4.0);
    }

    /// What a scale will do, with the factor from the engine's own placement
    /// plan, so the number on screen is the one the commit applies.
    fn scaled_outcome(&self, ui: &mut Ui, mode: ScaleMode) {
        let (w, h) = self.sheet_pt();
        let span = self
            .survey
            .scale_span(&self.survey.scale_request(w, h, mode));
        let response = match span {
            Some((low, high)) => ui.label(t::scaled_outcome(mode == ScaleMode::Fill, low, high)),
            None => ui.label(
                egui::RichText::new(t::refused_degenerate()).color(ui.visuals().warn_fg_color),
            ),
        };
        crate::diag::ui_rect(REGION_OUTCOME, response.rect);
        if self.survey.orientation_mixed() {
            ui.label(egui::RichText::new(t::orientation_mixed()).small().weak());
        }
        crate::diag::trace_changed("page-size-scaled", || {
            let (low, high) = span.unwrap_or((0.0, 0.0));
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-size-scaled mode={mode:?} scale_min={low:.4} scale_max={high:.4} mixed={}",
                u8::from(self.survey.orientation_mixed()),
            )
        });
    }

    /// **The sentence that says what happens to the drawing left in place.**
    fn outcome(&self, ui: &mut Ui) {
        let (w, h) = self.sheet_pt();
        let target = self.survey.target_rect(w, h);

        let response = match self.survey.overhang(target) {
            None => ui.label(
                egui::RichText::new(t::overhang_unmeasurable(
                    self.survey.unread,
                    self.survey.pages.len(),
                ))
                .color(ui.visuals().warn_fg_color),
            ),
            Some((left, right, bottom, top)) => {
                if left + right + bottom + top <= 0.0 {
                    ui.label(t::fits())
                } else {
                    ui.label(
                        egui::RichText::new(t::overhang(left, right, bottom, top))
                            .color(ui.visuals().warn_fg_color),
                    )
                }
            }
        };
        crate::diag::ui_rect(REGION_OUTCOME, response.rect);

        ui.label(egui::RichText::new(t::annots_not_counted()).small().weak());

        if !self.would_change() {
            ui.label(egui::RichText::new(t::no_change()).small().weak());
        }

        // Traced so a driven check can assert the sentence **changed** with
        // the size, rather than only that a region was published. A window that
        // said "everything fits" for every size would satisfy a presence check
        // forever — which is `text::security::cannot_author`'s failure mode
        // (corrected three times, zero call sites) turned inside out.
        //
        // `trace_changed`, not `trace`, and the difference matters to the
        // reader of the artefact rather than to the program: this runs once per
        // FRAME the window draws, so a plain trace would publish an identical
        // line thirty times per settle and bury the two lines that say
        // something. De-duplicated, the channel carries exactly the sequence of
        // *decisions* the window made, which is the thing worth asserting.
        crate::diag::trace_changed("page-size-outcome", || {
            let (l, r, b, tp) = self
                .survey
                .overhang(target)
                .unwrap_or((-1.0, -1.0, -1.0, -1.0));
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-size-outcome measured={} left={l:.1} right={r:.1} bottom={b:.1} \
                 top={tp:.1} changes={}",
                u8::from(self.survey.drawn.is_some()),
                u8::from(self.would_change()),
            )
        });
    }

    /// **The pre-commit preview: the old sheet, the new sheet and the
    /// drawing, to scale.**
    fn diagram(&self, ui: &mut Ui) {
        let (w, h) = self.sheet_pt();
        let new_sheet = self.survey.target_rect(w, h);
        let old_sheet = self
            .survey
            .uniform()
            .or_else(|| self.survey.boxes.first().copied());

        // The page-space extent everything has to fit into.
        let mut min = (new_sheet.llx.min(0.0), new_sheet.lly.min(0.0));
        let mut max = (new_sheet.urx, new_sheet.ury);
        for rect in old_sheet.iter().chain(self.survey.drawn.iter()) {
            min = (min.0.min(rect.llx), min.1.min(rect.lly));
            max = (max.0.max(rect.urx), max.1.max(rect.ury));
        }
        let span = ((max.0 - min.0).max(1.0), (max.1 - min.1).max(1.0));

        let (response, painter) = ui.allocate_painter(
            egui::vec2(ui.available_width(), DIAGRAM_HEIGHT),
            egui::Sense::hover(),
        );
        crate::diag::ui_rect(REGION_DIAGRAM, response.rect);
        let strip = response.rect.shrink(6.0);

        #[allow(
            clippy::cast_possible_truncation,
            reason = "a page-space span is bounded by Annex C.2's 14,400 and is exact in f32" // ui-text-exempt: lint justification, never displayed
        )]
        let scale = (strip.width() / span.0 as f32).min(strip.height() / span.1 as f32);

        // Page space is y-up and screen space is y-down, so the vertical axis
        // is flipped here rather than in each of the three outlines — one
        // conversion, so a rectangle cannot be drawn upside down relative to
        // its neighbour.
        #[allow(
            clippy::cast_possible_truncation,
            reason = "as above — bounded page-space coordinates" // ui-text-exempt: lint justification, never displayed
        )]
        let to_screen = |rect: &pdfcer_model::page_tree::Rect| {
            let x0 = strip.left() + ((rect.llx - min.0) as f32) * scale;
            let x1 = strip.left() + ((rect.urx - min.0) as f32) * scale;
            let y0 = strip.bottom() - ((rect.lly - min.1) as f32) * scale;
            let y1 = strip.bottom() - ((rect.ury - min.1) as f32) * scale;
            egui::Rect::from_min_max(egui::pos2(x0, y1), egui::pos2(x1, y0))
        };

        let (accent, _on_accent) = egui_shell::theme::Theme::accent_pair(ui.ctx());
        let weak = ui.visuals().weak_text_color();
        let warn = ui.visuals().warn_fg_color;

        let stroke = |width: f32, colour: egui::Color32, rect: &pdfcer_model::page_tree::Rect| {
            painter.rect_stroke(
                to_screen(rect),
                0.0,
                egui::Stroke::new(width, colour),
                egui::StrokeKind::Middle,
            );
        };
        if let Some(old) = old_sheet {
            stroke(1.0, weak, &old);
        }
        stroke(2.0, accent, &new_sheet);
        if let Some(drawn) = self.survey.drawn {
            stroke(1.0, warn, &drawn);
        }
        legend(ui, [weak, accent, warn], self.survey.drawn.is_some());
    }
}

/// The diagram's legend, because three unlabelled rectangles are a puzzle.
/// Drawn as coloured words rather than swatches-plus-words: the words are the
/// swatches, which is half the vertical space and no worse to read. `colours`
/// are the now, new and drawn outlines'.
fn legend(ui: &mut Ui, colours: [egui::Color32; 3], drawn: bool) {
    let [weak, accent, warn] = colours;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(t::legend_now()).small().color(weak));
        ui.label(egui::RichText::new(t::legend_new()).small().color(accent));
        if drawn {
            ui.label(egui::RichText::new(t::legend_drawn()).small().color(warn));
        }
    });
}

/// The commit trace's name for a drawing choice.
const fn drawing_id(scale: Option<ScaleMode>) -> &'static str {
    match scale {
        None => "stays",                 // ui-text-exempt: trace identifier, never displayed
        Some(ScaleMode::Fit) => "fit",   // ui-text-exempt: trace identifier, never displayed
        Some(ScaleMode::Fill) => "fill", // ui-text-exempt: trace identifier, never displayed
    }
}

/// The sheet and orientation the window opens on: the sheets' own standard
/// size when they share one, else Custom.
fn opening_choice(current: Option<&pdfcer_model::page_tree::Rect>) -> (Choice, bool) {
    // Classify with the engine's own tolerance and its own table. A
    // hand-rolled comparison here would answer `None` for essentially every
    // real A4 page — 595.276, 595.28 and 595.32 all occur in the wild — and
    // the window would open on Custom for documents that are plainly A4.
    let classified = current.and_then(|rect| {
        pdfcer_model::paper::PaperSize::classify(
            rect,
            pdfcer_model::paper::PaperSize::CLASSIFY_TOLERANCE,
        )
    });

    match classified {
        Some((size, orientation)) => (
            Choice::Standard(size),
            orientation == pdfcer_model::paper::Orientation::Landscape,
        ),
        None => (Choice::Custom, false),
    }
}

/// Trace every sheet in the document, capped.
fn trace_document(doc: &OpenDoc) {
    // Every sheet in the DOCUMENT, for `ui-verify`: reopening a saved file
    // in a fresh binary and reading this is the oracle for "the picked
    // sheet changed AND its neighbour did not". Capped, and the cap is
    // announced on the summary line so a truncated census says so.
    for (index, page) in doc.pages.iter().enumerate().take(DOCUMENT_SURVEY_CAP) {
        let media = page.media_box;
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "page-size-document index={index} w={:.2} h={:.2} llx={:.2} lly={:.2}",
                media.urx - media.llx,
                media.ury - media.lly,
                media.llx,
                media.lly,
            )
        });
    }
    crate::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "page-size-census pages={} listed={} truncated={}",
            doc.pages.len(),
            doc.pages.len().min(DOCUMENT_SURVEY_CAP),
            u8::from(doc.pages.len() > DOCUMENT_SURVEY_CAP),
        )
    });
}

/// A millimetre box: shows `mm`, reads a typed unit or arithmetic. New
/// document's size boxes use it too.
pub fn mm_box<'a>(ui: &mut Ui, value: &'a mut i64) -> (egui::DragValue<'a>, entry::Refusal) {
    entry::drag_value(
        ui,
        value,
        entry::Kind::Length(entry::LengthUnit::Of(pdfcer_dimension::Unit::Millimeter)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_model::page_tree::Rect;

    /// A dialog over one A1-landscape sheet with a drawing that fills it.
    fn a1_landscape() -> PageSizeDialog {
        let sheet = Rect::from_corners(0.0, 0.0, 2383.94, 1683.78);
        PageSizeDialog {
            survey: SheetSurvey {
                pages: vec![0],
                boxes: vec![sheet],
                drawn: Some(Rect::from_corners(80.0, 60.0, 2231.54, 1620.0)),
                unread: 0,
                common_origin: Some((0.0, 0.0)),
                sources: vec![(sheet, 0)],
            },
            choice: Choice::Standard(pdfcer_model::paper::PaperSize::A1),
            landscape: true,
            custom_w_mm: 841,
            custom_h_mm: 594,
            scale: None,
            shared: shared_scale::SharedScale::default(),
            apply_requested: false,
            close_requested: false,
        }
    }

    /// **Landscape transposes, and it transposes both kinds of sheet.**
    #[test]
    fn landscape_transposes_a_standard_size_and_a_custom_one() {
        let mut dialog = a1_landscape();
        dialog.choice = Choice::Standard(pdfcer_model::paper::PaperSize::A1);
        dialog.landscape = false;
        let portrait = dialog.sheet_pt();
        dialog.landscape = true;
        let landscape = dialog.sheet_pt();
        assert!(
            portrait.0 < portrait.1,
            "A1 portrait is taller: {portrait:?}"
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
            "a custom sheet must turn the way a standard one does: {portrait:?} vs {landscape:?}"
        );
    }

    /// **The window opens on the size the sheets ALREADY ARE.**
    #[test]
    fn it_opens_on_the_size_the_sheets_already_are() {
        let dialog = a1_landscape();
        let (w, h) = dialog.sheet_pt();
        let sheet = dialog.survey.boxes[0];
        assert!(
            (w - sheet.width()).abs() < 1.0 && (h - sheet.height()).abs() < 1.0,
            "the window opens on {:?} while its sheets are {} × {}",
            (w, h),
            sheet.width(),
            sheet.height()
        );
    }

    /// **An unchanged size is offerable and is announced as a no-op.**
    #[test]
    fn opening_on_the_current_size_would_change_nothing() {
        let dialog = a1_landscape();
        assert!(
            !dialog.would_change(),
            "A1 landscape onto A1 landscape sheets"
        );
        assert!(
            dialog.is_valid(),
            "and it is still a valid, pressable choice"
        );
    }

    /// **Picking A4 for an A1 drawing is seen as a crop, with his own
    /// numbers.**
    #[test]
    fn choosing_a4_for_an_a1_drawing_reports_the_overhang() {
        let mut dialog = a1_landscape();
        dialog.choice = Choice::Standard(pdfcer_model::paper::PaperSize::A4);
        dialog.landscape = false;

        assert!(dialog.would_change());
        let (w, h) = dialog.sheet_pt();
        let (left, right, bottom, top) = dialog
            .survey
            .overhang(dialog.survey.target_rect(w, h))
            .expect("the extent was measured");
        assert!(
            (left).abs() < 0.01 && (bottom).abs() < 0.01,
            "{left} {bottom}"
        );
        assert!(
            right > 1600.0,
            "the drawing runs well past A4's right edge: {right}"
        );
        assert!(top > 700.0, "and past its top: {top}");
    }

    /// **The commit stands for the drawing choice**: box-only by default, a
    /// scale onto the picked sheet when one is chosen.
    #[test]
    fn the_commit_carries_the_drawing_choice() {
        let mut dialog = a1_landscape();
        dialog.choice = Choice::Standard(pdfcer_model::paper::PaperSize::A3);
        assert!(matches!(
            dialog.commit(),
            Action::Page(PageAction::SetPageSize { .. })
        ));
        dialog.scale = Some(ScaleMode::Fill);
        let Action::Page(PageAction::ScalePages { pages, request }) = dialog.commit() else {
            panic!("a chosen scale commits a ScalePages");
        };
        assert_eq!(pages, vec![0]);
        assert_eq!(request.mode, ScaleMode::Fill);
        assert!((request.width - 1190.55).abs() < 0.1, "{request:?}");
    }

    /// **Growing the sheet is not reported as a crop.**
    #[test]
    fn growing_the_sheet_reports_that_everything_fits() {
        let mut dialog = a1_landscape();
        dialog.survey.boxes = vec![Rect::from_corners(0.0, 0.0, 1190.55, 841.89)];
        dialog.survey.drawn = Some(Rect::from_corners(40.0, 40.0, 1150.0, 800.0));
        dialog.choice = Choice::Standard(pdfcer_model::paper::PaperSize::A1);
        dialog.landscape = true;

        let (w, h) = dialog.sheet_pt();
        assert_eq!(
            dialog.survey.overhang(dialog.survey.target_rect(w, h)),
            Some((0.0, 0.0, 0.0, 0.0)),
            "an A3 drawing on A1 paper loses nothing"
        );
    }

    /// **The bounds are checked on the millimetres the operator typed**,
    /// both directions, on the sized-New window's argument and with its
    /// numbers.
    #[test]
    fn an_out_of_range_custom_size_is_refused_in_both_directions() {
        let mut dialog = a1_landscape();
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

    /// **The two custom bounds are the sized-New window's**, because two
    /// windows in one program that disagree about the smallest sheet a PDF may
    /// have would be a defect whichever of them was right.
    #[test]
    fn the_custom_bounds_agree_with_the_sized_new_window() {
        assert_eq!(MIN_CUSTOM_MM, 2);
        assert_eq!(MAX_CUSTOM_MM, 5080);
        #[allow(clippy::cast_precision_loss, reason = "5080 is exact in f64")]
        let ceiling_pt = crate::units::points_from_mm(MAX_CUSTOM_MM as f64);
        assert!(
            (ceiling_pt - 14_400.0).abs() < 0.5,
            "the ceiling is Annex C.2's 14,400 units, not {ceiling_pt}"
        );
    }
}
