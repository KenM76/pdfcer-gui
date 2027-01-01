//! # `viewchrome` — the pieces of View ▸ Display chrome, as plain data
//!
//! Reading and writing one against a view state is
//! `ViewState::chrome_on` / `ViewState::set_chrome`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-prefs/viewchrome.md`.

/// Which piece of View ▸ Display chrome a `Action::ToggleViewChrome` is
/// about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewChrome {
    /// `view.rulers` — the gutters along the canvas edges.
    Rulers,
    /// `view.grid` — the drawing grid over each page.
    Grid,
    /// `view.guides` — whether the operator's guides are shown and draggable.
    Guides,
    /// `view.show_points` — an object's anchors, without descending into it.
    ShowPoints,
    /// `view.line_weights` — **are strokes drawn at the widths the file
    /// declares, or every one of them at one device pixel?**
    ///
    /// `OPERATOR_REQUESTS.md` **O137**, asked for by name:
    /// *"the button to show all lines without their thickness — thin lines or
    /// something like cad has … I do want that display option!"*
    ///
    /// **The only variant that is not chrome DRAWN OVER the page.** The
    /// others add a mark the canvas paints on top of a finished texture; this
    /// one changes what the texture *is*
    /// ([`pdfcer_render::font::RenderOptions::stroke_display`]). It is in this
    /// enum anyway, and the reason is worth stating rather than leaving to be
    /// re-litigated: what this enum models is **View ▸ Display's independent
    /// toggles** — a set of switches an operator flips while reading, each of
    /// which renders pressed and each of which is dispatched by the same
    /// action. A separate mechanism for this one switch would have been a
    /// second `Action`, a second `selected:` publisher and a second id
    /// mapping, to express the same gesture.
    ///
    /// What it DOES need beyond the others is a **stale raster**. See
    /// [`crate::viewer::ViewState::line_weights`]: the answer is part of
    /// `pdfcer_gui_render::renderworker::RenderKey`, because a cache that served the
    /// texture drawn under the opposite answer would make this toggle look
    /// exactly as inert as the dead button it replaces.
    ///
    /// `true` (the default) is *faithful widths*. This is the one variant
    /// whose "on" is the shipped behaviour rather than an addition — the
    /// operator's gesture is turning it **off**.
    LineWeights,
    /// `view.off_page` — **may the canvas show, and reach, the marks that
    /// sit outside the sheet?**
    ///
    /// The operator's request of 2026-09-11, verbatim: *"in our view ribbon
    /// area we need an option to show the stuff that is off page or not
    /// (and when not showing the stuff that is off page there shouldn't be
    /// a gap between pages where the stuff is, so it just goes back to
    /// looking before we added the view things that are off the page
    /// feature)."*
    ///
    /// **The only variant whose "off" changes the LAYOUT.** The others add
    /// or remove a mark; this one decides how
    /// big the canvas is, because off-sheet material is only reachable if
    /// the pasteboard grows to hold it. The parenthesis in the request is
    /// the requirement that follows from that and it is the hard half: with
    /// this off, the gap the band opened between one sheet and the next
    /// must be **gone**, not merely empty. Both are one mechanism —
    /// `pdfcer_gui_canvas::tier::overhang` returns zero, so no band is
    /// measured, so no layout ever hears about it.
    ///
    /// Unlike the others, this one has a **remembered answer per
    /// ribbon mode** (`pdfcer_gui::app::prefs::offpage`): Read ships off,
    /// Review and Edit ship on, and the operator's own answer is kept for
    /// each. So the `ToggleViewChrome` arm persists for this variant and
    /// for no other, and a mode change re-seeds it.
    ///
    /// It needs **no** stale-raster handling, which is the way it differs
    /// from [`Self::LineWeights`] and the thing a reader will expect it to
    /// share. `canvas::tier::decide` recomputes the raster region every
    /// frame and `OpenDoc::region_for` feeds both the cache key and the
    /// request from that one value, so a changed region is already a
    /// changed key.
    OffPage,
    /// `view.ocr_layer` — **the X-ray over a scanned page's invisible text.**
    ///
    /// `OPERATOR_REQUESTS.md` **O226**. A scan carries its recognised words as
    /// text drawn at rendering mode 3, which by construction reaches no pixel:
    /// the operator can search it, copy it and edit it, and cannot **see** it.
    /// This switch draws it.
    ///
    /// **The only variant that is not a `bool` underneath.** It reads and
    /// writes [`crate::viewer::ViewState::ocr_overlay`], an
    /// `Option<f32>` — the slider O226 asks for — through `.is_some()` and
    /// [`crate::viewer::OCR_OVERLAY_DEFAULT`]. It is in this enum anyway, and
    /// the reason is the one [`Self::LineWeights`] gives at greater length:
    /// what the enum models is **View ▸ Display's independent toggles**, each
    /// dispatched by one action and each rendering pressed from one
    /// `selected:` publisher. A separate mechanism for this switch would be a
    /// second action, a second publisher and a second id mapping, to express
    /// the same gesture — and the slider would still need this toggle to say
    /// whether the mode is on at all.
    ///
    /// It needs **no** stale raster, which is the way it differs from
    /// [`Self::LineWeights`] and the thing a reader will expect it to share.
    /// Nothing here reaches [`pdfcer_render::RenderOptions`]: the raster is
    /// veiled by the canvas and the text is drawn over it, both every frame.
    /// `pdfcer_gui_canvas::ocrlayer` carries why veiling beats re-rasterizing.
    OcrLayer,
    /// `view.skip_tiny_details` — leave out drawn pieces too small to see at
    /// this zoom. Reaches the render request, like [`Self::LineWeights`].
    SkipTinyDetails,
    /// `view.highlight_fields` — tint the fillable form fields. Reaches the
    /// render request, like [`Self::LineWeights`].
    HighlightFields,
    /// `view.overprint_preview` — show marks that print over the ink beneath
    /// as they will print. Reaches the render request, like
    /// [`Self::LineWeights`].
    OverprintPreview,
    /// `view.page_boxes` — outline each page's written trim, bleed and art
    /// box. Furniture over the page like [`Self::Grid`]; reaches no render.
    PageBoxes,
}

impl ViewChrome {
    /// Every variant, in the order View ▸ Display lists them.
    pub const ALL: &'static [ViewChrome] = &[
        ViewChrome::Rulers,
        ViewChrome::Grid,
        ViewChrome::Guides,
        ViewChrome::ShowPoints,
        ViewChrome::LineWeights,
        ViewChrome::SkipTinyDetails,
        ViewChrome::HighlightFields,
        ViewChrome::OverprintPreview,
        ViewChrome::PageBoxes,
        ViewChrome::OffPage,
        ViewChrome::OcrLayer,
    ];
}
