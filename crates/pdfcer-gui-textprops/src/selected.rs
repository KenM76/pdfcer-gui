//! # `pdfcer_gui_textprops::selected` — how the selected text LOOKS, and changing it
//!
//! `RIBBON_IA.md` §5.8's Font controls — `format.font`, `format.font_size` —
//! built where that section says to build them:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textprops/selected.md`.

use egui::Ui;
use pdfcer_gui_base::colourpick::Ink;
use pdfcer_gui_base::entry;

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::panels::properties as t;
use pdfcer_gui_textedit::textstyle::StyleChange;

/// The trace region, so a driven check can find this section on screen.
// ui-text-exempt: trace region name, never displayed
pub const REGION: &str = "properties.text";
/// Prefix of the alignment buttons' regions, one per command id.
pub const ALIGN_REGION: &str = "properties.text.align";
/// The Bold button's own region.
///
/// Published per control rather than leaving a driven check to divide
/// [`REGION`] by eye — `geometry`'s own note on this is the precedent, and the
/// reason is that a check computing a control's position from a section's
/// bounds is a check that passes on a build where the controls moved.
// ui-text-exempt: trace region name, never displayed
pub const BOLD_REGION: &str = "properties.text.bold";
/// The **Italic** button's own region, published since 2026-08-29.
///
/// It had none while both weight buttons carried one shared sentence. They now
/// carry per-axis sentences derived from two separate
/// `preview_style_resolution` probes — a page holding a real `Arial-Bold` and no
/// `Arial-Italic` gives different answers for the two — so a driven check that
/// could point at Bold and not at Italic could assert half a per-axis answer,
/// which is the exact case the two probes exist to keep apart.
// ui-text-exempt: trace region name, never displayed
pub const ITALIC_REGION: &str = "properties.text.italic";
/// The size spinner's own region.
// ui-text-exempt: trace region name, never displayed
pub const SIZE_REGION: &str = "properties.text.size";
/// The face chooser's own region.
// ui-text-exempt: trace region name, never displayed
pub const FACE_REGION: &str = "properties.text.face";
/// The *Font file…* button beside the face chooser.
// ui-text-exempt: trace region name, never displayed
pub const FONT_FILE_REGION: &str = "properties.text.font-file";
/// The render-mode chooser's own region.
// ui-text-exempt: trace region name, never displayed
pub const RENDER_REGION: &str = "properties.text.render";
/// The colour swatch.
// ui-text-exempt: trace region name, never displayed
pub const COLOUR_REGION: &str = "properties.text.colour";

