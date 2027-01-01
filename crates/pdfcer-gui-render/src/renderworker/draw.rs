//! The worker body: one request drawn, off the UI thread.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-render/renderworker.md`.

use std::time::Instant;

use pdfcer_render::cancel::RenderCancel;
use pdfcer_render::{Diagnostics, RenderError, RenderOptions};

use super::outcome::{Outcome, RefusalReason, RenderRefusal, RenderedPixels};
use super::{RenderKey, RenderRequest};

/// The card's answer before the processor renders: `Err` with the outcome to
/// send when the card takes the page, else the note the processor's raster
/// carries.
fn card_first(
    view: &pdfcer_render::DocumentView<'_>,
    request: &RenderRequest,
    options: &pdfcer_render::RenderOptions,
    cancel: &RenderCancel,
) -> Result<crate::rendercard::CardNote, Outcome> {
    use crate::rendercard::CardNote;
    match crate::rendercard::pack(view, request, options) {
        None => Ok(CardNote::Off),
        Some(Ok(scene)) => Err(Outcome::Scene(Box::new(scene))),
        Some(Err(_)) if cancel.is_cancelled() => Err(Outcome::Cancelled),
        Some(Err(why)) => {
            crate::rendercard::trace_processor(&why);
            Ok(CardNote::Processor(why))
        }
    }
}

/// The options `request` is drawn with.
fn options_for(request: &RenderRequest, cancel: &RenderCancel) -> RenderOptions {
    // Through the funnel, never `RenderOptions::default()`.
    //
    // The request carries `pdfcer_gui_base::settings::SettingsExt::render_options`,
    // the one place that turns the operator's configuration into render
    // options; a `syn` check in `pdfcer_gui::app::settings` fails the build if
    // any other file constructs these itself. A bare `::default()` here is
    // correct in isolation and silently discards the settings that change what
    // a raster looks like.
    //
    // Everything NOT set below keeps whatever the funnel produced: the bundled
    // font environment (reproducible on any machine) and `None` view
    // magnification (the print-correct answer, T-12.8). Each becomes a request
    // field when a surface exists to vary it, not before.
    let mut options = (request.render_options)(&request.settings);
    options.cancel = Some(cancel.clone());
    options.annotations = request.annotations;
    // **The canvas's stroke-width display convention, and the ONE
    // assignment of this field in the whole crate** — O137,
    // `RenderOptions::stroke_display`.
    //
    // This function draws the interactive canvas and nothing else. Print, print
    // preview and every export build their options through the same funnel and
    // never reach this line, so they render the document's REAL widths — which
    // is the constraint the feature was designed around and the one that makes
    // it safe to ship at all. `Actual` is `RenderOptions::default()`'s value, so
    // an export path does not have to remember to say anything.
    //
    // The rule is enforced rather than asserted: see the request field's docs
    // and `pdfcer_gui::app::settings::tests::only_the_canvas_worker_sets_stroke_display`.
    options.stroke_display = request.stroke_display;
    options.subpixel_culling = request.subpixel_culling;
    options.overprint_preview = request.overprint;
    options.field_highlight = request.field_highlight;
    options
        .appearance_states
        .clone_from(&request.appearance_states);
    options.separation_preview = request.separations.clone();
    options.image_magnify = request.image_magnify;
    // Cloned rather than moved because the worker takes the request by
    // reference — a `BTreeSet<ObjId>` per render, against a rasterization
    // measured in seconds. `None` here is not the same as an empty set: it
    // means "obey the document" (T-12.9), and collapsing the two would
    // reveal every layer the document turned off.
    options.layers = request.layers.clone();
    options
}

/// The worker body. Runs on the spawned thread; touches no GUI type.
pub(super) fn render_on_worker(request: &RenderRequest, cancel: &RenderCancel) -> Outcome {
    let options = options_for(request, cancel);
    // `session.view()`, NOT `session.document()` — the view composes the
    // overlay and the staging buffer, so unsaved edits are what gets drawn.
    // The borrow lives and dies inside this function, which is why the
    // request can own the `Arc` and still hand `render_page_with_view` a
    // reference.
    let view = request.session.view();
    let card = match card_first(&view, request, &options, cancel) {
        Ok(note) => note,
        Err(outcome) => return outcome,
    };
    // The clock starts here and nowhere else. Everything above is option
    // assembly and a borrow; everything below is a `match` on the result. What
    // is timed is therefore the rasterization, which is what
    // `RenderedPixels::elapsed` says it is — and the two lines are adjacent so
    // that a future statement inserted between them is visibly inside the
    // measurement rather than accidentally so.
    let started = Instant::now();
    // O24: the region tier. `None` is the whole-page path this shell has
    // always taken; `Some` rasterizes only the rectangle asked for, so the
    // pixmap stops scaling with the zoom.
    //
    // The two calls are deliberately adjacent and share everything above
    // them — the same view, the same options, the same scale, the same clock.
    // A second assembly path for the region case is how the five settings that
    // reach this worker would come to reach only one of them.
    let rendered = match request.region {
        None => pdfcer_render::render_page_with_view(
            &view,
            &request.page,
            request.raster_scale,
            &options,
        ),
        Some(region) => pdfcer_render::render_page_region(
            &view,
            &request.page,
            request.raster_scale,
            region,
            &options,
        ),
    };
    match rendered {
        Ok(rendered) => {
            trace_blend_space(&rendered.diagnostics, request.raster_scale);
            Outcome::Done(Box::new(RenderedPixels {
                pixmap: rendered.pixmap,
                diagnostics: rendered.diagnostics,
                // The key is derived from the request the render was actually
                // run from, so the texture cannot be labelled with anything but
                // the inputs that produced it.
                key: RenderKey::of(request),
                elapsed: started.elapsed(),
                card,
            }))
        }
        Err(e) if cancel.is_cancelled() => {
            // Deliberate abandonment, not a defect. Checking the token
            // rather than matching the error variant keeps this correct
            // if the render gains other early-exit paths.
            let _ = e;
            Outcome::Cancelled
        }
        Err(e) => Outcome::Failed(refusal_of(e, request)),
    }
}

