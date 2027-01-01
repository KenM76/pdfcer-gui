//! Everything a render needs, as one owned value.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-render/renderworker.md`.

use std::sync::Arc;

use pdfcer_core::edit::EditSession;
use pdfcer_model::page_tree::Page;

/// Everything a render needs, owned, so it can cross a thread boundary.
pub struct RenderRequest {
    /// The edit session to render. Rendered through `session.view()` **on
    /// the worker**, never `session.document()` — the view composes the
    /// overlay and the staging buffer, so unsaved edits are what gets
    /// drawn. The rule is structural: the canvas renders the *edited*
    /// state, and a base read here is how every editing feature becomes
    /// invisible at once.
    pub session: Arc<EditSession>,
    /// The page to draw. Cloned out of the page vector by the caller so
    /// the worker owns it.
    pub page: Page,
    /// Which page (0-based) — a staleness key.
    pub page_index: usize,
    /// Device pixels per PDF user-space unit — the operator's zoom already
    /// multiplied by `pixels_per_point` (`pdfcer_gui::viewer::raster_scale`).
    /// The second staleness key.
    pub raster_scale: f32,
    /// Whether annotation appearances are painted over the page content
    /// (§12.5, [`pdfcer_render::RenderOptions::annotations`]).
    ///
    /// The third staleness key, and the first one this build actually varies.
    /// `true` is what a reader does with a file it was handed; `false`
    /// reproduces the content-only raster, which is what View ▸ Display's
    /// `view.show_annotations` exists to ask for.
    pub annotations: bool,
    /// **Whether to draw strokes at the widths the file declares, or to cap
    /// every one of them at one device pixel** —
    /// [`pdfcer_render::RenderOptions::stroke_display`].
    ///
    /// `view.line_weights`, `OPERATOR_REQUESTS.md` **O137**, in his words:
    /// *"the button to show all lines without their thickness — thin lines or
    /// something like cad has … I do want that display option!"*
    ///
    /// # This is the ONLY place in the crate that carries it, and that is
    /// the whole export guarantee
    ///
    /// The rule the request was built around: **canvas only.** Print, print
    /// preview and every export — PDF, DXF, PNG, JPEG, SVG, EMF, form data,
    /// text — render the document's real widths. *The one thing worse than not
    /// having this feature is having it follow him into a file he sends a
    /// client.* The engine holds the same line from its side and shipped
    /// deliberately **without** a CLI flag for the same reason.
    ///
    /// Here that rule is not prose. `pdfcer_gui::app::settings`' funnel builds every
    /// `RenderOptions` in the crate and never touches this field;
    /// `render_on_worker` — which serves the canvas and nothing else — is the
    /// one function that assigns it, from this request; and
    /// `pdfcer_gui::app::settings::tests::only_the_canvas_worker_sets_stroke_display`
    /// parses every `.rs` in the crate with `syn` and fails the build if a
    /// second site appears. A grep would not do, for the reason that test's
    /// neighbour already gives: the identifier appears in a dozen doc comments,
    /// including this one, and a syntax tree contains no comments at all.
    ///
    /// It IS a staleness key, unlike [`Self::settings`] beside it, and the
    /// difference is that a settings change drops every cached raster
    /// explicitly while this changes several times a minute during ordinary
    /// reading. See [`RenderKey::stroke_display`].
    ///
    /// A snapshot, like everything else here: the worker may finish after the
    /// operator has flipped the toggle again, and what it must report is the
    /// picture it actually drew.
    pub stroke_display: pdfcer_render::font::StrokeDisplay,
    /// `view.skip_tiny_details`, canvas only; assigned to the options in
    /// `render_on_worker` and nowhere else, like [`Self::stroke_display`].
    pub subpixel_culling: bool,
    /// `view.overprint_preview`, canvas only; assigned to the options in
    /// `render_on_worker` and nowhere else, like [`Self::stroke_display`].
    pub overprint: pdfcer_render::OverprintPreview,
    /// `view.highlight_fields`: the tint behind fillable fields, canvas only,
    /// like [`Self::overprint`]. Never on a print or export render.
    pub field_highlight: Option<pdfcer_render::FieldHighlight>,
    /// The widget under the pointer drawn in its rollover or down look
    /// (`RenderOptions::appearance_states`), canvas only, like
    /// [`Self::overprint`]. Empty on every other render.
    pub appearance_states: Vec<(
        pdfcer_model::object::ObjId,
        pdfcer_annot::annot::AppearanceKind,
    )>,
    /// The Output Preview panel's plates, canvas only, like [`Self::overprint`].
    pub separations: Option<pdfcer_render::SeparationPreview>,
    /// How a picture enlarged past its own pixels is drawn — the canvas's
    /// `PicturePrefs::magnify`. Canvas only, like [`Self::stroke_display`];
    /// not a staleness key, because `adopt_settings` makes every raster stale.
    pub image_magnify: pdfcer_settings::MagnifyFilter,
    /// The operator's configuration, as of the frame this request was built.
    ///
    /// **Five of the thirteen settings change what a rasterization looks
    /// like** — the CMYK intent, the mask resampling filter, the minification
    /// filter, the CMYK JPEG polarity, and what is drawn for an annotation
    /// with no stated appearance state. All five have to travel here. A bare
    /// `RenderOptions::default()` in the worker is correct in isolation and
    /// discards every one of them, which is how a setting comes to be
    /// persisted, shown in a window, edited by the operator — and never read.
    ///
    /// It is **not** a staleness key, and that is a decision. Adding it to
    /// [`RenderKey`] would mean deriving `Hash`/`Eq` over a struct that is
    /// `#[non_exhaustive]` in another crate, and the invalidation it would buy
    /// already happens explicitly: `app::settings_window` moves every page's
    /// epoch and stops this worker the moment a Save is adopted, which is
    /// visible in one place rather than emergent from a key comparison.
    ///
    /// Carried by value so the worker thread owns it. See
    /// `OpenDoc::render_request_for` for why it is cloned rather than shared.
    pub settings: pdfcer_settings::Settings,
    /// The one funnel that turns [`Self::settings`] into render options:
    /// `pdfcer_gui_base::settings::SettingsExt::render_options`. Passed in
    /// because it lives above this crate; the worker calls it on its own
    /// thread.
    pub render_options: fn(&pdfcer_settings::Settings) -> pdfcer_render::RenderOptions,
    /// The operator's optional-content override, or `None` to obey the
    /// document's own default configuration (§8.11.4.3).
    ///
    /// **A complete answer, never a patch.** `pdfcer-render` uses this
    /// *instead of* the document's `/D` configuration rather than merging
    /// with it (core API trap T-12.9), so the caller computes the whole
    /// hidden set — starting from
    /// `pdfcer_annot::annot::optional_content_default_off` — and hands it in.
    /// `None` and `Some(empty)` are therefore different renders: the first
    /// obeys the document, the second shows every layer.
    ///
    /// Not itself a staleness key — [`Self::layers_generation`] is, and its
    /// own docs say why a counter beats comparing the set.
    pub layers: Option<pdfcer_render::LayerVisibility>,
    /// How many times the override above has changed — the fourth staleness
    /// key. See [`RenderKey::layers_generation`].
    pub layers_generation: u64,
    /// Whether to try the graphics card first; [`crate::rendercard::ask`].
    pub card: crate::rendercard::CardAsk,
    /// **The page-space rectangle to rasterize, or `None` for the whole
    /// page.** O24.
    ///
    /// `None` is the whole-page tier: everything at or below the zoom where
    /// the page's raster still fits `MAX_PIXMAP_EDGE`. That is where panning
    /// is free, because the texture does not depend on where the operator is
    /// looking. `Some` is the region tier, chosen by
    /// `pdfcer_gui_render::rasterstrategy::for_page` above that ceiling and recorded on the
    /// document by `canvas::tier`; there the raster stops scaling with the
    /// zoom, and a pan beyond the overscan costs a new one.
    ///
    /// It is a staleness key ([`RenderKey::with_region`]) and not merely an
    /// option. Two rasters of one page at one scale can show different parts
    /// of it, so a cache that could not tell them apart would serve the first
    /// for every position: the operator pans, the picture does not move, and
    /// nothing anywhere reports an error.
    pub region: Option<pdfcer_model::page_tree::Rect>,
}