/// What the selected text looks like now, re-read only when it can have
/// changed.
#[derive(Default)]
pub struct TextStyleDraft {
    /// `(page, first run, edit epoch, donor faces)` the values below were
    /// read at.
    stamp: Option<(usize, usize, u64, usize)>,
    /// The run's `/BaseFont`, subset tag and all, or `None` when the
    /// provenance carried no font resource.
    face: Option<String>,
    /// The drawn size in points: the `Tf` operand times the text matrix's
    /// scale.
    size: f64,
    /// The one size the caret's or the sweep's letters share, once shown in
    /// place of the run's first letter; `None` until then and after a re-read.
    letters: Option<f64>,
    /// The typed size already sent as a restyle, until the next re-read. A
    /// restyle runs over several frames before the document changes, and a
    /// field that loses focus after committing would otherwise send it again.
    sent: Option<f64>,
    /// The fill colour in its own device space, or `None` when the run is
    /// painted in a space the picker cannot edit (spot, ICC-based).
    ///
    /// `None` is shown as a sentence rather than as black: a picker over a
    /// `/Separation` would write a process colour back on the next press and
    /// silently convert the operator's ink.
    colour: Option<Ink>,
    /// The size the operator is typing, kept separate from [`Self::size`] so a
    /// half-typed number does not become an edit.
    typed_size: f64,
    /// **Which faces on this page `set_font` would accept for this run**,
    /// and the string to pass for each — `Pass 142.1`, consumed 2026-08-27.
    ///
    /// Read behind the same stamp as everything else here, because it costs
    /// another extraction and answers a question that only changes when the
    /// selection or the document does.
    ///
    /// `Vec<(selector, label, ambiguous)>`, flattened at read time rather than
    /// holding the engine's `FontPreflight`: the chooser needs three strings
    /// per row and holding the whole preflight would mean this struct's
    /// lifetime being tied to a `pdfcer-core` type that will grow.
    ///
    /// **Empty is a real answer and is not the same as "not read".** A page
    /// whose every font refuses this run — which `format_family.pdf` was until
    /// `Pass 144.0` — has no face to offer, and the chooser says so rather than
    /// falling back to a list of entries that cannot work.
    faces: Vec<FaceChoice>,
    /// **What pressing Bold would actually do to this run** —
    /// `EditSession::preview_style_ladder`, consumed 2026-09-11.
    ///
    /// Behind the same stamp as everything else here, because it costs a third
    /// content-stream plan and answers a question that changes only when the
    /// selection or the document does. `None` when the probe could not be run
    /// at all, which is a state distinct from every rung [`StyleOutlook`]
    /// carries and is rendered as the old conditional hint — the sentence that
    /// was there before any of this landed, and which is still the honest thing
    /// to say when nothing is known.
    ///
    /// It was `preview_style_resolution` from 2026-08-29 to 2026-09-11 and
    /// previewed the **R90 gate**, which is a different question from *"what
    /// will this button do?"* the moment a rung exists that binds a face the
    /// page does not carry. [`StyleOutlook`]'s header has the whole account.
    bold_outlook: Option<StyleForecast>,
    /// The italic twin of [`Self::bold_outlook`], probed **separately**.
    ///
    /// Two probes and not one, and it is not symmetry for its own sake.
    /// `gate_synthesis` is all-or-nothing per *combined* request: a page holding
    /// a real `Arial-Bold` but no `Arial-BoldItalic` answers a Bold+Italic
    /// request with *"no real face — synthesize both"*, silently passing over
    /// the real Bold. The two buttons here are two separate single-axis
    /// requests (`pdfcer_gui_formatverbs::format` builds each with the other flag
    /// false — *"buttons that apply, not switches that reflect"*), so each one
    /// needs the answer for its own axis and neither may borrow the other's.
    ///
    /// ⇒ `StyleResolution::is_mixed` is deliberately not consulted anywhere in
    /// this module: it can only fire for a combined request, and this shell
    /// never issues one.
    italic_outlook: Option<StyleForecast>,
    /// **Which runs the controls act on when the operator CLICKED the text
    /// instead of sweeping it** — `OPERATOR_REQUESTS.md` O198, and the reason
    /// this struct is shared rather than duplicated.
    ///
    /// Every field above describes *one run*, read once per stamp. This one
    /// describes *which runs there are at all*, and it is here rather than in
    /// `pdfcer_gui_textedit::operand` because this draft is the one object the ribbon's
    /// Font band and this panel already hold a **single shared instance** of.
    /// A cache of its own would mean two 392 ms extractions on one click and
    /// two answers free to disagree about what the operator selected.
    ///
    /// It is private, reached through [`Self::operand`], because the stamp is
    /// the whole value: a reader that took the runs without the resolver would
    /// get an answer from before the last edit.
    objects: pdfcer_gui_textedit::operand::Cache,
}

pub mod style;

// `style` is public because [`TextStyleDraft::bold_outlook`] returns its
// `StyleForecast` (`private_interfaces`).
pub use style::StyleForecast;

use style::{bold_hint, italic_hint};

use pdfcer_gui_properties::face::{FaceChoice, shorten};