/// The compositing space one raster was drawn in, traced.
fn trace_blend_space(diagnostics: &Diagnostics, scale: f32) {
    // **The compositing space, published per raster.**
    //
    // `pdfcer-render` composites a page with transparency in a
    // subtractive CMYK buffer only while that buffer fits under
    // `MAX_CMYK_BUFFER_BYTES`, and falls back to sRGB above it. So the
    // colours of one page can change with the zoom. Which side of that
    // threshold a given raster landed on is **invisible in a
    // screenshot** and is the single most useful fact about why two
    // renders of one page disagree.
    //
    // It is traced here rather than inferred from the scale, because
    // the ceiling is on the buffer the renderer actually tried to
    // allocate — which for a REGION render is the region's size, not
    // the page's. Deriving it from the zoom would be a second
    // derivation of a rule this shell cannot even read.
    pdfcer_gui_foundation::diag::trace_on_change("raster-blend-space", || {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "cmyk_buffer={} refused={} wrong_space={} spots_flattened={} fields_redrawn={} scale={:.3}",
            diagnostics.cmyk_buffer_engaged,
            diagnostics.cmyk_buffer_refused,
            diagnostics.blends_in_wrong_space,
            diagnostics.cmyk_spots_flattened,
            diagnostics.widgets_redrawn_for_need_appearances,
            scale
        )
    });
}

/// A failed render as the refusal the shell acts on.
fn refusal_of(error: RenderError, request: &RenderRequest) -> RenderRefusal {
    match error {
        // **The renderer's own sentence must not reach the canvas here**,
        // which is why this gets a named arm rather than falling into the
        // pass-through below.
        //
        // The engine raises `RasterizerLimit` when `tiny-skia`'s arithmetic
        // gives out at an extreme scale: it catches that panic at the single
        // `catch_unwind` in `pdfcer-render` and hands back this variant, so the
        // worker thread survives and the event arrives here as an ordinary
        // refusal rather than as a lost thread.
        //
        // The split is deliberate: the **diagnosis is traced** and the
        // **operator gets the actionable half**. The engine's `Display` is a
        // fact about the renderer — *"the rasterizer cannot work at scale
        // 8053069"* — and a man looking at a blank drawing can do nothing with
        // it; `canvas_zoom_past_rasterizer` tells him to zoom out and that his
        // page is undamaged. `panic_message` is `tiny-skia`'s own text and
        // explicitly not a contract, so it is traced and never painted.
        //
        // `scale` is traced because the first failing scale has no order across
        // page geometries: an E-size sheet was measured failing at 284,964
        // where a business card reached 8,053,069. Recording the boundary a
        // real drawing actually met is the only way either side learns where it
        // is.
        RenderError::RasterizerLimit {
            scale,
            panic_message,
        } => {
            pdfcer_gui_foundation::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "raster-limit scale={scale:.1} region={} panic={panic_message}",
                    u8::from(request.region.is_some())
                )
            });
            RenderRefusal::beyond_raster()
        }
        // The engine's `Display` carries two raw pixel counts, a fact about a
        // pixmap and no instruction, and the shell must learn a zoom ceiling
        // from this refusal. `pdfcer_gui::app::settle`'s `fill_strip` asks
        // first whether an order can be filled, so nothing should reach this
        // arm; it is the net under that.
        RenderError::BadRasterSize { width, height } => {
            pdfcer_gui_foundation::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                format!(
                    "bad-raster-size px={width}x{height} page={} scale={:.1} region={}",
                    request.page_index,
                    request.raster_scale,
                    u8::from(request.region.is_some())
                )
            });
            bad_raster_size(width, height)
        }
        // The pass-through. Repeating the engine is the honest answer for
        // everything this shell has nothing better to say about — a content
        // stream that would not decode names the thing that would not decode,
        // and no sentence written here could.
        e => RenderRefusal::other(RefusalReason::Engine(e.to_string())),
    }
}

/// Which wall a [`RenderError::BadRasterSize`] hit, from its two numbers.
///
/// Empty and too large are opposite facts under one variant. An empty pixmap
/// comes from a degenerate page box or a very SMALL scale, so learning it as a
/// magnification limit would have [`crate::rasterceiling::RasterCeiling`] pin
/// the zoom near zero. The predicates are the engine's own size guard,
/// including `>` and not `>=`: a pixmap exactly `MAX_PIXMAP_EDGE` across is
/// allowed. Neither half means a reason this shell does not know, which is not
/// evidence about magnification and keeps the engine's sentence.
fn bad_raster_size(width: u32, height: u32) -> RenderRefusal {
    if width == 0 || height == 0 {
        RenderRefusal::other(RefusalReason::NoArea)
    } else if width > pdfcer_render::MAX_PIXMAP_EDGE || height > pdfcer_render::MAX_PIXMAP_EDGE {
        RenderRefusal::beyond_raster()
    } else {
        RenderRefusal::other(RefusalReason::Engine(
            RenderError::BadRasterSize { width, height }.to_string(),
        ))
    }
}