impl TextStyleDraft {
    /// Show `size`, the size every letter at the caret or in the sweep shares,
    /// in place of the run's first letter: a word restyle leaves a run of
    /// several sizes, and the field describes the letters a press acts on.
    pub fn follow_letters(&mut self, page: usize, size: f64) {
        if self.letters == Some(size) {
            return;
        }
        self.letters = Some(size);
        self.size = size;
        self.typed_size = size;
        pdfcer_gui_foundation::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("text-style-letters page={page} size={size:.2}")
        });
    }

    /// **Which runs a restyle would act on** — swept, or the single
    /// selected text object. `OPERATOR_REQUESTS.md` O198.
    pub fn operand(&mut self, doc: &OpenDoc) -> Option<pdfcer_gui_textedit::operand::Operand> {
        self.objects.resolve(doc)
    }

    /// Re-read from the document when the stamp has moved; otherwise keep what
    /// is on screen.
    ///
    /// Returns `true` when there is something to draw — i.e. the run resolved.
    pub fn sync(&mut self, doc: &OpenDoc, page: usize, run: usize) -> bool {
        let stamp = (page, run, doc.edit_epoch, doc.style_donors.len());
        if self.stamp == Some(stamp) {
            return self.face.is_some();
        }
        self.stamp = Some(stamp);
        let started = std::time::Instant::now();
        self.face = None;
        self.size = 0.0;
        self.letters = None;
        self.sent = None;
        self.colour = None;
        self.bold_outlook = None;
        self.italic_outlook = None;

        // The expensive call, made exactly here and nowhere else in this
        // module. See the module header on the 392 ms.
        let Some(read) = pdfcer_gui_textedit::pin::inspect(doc, page, run) else {
            // A failed `inspect` walked the whole stream, so the miss is traced
            // as loudly as the hit: a blank, slow panel needs evidence.
            let whole_ms = started.elapsed().as_millis();
            pdfcer_gui_foundation::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!("text-style-synced page={page} run={run} whole_ms={whole_ms} resolved=0")
            });
            return false;
        };
        self.size = f64::from(read.style.size);
        self.typed_size = self.size;
        self.face = base_font_of(doc, &read);
        self.colour = read.style.fill.and_then(Ink::from_text);
        // The pre-flight, behind the stamp because it costs a second
        // extraction. Refused faces are absent, not greyed (R9's
        // not-applicable case): their reasons are per-character encoding facts
        // nobody could read across a list. `None`: the run's own characters.
        self.faces = pdfcer_gui_properties::face::choices(
            pdfcer_gui_textedit::pin::font_preflight(doc, page, &read, None).as_ref(),
        );
        // What the two weight buttons would do, one probe per axis, behind the
        // stamp for its cost; `Self::forecast` reads nothing of `self`.
        let forecast_started = std::time::Instant::now();
        self.bold_outlook = self.forecast(doc, page, &read, true);
        self.italic_outlook = self.forecast(doc, page, &read, false);
        let forecast_ms = forecast_started.elapsed().as_millis();
        self.trace_synced(page, run, &read, started.elapsed().as_millis(), forecast_ms);
        self.face.is_some()
    }

    /// The sync's trace. `whole_ms` is what the operator feels and
    /// `forecast_ms` the probes' share of it; `chars` and `text_hash` let a
    /// check tell a restyle that kept the run's characters from one that
    /// re-encoded them.
    fn trace_synced(
        &self,
        page: usize,
        run: usize,
        read: &pdfcer_gui_textedit::pin::Inspected,
        whole_ms: u128,
        forecast_ms: u128,
    ) {
        let chars = read.style.text.chars().count();
        let text_hash = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            read.style.text.hash(&mut h);
            h.finish()
        };
        pdfcer_gui_foundation::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!(
                "text-style-synced page={page} run={run} whole_ms={whole_ms} forecast_ms={forecast_ms} resolved=1 size={:.2} faces={} bold={} italic={} chars={chars} text_hash={text_hash:016x}",
                self.size,
                self.faces.len(),
                u8::from(self.bold_outlook.is_some()),
                u8::from(self.italic_outlook.is_some()),
            )
        });
    }

    //
    // **One draft, two surfaces, and that is the whole reason these exist.**
    //
    // The ribbon's Font group and this panel's *This text* section show the
    // same four values and both need them read back from the document. The
    // read costs 392 ms on the operator's benchmark sheet — a text extraction
    // with provenance capture on — so a second draft would double it on every
    // selection change, on exactly the drawings this program is for.
    //
    // So `PanelsState` owns the one draft, `app::surfaces` borrows it for the
    // ribbon and `panels::properties` borrows it for the panel, and whichever
    // draws first in the frame pays for the read while the other gets a stamp
    // hit. These accessors are what let the ribbon read it without the fields
    // becoming public and without `pdfcer_gui_bands::fontband` learning how the stamp works.
    // -----------------------------------------------------------------------

    /// The run's `/BaseFont`, subset tag and all, or `None` when the
    /// provenance carried no font resource.
    #[must_use]
    pub fn face(&self) -> Option<&str> {
        self.face.as_deref()
    }

    /// The `Tf` size the document currently holds, in points.
    #[must_use]
    pub fn size(&self) -> f64 {
        self.size
    }

    /// The size the operator is typing.
    #[must_use]
    pub fn typed_size(&self) -> f64 {
        self.typed_size
    }

    /// Whether the typed size is a new request, marking it sent: `false` for
    /// a size already sent since the last re-read.
    pub fn send_typed_size(&mut self) -> bool {
        if self.sent == Some(self.typed_size) {
            return false;
        }
        self.sent = Some(self.typed_size);
        true
    }

    /// The size the operator is typing, for a widget to write into.
    pub fn typed_size_mut(&mut self) -> &mut f64 {
        &mut self.typed_size
    }

    /// The fill colour in its own space, or `None` when the run is painted in
    /// a space the picker cannot edit. See [`Ink::from_text`].
    #[must_use]
    pub fn colour(&self) -> Option<Ink> {
        self.colour
    }

    /// The faces `set_font` would accept for this run, in the order the engine
    /// listed the page's resources.
    #[must_use]
    pub fn faces(&self) -> &[FaceChoice] {
        &self.faces
    }

    /// What pressing **Bold** would do to this run, or `None` when the probe
    /// did not answer.
    #[must_use]
    pub fn bold_outlook(&self) -> Option<&StyleForecast> {
        self.bold_outlook.as_ref()
    }

    /// What pressing **Italic** would do to this run, or `None` when the probe
    /// did not answer.
    #[must_use]
    pub fn italic_outlook(&self) -> Option<&StyleForecast> {
        self.italic_outlook.as_ref()
    }
}

/// Raise `change` on the caret or sweep when one is live, else on `runs` of
/// `page`: the application's Format verb, so the panel and the ribbon agree.
pub type RestyleFn = fn(&egui::Context, &OpenDoc, usize, &[usize], StyleChange, &mut Vec<Action>);

/// What the text section needs from the application.
#[derive(Clone, Copy)]
pub struct Host {
    /// The restyle a row's change goes through.
    pub restyle_or_runs: RestyleFn,
}

/// Draw the section, or nothing.
pub fn section(
    ui: &mut Ui,
    doc: &OpenDoc,
    draft: &mut TextStyleDraft,
    actions: &mut Vec<Action>,
    host: Host,
) -> bool {
    // The staleness gate is inside the resolver, not here — a stale run
    // ordinal restyles the WRONG text, so the check lives with the data rather
    // than with each of its readers.
    //
    // `false`, not a sentence. Nothing text-shaped is selected, and a panel
    // that explained its own silence in that state would be explaining it on
    // most frames of most sessions.
    let Some(operand) =
        pdfcer_gui_textedit::operand::caret(ui.ctx()).or_else(|| draft.operand(doc))
    else {
        return false;
    };
    let page = operand.page;
    let runs = operand.runs;
    let Some(&first) = runs.first() else {
        return false;
    };
    // Whether the Colour row below belongs to this section. See the header:
    // a clicked object's ink is classified by [`crate::textobject`], which can
    // tell `Mixed` from `Agreed` from a spot ink and refuses a swatch over the
    // third. A sweep has no such problem — every run in it was swept
    // deliberately — so this section keeps its own row for that case, and for
    // an open edit's caret unless an object is also selected and draws its own.
    let owns_colour = match operand.source {
        pdfcer_gui_textedit::operand::Source::Swept => true,
        pdfcer_gui_textedit::operand::Source::Caret => {
            doc.selection.object_indices_on(page).is_empty()
        }
        pdfcer_gui_textedit::operand::Source::Object(_) => false,
    };

    if !draft.sync(doc, page, first) {
        // The selection is real and the run would not pin. Saying nothing here
        // would be the "control that is silently missing" defect: the operator
        // has text selected and the section they saw last time is gone. One
        // sentence, no controls.
        ui.heading(t::text_heading());
        ui.label(t::text_unreadable());
        pdfcer_gui_foundation::diag::ui_rect_visible(REGION, ui.min_rect(), ui.clip_rect());
        return true;
    }
    if !matches!(
        operand.source,
        pdfcer_gui_textedit::operand::Source::Object(_)
    ) && let Some(pdfcer_gui_textedit::fontlook::Shown::One(size)) =
        pdfcer_gui_textedit::fontlook::current(ui.ctx(), doc).and_then(|look| look.size)
    {
        draft.follow_letters(page, size);
    }

    ui.heading(t::text_heading());
    ui.label(t::text_covers(runs.len()));

    face_row(ui, doc, draft, page, &runs, actions, host);
    size_row(ui, doc, draft, page, &runs, actions, host);
    weight_row(ui, doc, draft, page, &runs, actions, host);
    render_row(ui, page, &runs, actions);
    pdfcer_gui_properties::textspacing::fold(ui, page, &runs, actions);
    align_row(ui, actions);
    crate::spacing::rows(ui, doc, page, &runs, actions);
    if owns_colour {
        colour_row(ui, doc, draft, page, &runs, actions, host);
    }

    pdfcer_gui_foundation::diag::ui_rect_visible(REGION, ui.min_rect(), ui.clip_rect());
    if owns_colour {
        ui.separator();
    }
    true
}

/// The face: what this page carries, and what pdfcer can add to the document.
fn face_row(
    ui: &mut Ui,
    doc: &OpenDoc,
    draft: &TextStyleDraft,
    page: usize,
    runs: &[usize],
    actions: &mut Vec<Action>,
    host: Host,
) {
    let current = draft.face.clone().unwrap_or_default();
    let _ = doc;
    ui.horizontal(|ui| {
        ui.label(pdfcer_gui_base::text::panels::face::text_face_label());
        let mut chosen = None;
        let combo = egui::ComboBox::from_id_salt("properties-text-face")
            .selected_text(shorten(&current))
            .show_ui(ui, |ui| {
                chosen = pdfcer_gui_properties::face::popup_body(
                    ui,
                    FACE_REGION,
                    draft.faces(),
                    shorten(&current),
                );
            });
        pdfcer_gui_foundation::diag::ui_rect_visible(
            FACE_REGION,
            combo.response.rect,
            ui.clip_rect(),
        );
        // The action is raised HERE, outside the popup closure, because
        // nothing mutates from a widget — `app::actions`' founding invariant.
        // The closure reports which row was pressed and this row turns that into
        // one `Action`, exactly as the ribbon's copy turns it into one parked
        // `StyleChange`.
        if let Some(selector) = chosen {
            (host.restyle_or_runs)(
                ui.ctx(),
                doc,
                page,
                runs,
                StyleChange::Face(selector),
                actions,
            );
        }
        let file = ui
            .button(pdfcer_gui_base::text::panels::face::font_file_button())
            .on_hover_text(pdfcer_gui_base::text::panels::face::font_file_hover());
        pdfcer_gui_foundation::diag::ui_rect_visible(FONT_FILE_REGION, file.rect, ui.clip_rect());
        if file.clicked() {
            actions.push(Action::TextStyle {
                page,
                runs: runs.to_vec(),
                change: StyleChange::FaceFile(None),
            });
        }
    });
}

/// The size, in points.
fn size_row(
    ui: &mut Ui,
    doc: &OpenDoc,
    draft: &mut TextStyleDraft,
    page: usize,
    runs: &[usize],
    actions: &mut Vec<Action>,
    host: Host,
) {
    ui.horizontal(|ui| {
        ui.label(t::text_size_label());
        let (widget, refusal) = entry::drag_value(
            ui,
            &mut draft.typed_size,
            entry::Kind::Length(entry::LengthUnit::Point),
        );
        let response = refusal.show(ui.add(widget.speed(0.25).range(1.0..=1440.0)));
        pdfcer_gui_foundation::diag::ui_rect_visible(SIZE_REGION, response.rect, ui.clip_rect());
        if (response.drag_stopped() || response.lost_focus())
            && (draft.typed_size - draft.size).abs() > f64::EPSILON
            && draft.send_typed_size()
        {
            (host.restyle_or_runs)(
                ui.ctx(),
                doc,
                page,
                runs,
                StyleChange::Size(draft.typed_size),
                actions,
            );
        }
    });
}

/// Bold and Italic — buttons that apply, not switches that reflect.
fn weight_row(
    ui: &mut Ui,
    doc: &OpenDoc,
    draft: &TextStyleDraft,
    page: usize,
    runs: &[usize],
    actions: &mut Vec<Action>,
    host: Host,
) {
    ui.horizontal(|ui| {
        ui.label(t::text_weight_label());
        let bold = ui.button(t::text_bold());
        pdfcer_gui_foundation::diag::ui_rect_visible(BOLD_REGION, bold.rect, ui.clip_rect());
        if bold.on_hover_text(bold_hint(draft)).clicked() {
            (host.restyle_or_runs)(
                ui.ctx(),
                doc,
                page,
                runs,
                StyleChange::Weight {
                    bold: Some(true),
                    italic: None,
                },
                actions,
            );
        }
        let italic = ui.button(t::text_italic());
        pdfcer_gui_foundation::diag::ui_rect_visible(ITALIC_REGION, italic.rect, ui.clip_rect());
        if italic.on_hover_text(italic_hint(draft)).clicked() {
            (host.restyle_or_runs)(
                ui.ctx(),
                doc,
                page,
                runs,
                StyleChange::Weight {
                    bold: None,
                    italic: Some(true),
                },
                actions,
            );
        }
        style::donor_button(ui, draft, actions);
    });
}

/// The render mode (`Tr`) — a chooser that applies, not one that reflects:
/// nothing here reads the run's current mode back.
fn render_row(ui: &mut Ui, page: usize, runs: &[usize], actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.label(t::text_render_label());
        let mut chosen: Option<u8> = None;
        let combo = egui::ComboBox::from_id_salt("properties-text-render")
            .selected_text(t::text_render_choose())
            .show_ui(ui, |ui| {
                for mode in 0..=7_u8 {
                    let entry = ui.selectable_label(false, t::text_render_mode_name(mode));
                    // One region per entry, `properties.text.render.<mode>`,
                    // so a driven check can aim at the popup.
                    pdfcer_gui_foundation::diag::ui_rect_visible(
                        &format!("{RENDER_REGION}.{mode}"),
                        entry.rect,
                        ui.clip_rect(),
                    );
                    if entry.clicked() {
                        chosen = Some(mode);
                    }
                }
            });
        pdfcer_gui_foundation::diag::ui_rect_visible(
            RENDER_REGION,
            combo.response.rect,
            ui.clip_rect(),
        );
        let _ = combo.response.on_hover_text(t::text_render_hint());
        if let Some(mode) = chosen {
            actions.push(Action::TextStyle {
                page,
                runs: runs.to_vec(),
                change: StyleChange::RenderMode(mode),
            });
        }
    });
}

/// Paragraph alignment: the ribbon's four commands, so both places act on the
/// same paragraphs the same way (`OPERATOR_REQUESTS.md` O271).
fn align_row(ui: &mut Ui, actions: &mut Vec<Action>) {
    use pdfcer_gui_commandtext::text as c;
    // ui-text-exempt: registered command ids, never displayed.
    let ids = [
        "format.align_left",
        "format.align_centre",
        "format.align_right",
        "format.align_justify",
    ];
    let hints = [
        c::format_align_left().tooltip,
        c::format_align_centre().tooltip,
        c::format_align_right().tooltip,
        c::format_align_justify().tooltip,
    ];
    ui.horizontal(|ui| {
        ui.label(t::text_align_label());
        for ((id, name), hint) in ids.into_iter().zip(t::text_align_names()).zip(hints) {
            let button = ui.button(name).on_hover_text(hint);
            pdfcer_gui_foundation::diag::ui_rect_visible(
                &format!("{ALIGN_REGION}.{id}"),
                button.rect,
                ui.clip_rect(),
            );
            if button.clicked() {
                actions.push(Action::Command(id.to_owned()));
            }
        }
    });
}

/// The fill colour.
fn colour_row(
    ui: &mut Ui,
    doc: &OpenDoc,
    draft: &TextStyleDraft,
    page: usize,
    runs: &[usize],
    actions: &mut Vec<Action>,
    host: Host,
) {
    //
    // The refusal below is a whole sentence. `ui.horizontal` does not wrap: it
    // lays out past the end of the available width and reports a `min_rect`
    // that wide. Measured on a 354 pt dock, the section's box came out 851.7 pt
    // wide and the operator saw
    //
    //     Colour  Set in a spot or calibrated colour — pdfcer will not offer to
    //
    // with the rest against the window edge. That is the disclosure failing
    // in the precise way Rule 4 exists to prevent: the control is withheld AND
    // the reason is unreadable, so the operator is left with a missing swatch
    // and no account of it.
    //
    // It also hid itself. `diag::ui_rect_visible` publishes a region only
    // when 60 % of it survives the clip, so `properties.text` was never
    // published at all, and
    // `tools/ui-verify-fonts/src/checks/restyle_text.rs` read that absence as the
    // section not drawing and named three entirely correct functions as
    // candidates. The `ui-rect-clipped` line added to `diag.rs` the same
    // afternoon is what turned the absence into the measurement above.
    //
    // Wrapped rather than given a wider minimum, for `dialogs::print::preview`'s
    // reason: a minimum would be a constant asserting how wide a sentence is,
    // which depends on the theme preset's font and on the wording, so it would
    // be right in one preset and wrong in another. A wrapped row is bounded by
    // its available width by construction.
    ui.horizontal_wrapped(|ui| {
        ui.label(t::text_colour_label());
        let Some(current) = draft.colour else {
            ui.label(t::text_colour_not_plain());
            return;
        };
        let salt = "properties-text-colour"; // ui-text-exempt: an egui id salt, never displayed
        if let Some(fill) =
            pdfcer_gui_base::colourpick::edit_text_fill(ui, salt, current, COLOUR_REGION)
        {
            (host.restyle_or_runs)(ui.ctx(), doc, page, runs, StyleChange::Fill(fill), actions);
        }
    });
}

//
// It built the face chooser's list from `fontinfo::FontInventory`, filtered to
// the records naming this page, and its own doc comment named the flaw
// honestly: *"this is a superset that is usually exactly right, and when it is
// not, the press earns a named refusal rather than silence. A proper pre-flight
// is filed with the engine as `Pass 142.1`."*
//
// `Pass 142.1` shipped, the same night it was asked for.
// `canvas::textedit::pin::font_preflight` is the replacement and it closes
// **two** holes, not one: the entries that could not work (offered, pressed,
// refused), and — much worse — the page carrying two subsets of one
// `/BaseFont`, where a name match reached one of the twins arbitrarily and
// applied the wrong font with no refusal to show for it. The Fonts panel's own
// survey puts that at 87 % of embedding files.
//
// The filed request said the superset was "usually right". It was, and
// "usually right" about which font is applied to an operator's drawing is not
// a standard this program should have been holding itself to. The pre-flight is
// not an optimisation of it; it is the correct answer where that was a guess.

/// The run's `/BaseFont`: provenance records the resource key (`F1`), and the
/// font inventory is the one place key and name meet. `None` when the key
/// resolves to nothing, a real state on a malformed page.
fn base_font_of(doc: &OpenDoc, read: &pdfcer_gui_textedit::pin::Inspected) -> Option<String> {
    read.style.font_resource.as_ref().and_then(|key| {
        doc.font_inventory()
            .fonts
            .iter()
            .find(|record| record.resource_names.iter().any(|name| name == key))
            .and_then(|record| record.base_font.clone())
    })
}
