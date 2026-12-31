//! # `canvas::zoom` — the anchor rule, decided once, and the five paths that route through it
//!
//! ## The rule
//!
//! > **A zoom holds one page point still, and that point is where the operator
//! > is looking: the pointer when it is over the canvas, the centre of the
//! > viewport when it is not. A zoom that *frames* something — a selection, a
//! > marquee'd region — holds that thing's centre still, at the centre of the
//! > viewport.**
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/zoom.md`.

use egui::{Context, Pos2, Rect};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewframe::{HeldPoint, ZoomAnchor};
use pdfcer_gui_foundation::pagespace::{PagePt, PageRect, PageVec};
use pdfcer_gui_prefs::fit::{FitMode, fit_scale};

/// `egui::Memory` key for the last drawn frame's canvas geometry.
const FRAME_MEMORY_KEY: &str = "pdfcer-canvas-frame"; // ui-text-exempt: internal memory id, never displayed

/// `egui::Memory` key for the one-shot marquee-zoom arming flag.
const REGION_MEMORY_KEY: &str = "pdfcer-canvas-zoom-region"; // ui-text-exempt: internal memory id, never displayed

/// `egui::Memory` key for "a pending anchor has already waited one frame".
const WAITED_MEMORY_KEY: &str = "pdfcer-canvas-anchor-waited"; // ui-text-exempt: internal memory id, never displayed

/// The smallest region, in canvas units, that a zoom-to-rect will fit.
pub const MIN_REGION_EXTENT: f64 = 8.0;

// ---------------------------------------------------------------------------
// The frame record
// ---------------------------------------------------------------------------

/// The geometry the last drawn canvas frame settled on — everything an entry
/// point outside the canvas needs in order to describe a zoom.
#[derive(Debug, Clone, Copy)]
pub struct CanvasFrame {
    /// The frame's screen ⟷ canvas map — used here only to convert a pointer
    /// or a viewport centre into canvas space, which is the one conversion
    /// this module performs and the reason it does not hold a zoom of its own.
    pub map: PageMapping,
    /// The page's extent in canvas units, `/Rotate` applied.
    pub extent: (f32, f32),
    /// The page's drawn size in logical points — `extent × zoom`.
    pub display: (f64, f64),
    /// The scroll viewport's **size**, exactly as the wheel path measures it
    /// (`ui.available_size()` inside the scroll area). This is the number the
    /// centring margin in [`pdfcer_gui_base::viewgeometry`] is derived against, so
    /// it must be the same measurement or the margin will disagree with the
    /// one the frame actually drew.
    pub viewport: (f64, f64),
    /// The scroll viewport's **rect in screen coordinates** — a different
    /// question from `viewport`, and both are needed: this one answers *"is
    /// the pointer over the canvas, and where is the middle of what is on
    /// screen?"*, which is a position, while `viewport` answers *"how much
    /// room is there?"*, which is a size.
    pub viewport_rect: Rect,
    /// The scroll offset the frame settled on.
    pub offset: (f64, f64),
    /// **The page every other field here describes** — `canvas::show`'s
    /// acting page for the frame this record was written on.
    ///
    /// Under a continuous mode `map`, `extent`, `display` and `offset` are
    /// all about one page of a strip, and an anchor built from them is only
    /// meaningful against that same page. Carrying the index is what lets the
    /// canvas convert the solve's answer back through the **right** page's
    /// origin a frame later, when the current page may have moved on. See
    /// [`pdfcer_gui_base::viewer::ZoomAnchor::page`].
    pub page: usize,
    /// **The OUTER viewport** — `ui.available_size()` measured *before* the
    /// scroll area — as against [`Self::viewport`], which is the size inside
    /// it. `OPERATOR_REQUESTS.md` O78.
    ///
    /// # Why both, and why the difference is not a rounding error
    ///
    /// A scroll bar takes real width. `canvas::fit` measures where the centred
    /// page point was against the frame this record describes, and places it
    /// against the frame being laid out — and the frame being laid out only
    /// knows the **outer** size at that moment, because its scroll area has not
    /// been built yet. Measuring "before" against the inner size and placing
    /// "after" against the outer would land the centre about half a scroll
    /// bar's width off, systematically, and only when a bar is showing — which
    /// is exactly the shape of defect nobody reports and everybody notices.
    ///
    /// ⇒ Two fields, one question each: `viewport` is *how much room the
    /// content had*, this is *how much room the canvas had*. The centre rule
    /// uses this one at both ends.
    ///
    ///
    /// The canvas's scroll bars became solid (`canvas::present::scroll_style`),
    /// and a solid bar takes real width — the situation the paragraph above
    /// was written for and, with egui's floating default allocating **zero**,
    /// had never actually met. On the first build where it did, the frame was
    /// recorded against the inner size, the centre was measured against this
    /// outer one, and the page **crept 7 px per frame** — half the 14 pt bar
    /// allocation — until it left the screen. Measured on a driven run.
    ///
    /// The repair was not to choose between the two but to make the question
    /// go away: `canvas::present` now measures ONE viewport, `inner_avail =
    /// available − allocated_width()`, before the scroll area is built, and
    /// derives the fit viewport, `vp`, and therefore this field from it — so
    /// `outer == viewport` on every frame, and every margin term in
    /// `geometry` is derived against the room the content actually got.
    /// The field is kept, with its history, so the next reader who finds two
    /// names for one number knows it was once two numbers and why it is not.
    pub outer: (f64, f64),
}

/// Record this frame's canvas geometry. Called once, at the end of
/// [`crate::show`].
pub fn remember_frame(ctx: &Context, frame: CanvasFrame) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(FRAME_MEMORY_KEY), frame));
}

/// The last drawn frame's canvas geometry, or `None` before the canvas has
/// ever drawn a page.
#[must_use]
pub fn last_frame(ctx: &Context) -> Option<CanvasFrame> {
    ctx.data(|d| d.get_temp::<CanvasFrame>(egui::Id::new(FRAME_MEMORY_KEY)))
}

// ---------------------------------------------------------------------------
// The rule
// ---------------------------------------------------------------------------

/// How far, in screen points, a held page point may sit from the pointer and
/// still be the point the pointer is on.
const HELD_SLACK: f32 = 1.0;

/// The screen point a zoom holds: the pointer while it is over the canvas,
/// otherwise the middle of the viewport — never the page's corner, which is
/// what holding nothing amounts to.
#[must_use]
pub fn held_screen_point(pointer: Option<Pos2>, frame: &CanvasFrame) -> Pos2 {
    pointer
        .filter(|p| frame.viewport_rect.contains(*p))
        .unwrap_or_else(|| frame.viewport_rect.center())
}

/// Keep page point `at` where the screen point `screen` is.
#[must_use]
pub fn hold(at: PagePt, screen: Pos2, frame: &CanvasFrame) -> ZoomAnchor {
    ZoomAnchor {
        at,
        screen: PageVec::from(screen - frame.viewport_rect.min).tuple(),
        zoom_before: frame.map.zoom(),
        page: frame.page,
    }
}

/// Put page point `at` in the middle of the viewport.
#[must_use]
pub fn place_centred(at: PagePt, frame: &CanvasFrame) -> ZoomAnchor {
    hold(at, frame.viewport_rect.center(), frame)
}

/// What to do with a pending anchor this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorStep {
    /// The zoom has not landed yet: keep the anchor for the next frame.
    Hold,
    /// The zoom landed: place the view.
    Solve,
    /// The zoom never landed — it was already at a limit. Drop the anchor, or
    /// the next unrelated zoom would spend it.
    Drop,
}

/// Decide [`AnchorStep`] from the zoom now, and whether the anchor has already
/// waited a frame.
#[must_use]
pub fn anchor_step(anchor: &ZoomAnchor, zoom_now: f32, waited: bool) -> AnchorStep {
    #[allow(
        clippy::float_cmp,
        reason = "the same stored value unless the zoom moved" // ui-text-exempt: clippy lint justification, never displayed
    )]
    let moved = zoom_now != anchor.zoom_before;
    if moved {
        AnchorStep::Solve
    } else if waited {
        AnchorStep::Drop
    } else {
        AnchorStep::Hold
    }
}

/// Take the pending anchor if its zoom has landed.
pub fn consume_anchor(ctx: &Context, doc: &mut OpenDoc) -> Option<ZoomAnchor> {
    let anchor = doc.frame.zoom_anchor?;
    let waited_id = egui::Id::new(WAITED_MEMORY_KEY);
    let waited = ctx.data(|d| d.get_temp::<bool>(waited_id).unwrap_or(false));
    let step = anchor_step(&anchor, doc.view.zoom, waited);
    let hold = step == AnchorStep::Hold;
    ctx.data_mut(|d| d.insert_temp(waited_id, hold));
    if !hold {
        doc.frame.zoom_anchor = None;
    }
    (step == AnchorStep::Solve).then_some(anchor)
}

// ---------------------------------------------------------------------------
// Entry points — the discrete commands
// ---------------------------------------------------------------------------

/// Which discrete zoom a command asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ZoomStep {
    /// The next ladder rung up — the status bar's `+`, and `Ctrl` `+`.
    ///
    In,
    /// The next ladder rung down — the status bar's `−`, and `Ctrl` `-`. Its
    /// twin above carries the note about the name.
    Out,
    /// One PDF point per screen point — `view.zoom_actual`, Ctrl+0.
    ActualSize,
    /// An exact factor, for a zoom picker.
    To(f32),
}

impl ZoomStep {
    /// The action this step raises.
    #[must_use]
    pub fn action(self) -> Action {
        match self {
            Self::In => Action::ZoomIn,
            Self::Out => Action::ZoomOut,
            Self::ActualSize => Action::ZoomTo(1.0),
            Self::To(zoom) => Action::ZoomTo(zoom),
        }
    }
}

/// The page point a zoom about `pointer` keeps still: the one the last zoom
/// held while the pointer has not moved off it, otherwise the one under it now.
/// Read it from the screen every step and the steps' rounding would add up.
pub(crate) fn held_page_point(
    held: Option<HeldPoint>,
    pointer: Pos2,
    page: usize,
    map: &PageMapping,
) -> PagePt {
    held.filter(|h| {
        h.page == page
            && h.pointer == pointer
            && map.to_screen(h.at).distance(pointer) <= HELD_SLACK
    })
    .map_or_else(|| map.to_page(pointer), |h| h.at)
}

/// Arm the anchor for a discrete zoom that is about to be raised.
pub fn arm_anchor(ctx: &Context, doc: &mut OpenDoc) {
    let Some(frame) = last_frame(ctx) else {
        return;
    };
    let pointer = held_screen_point(ctx.pointer_latest_pos(), &frame);
    let at = held_page_point(doc.frame.zoom_held, pointer, frame.page, &frame.map);
    doc.frame.zoom_held = Some(HeldPoint {
        pointer,
        at,
        page: frame.page,
    });
    doc.frame.zoom_anchor = Some(hold(at, pointer, &frame));
}

/// Whether an action is a **discrete** zoom — one that arrives in one piece
/// and therefore wants an anchor.
#[must_use]
pub fn is_discrete_zoom(action: &Action) -> bool {
    matches!(action, Action::ZoomIn | Action::ZoomOut | Action::ZoomTo(_))
}

/// **Arm the anchor for any discrete zoom in `actions`.** The one-line
/// integration point, and the one to prefer.
pub fn arm_for_actions(ctx: &Context, doc: &mut OpenDoc, actions: &[Action]) {
    if doc.frame.zoom_anchor.is_none() && actions.iter().any(is_discrete_zoom) {
        arm_anchor(ctx, doc);
    }
}

/// **Zoom in / out / actual size, anchored.** The explicit alternative to
/// [`arm_for_actions`], for a caller that would rather say so at the call
/// site than rely on a funnel.
pub fn zoom_step(ctx: &Context, doc: &mut OpenDoc, step: ZoomStep, actions: &mut Vec<Action>) {
    arm_anchor(ctx, doc);
    actions.push(step.action());
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("canvas-zoom step={step:?} from={:.4}", doc.view.zoom)
    });
}

/// **A modified wheel notch, turned into an anchored zoom** — the body of the
/// Ctrl+wheel gesture, with the hover gate left to the caller.
pub fn wheel_step(ctx: &Context, doc: &mut OpenDoc, actions: &mut Vec<Action>) {
    let factor = ctx.input(|i| i.zoom_delta());
    if (factor - 1.0).abs() <= f32::EPSILON {
        return;
    }
    //
    //
    arm_anchor(ctx, doc);
    actions.push(Action::ZoomBy(factor));
}

// ---------------------------------------------------------------------------
// Entry points — the framing commands
// ---------------------------------------------------------------------------

/// What a framing zoom did, or why it did not.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ZoomOutcome {
    /// The view was moved.
    Zoomed {
        /// The scale that would have fitted the region exactly.
        requested: f32,
        /// The scale actually pinned, after [`pdfcer_gui_base::viewer::clamp_zoom`] applied the
        /// per-page raster ceiling. Equal to `requested` unless the ceiling or
        /// the floor bit.
        applied: f32,
    },
    /// **The selection has no resolvable bounds**, so there is nothing to
    /// frame. Raised when nothing is selected, and equally when something *is*
    /// selected but lies on another page or no longer resolves against the
    /// current decomposition — from the operator's side those are one
    /// situation: *"there is nothing on screen for this command to act on."*
    NoBounds,
    /// The canvas has not drawn yet, so there is no viewport to frame
    /// anything into. Distinct from [`Self::NoBounds`] because the operator's
    /// remedy is different and because a harness reading the trace is entitled
    /// to know which happened.
    NoCanvas,
}

impl ZoomOutcome {
    /// Whether the per-page raster ceiling (or the floor) changed the answer.
    pub fn ceiling_changed_the_answer(self) -> bool {
        match self {
            Self::Zoomed { requested, applied } => (requested - applied).abs() > 1e-4,
            Self::NoBounds | Self::NoCanvas => false,
        }
    }
}

/// Grow a region to [`MIN_REGION_EXTENT`] on each axis, about its own centre.
#[must_use]
pub fn framed_region(rect: PageRect) -> PageRect {
    if !rect.is_finite() {
        return rect;
    }
    let rect = PageRect::from_two_pos(rect.min, rect.max);
    let pad = |extent: f64| ((MIN_REGION_EXTENT - extent) / 2.0).max(0.0);
    rect.expand2(PageVec::new(pad(rect.width()), pad(rect.height())))
}

/// A framing zoom, decided in full — **without a document, so it is testable
/// without one.**
#[derive(Debug, Clone, Copy)]
pub struct FramingPlan {
    /// What the operator asked for and what the page's raster ceiling allowed.
    pub outcome: ZoomOutcome,
    /// The anchor that will centre the region once the zoom lands.
    pub anchor: ZoomAnchor,
}

/// Decide a framing zoom: the scale that fits `region`, the scale the page's
/// raster ceiling actually permits, and the anchor that centres it.
#[must_use]
pub fn plan_framing(
    frame: &CanvasFrame,
    region: PageRect,
    margin: f32,
    pixels_per_point: f32,
    // O218: the operator's View ▸ Render ▸ Quality. It belongs beside
    // `pixels_per_point` and not somewhere else, because the two are the two
    // halves of `viewer::raster_density` — a ceiling derived from one without
    // the other is wrong by the multiplier, which on Sharper is 1.5× and hands
    // the engine a pixmap it refuses.
    quality: pdfcer_gui_prefs::prefs::RenderQuality,
    // O24: the operator's configured maximum, as a percentage. Threaded
    // rather than read from a global for the same reason `pixels_per_point`
    // is — this function stays pure with respect to egui and to app state,
    // which is what keeps it reviewable and unit-testable.
    max_zoom_percent: f32,
    // O186: the raster ceiling this page has already been measured to have,
    // as a raster SCALE, or `None` if it has never refused a render — which is
    // the answer for every page of every document until one does.
    //
    // Threaded for the same reason `max_zoom_percent` is, and the purity it
    // preserves is load-bearing here rather than stylistic: the caller
    // ([`frame_rect`]) holds the `OpenDoc` and can ask
    // `RasterCeiling::for_page` the page-and-epoch question, and this function
    // could not — it is given a `CanvasFrame`, which knows a page's extent and
    // not its index.
    learned_raster_scale: Option<f32>,
) -> FramingPlan {
    let region = framed_region(region);
    let room = frame.viewport_rect.size();
    let viewport = ((room.x - margin).max(1.0), (room.y - margin).max(1.0));
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a size on the page, for a zoom that is f32" // ui-text-exempt: clippy lint justification, never displayed
    )]
    let size = (region.width() as f32, region.height() as f32);
    let requested = fit_scale(size, viewport, FitMode::Page);
    // The ceiling is recomputed here rather than read from anywhere: it is a
    // function of this page and this display density, both of which are known,
    // and caching it would be a second copy of a number `app::actions` also
    // derives per action.
    let applied = pdfcer_gui_base::viewer::clamp_zoom(
        requested,
        pdfcer_gui_base::viewer::zoom_ceiling(
            frame.extent,
            pixels_per_point,
            quality,
            max_zoom_percent,
            learned_raster_scale,
        ),
    );
    FramingPlan {
        outcome: ZoomOutcome::Zoomed { requested, applied },
        anchor: place_centred(region.center(), frame),
    }
}

/// **Zoom so a canvas-space region fills the viewport, centred.** The shared
/// verb behind both marquee-zoom and zoom-to-selection.
pub fn zoom_to_rect(
    ctx: &Context,
    doc: &mut OpenDoc,
    region: PageRect,
    margin: f32,
    // O24: the operator's configured maximum, threaded to `plan_framing`.
    max_zoom_percent: f32,
    actions: &mut Vec<Action>,
) -> ZoomOutcome {
    // ui-text-exempt: trace field value, never displayed
    trace_outcome(
        "rect",
        frame_rect(ctx, doc, region, margin, max_zoom_percent, actions),
    )
}

/// Apply a [`FramingPlan`] to the document — the body both framing verbs
/// share, minus the trace, so that each of them reports itself under its own
/// name and a harness can tell which command ran.
fn frame_rect(
    ctx: &Context,
    doc: &mut OpenDoc,
    region: PageRect,
    margin: f32,
    // O24: the operator's configured maximum, threaded to `plan_framing`.
    max_zoom_percent: f32,
    actions: &mut Vec<Action>,
) -> ZoomOutcome {
    let Some(frame) = last_frame(ctx) else {
        return ZoomOutcome::NoCanvas;
    };
    // O186. Resolved here because this is the first frame in the call chain
    // that holds the document: `plan_framing` below is deliberately pure and
    // `zoom_ceiling` below that is deliberately ignorant of page identity, so
    // the page-and-epoch question can only be asked at this level.
    //
    // It matters that a FRAMING zoom is capped too, and not only the ladder.
    // "Zoom to selection" on a small object is the single easiest way to ask
    // for an enormous magnification in one gesture — no wheel notches, no
    // typing a percentage — which makes it the most likely route to the wall,
    // and it was the route a driven check found first.
    let learned = doc.raster_ceiling.for_page(
        doc.view.page_index,
        doc.page_epochs.get(doc.view.page_index),
    );
    // `plan_framing` works per user-space unit, so the operator's maximum
    // magnification is scaled into it; `ZoomTo` takes a magnification back.
    let unit = doc.current_unit();
    let plan = plan_framing(
        &frame,
        region,
        margin,
        ctx.pixels_per_point(),
        doc.prefs.render_quality,
        max_zoom_percent * unit,
        learned,
    );
    doc.frame.zoom_anchor = Some(plan.anchor);
    if let ZoomOutcome::Zoomed { applied, .. } = plan.outcome {
        actions.push(Action::ZoomTo(applied / unit));
    }
    plan.outcome
}

/// **Zoom to the selection.** The entry point `view.zoom_selection` calls.
pub fn zoom_to_selection(
    ctx: &Context,
    doc: &mut OpenDoc,
    margin: f32,
    // O24: the operator's configured maximum, threaded to `plan_framing`.
    max_zoom_percent: f32,
    actions: &mut Vec<Action>,
) -> ZoomOutcome {
    let Some(bounds) = doc.selection.outline_union() else {
        // ui-text-exempt: trace field value, never displayed
        return trace_outcome("selection", ZoomOutcome::NoBounds);
    };
    let outcome = frame_rect(ctx, doc, bounds, margin, max_zoom_percent, actions);
    // ui-text-exempt: trace field value, never displayed
    trace_outcome("selection", outcome)
}

/// Whether [`zoom_to_selection`] would have anything to do — **the condition a
/// `view.zoom_selection` command must be bound to**, so the control greys out
/// instead of no-opping.
#[must_use]
pub fn can_zoom_to_selection(doc: &OpenDoc) -> bool {
    doc.selection.outline_union().is_some()
}

// ---------------------------------------------------------------------------
// Marquee zoom — the one-shot arming
// ---------------------------------------------------------------------------

/// Arm the next primary drag on the canvas to **zoom to the region it
/// encloses** instead of selecting what it encloses. The entry point
/// `view.zoom_region` calls.
pub fn arm_region_zoom(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(REGION_MEMORY_KEY), true));
}

/// Whether the next marquee will zoom. Read by the canvas at **press** time
/// and by a ribbon toggle that wants to render itself as armed.
#[must_use]
pub fn region_zoom_armed(ctx: &Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::new(REGION_MEMORY_KEY))
            .unwrap_or(false)
    })
}

/// Disarm the marquee zoom, returning whether it had been armed.
pub fn disarm_region_zoom(ctx: &Context) -> bool {
    let was = region_zoom_armed(ctx);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(REGION_MEMORY_KEY), false));
    was
}

/// Report a framing zoom on the `PDFCER_DIAG` channel and hand the outcome
/// back.
fn trace_outcome(to: &str, outcome: ZoomOutcome) -> ZoomOutcome {
    pdfcer_gui_base::diag::trace(|| match outcome {
        ZoomOutcome::Zoomed { requested, applied } => format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "canvas-zoom to={to} requested={requested:.4} applied={applied:.4} clamped={}",
            outcome.ceiling_changed_the_answer()
        ),
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        ZoomOutcome::NoBounds => format!("canvas-zoom to={to} declined=no-bounds"),
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        ZoomOutcome::NoCanvas => format!("canvas-zoom to={to} declined=no-canvas"),
    });
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::vec2;
    use pdfcer_gui_base::viewer;
    use pdfcer_gui_base::viewgeometry as geometry;
    use pdfcer_gui_foundation::pagespace::page_pt;

    /// A 200×300 page drawn at `zoom`, with its top-left at a non-zero screen
    /// position inside a 400×400 viewport — an origin a bug could show up in.
    fn frame(zoom: f32) -> CanvasFrame {
        let extent = (200.0_f32, 300.0_f32);
        let z = f64::from(zoom);
        let display = (200.0 * z, 300.0 * z);
        let image_rect =
            Rect::from_min_size(Pos2::new(37.0, 11.0), vec2(extent.0, extent.1) * zoom);
        CanvasFrame {
            map: PageMapping::new(image_rect, extent, zoom),
            extent,
            display,
            viewport: (400.0, 400.0),
            // No scroll bar in a test world, so the outer and inner sizes
            // agree. See `CanvasFrame::outer` for when they do not.
            outer: (400.0, 400.0),
            viewport_rect: Rect::from_min_size(Pos2::new(20.0, 5.0), vec2(400.0, 400.0)),
            offset: (0.0, 0.0),
            // The single-page world every test in here builds: one page,
            // at the strip origin. See `ZoomAnchor::page`.
            page: 0,
        }
    }

    // ---- the rule -----------------------------------------------------

    /// **The pointer wins when it is over the canvas.**
    #[test]
    fn a_pointer_over_the_canvas_is_the_anchor() {
        let f = frame(2.0);
        // 137,111 on screen is (137-37)/2, (111-11)/2 = 50,50 in canvas space.
        let p = f
            .map
            .to_page(held_screen_point(Some(Pos2::new(137.0, 111.0)), &f));
        assert!(
            (p.x - 50.0).abs() < 1e-3 && (p.y - 50.0).abs() < 1e-3,
            "{p:?}"
        );
    }

    /// **A pointer that is not over the canvas falls back to the viewport
    /// centre — never to the page's top-left**, which is the defect this rule
    /// replaces.
    #[test]
    fn a_pointer_elsewhere_falls_back_to_the_viewport_centre_not_the_origin() {
        let f = frame(2.0);
        let centre = f.map.to_page(f.viewport_rect.center());
        for pointer in [
            None,
            // Over the ribbon, above the canvas.
            Some(Pos2::new(200.0, -400.0)),
            // Over a dock, to the right of it.
            Some(Pos2::new(5_000.0, 100.0)),
        ] {
            let p = f.map.to_page(held_screen_point(pointer, &f));
            assert!(
                (p.x - centre.x).abs() < 1e-3 && (p.y - centre.y).abs() < 1e-3,
                "{pointer:?} anchored at {p:?}, expected the viewport centre {centre:?}"
            );
            assert!(
                p != PagePt::ZERO,
                "the page's top-left is the behaviour being replaced, not a fallback"
            );
        }
    }

    // ---- the handshake -------------------------------------------------

    /// **An anchor armed before the zoom action is applied survives the
    /// frame it was armed on** — the gate without which every discrete zoom
    /// command silently does nothing.
    #[test]
    fn an_anchor_waits_for_the_zoom_to_land_and_is_then_solved() {
        let f = frame(1.0);
        let anchor = hold(page_pt(100.0, 150.0), Pos2::new(120.0, 100.0), &f);
        // Frame it was armed on: the action has not been applied, so the page
        // is still the same size.
        assert_eq!(anchor_step(&anchor, 1.0, false), AnchorStep::Hold);
        // The next frame: the zoom landed.
        assert_eq!(anchor_step(&anchor, 2.0, true), AnchorStep::Solve);
    }

    /// **A zoom that never landed drops its anchor** rather than leaving it
    /// pending to be spent on an unrelated layout change frames later.
    #[test]
    fn an_anchor_whose_zoom_never_landed_is_dropped_after_one_frame() {
        let f = frame(1.0);
        let anchor = hold(page_pt(100.0, 150.0), Pos2::new(120.0, 100.0), &f);
        assert_eq!(anchor_step(&anchor, 1.0, false), AnchorStep::Hold);
        assert_eq!(anchor_step(&anchor, 1.0, true), AnchorStep::Drop);
    }

    /// The wheel's anchor is solved on the very next frame with no grace
    /// needed, because it is armed at the *end* of a frame whose zoom action
    /// is applied immediately after.
    #[test]
    fn the_wheel_path_still_solves_on_the_next_frame() {
        let f = frame(1.0);
        let anchor = hold(page_pt(150.0, 225.0), Pos2::new(120.0, 100.0), &f);
        assert_eq!(anchor_step(&anchor, 1.5, false), AnchorStep::Solve);
    }

    // ---- framing --------------------------------------------------------

    /// Where the scroll area puts `anchor`'s page point once the page is drawn
    /// at `zoom`, with the offset it takes, for a one-page strip.
    fn landed(anchor: &ZoomAnchor, f: &CanvasFrame, zoom: f64) -> ((f64, f64), PageVec) {
        let size = PageVec::new(200.0, 300.0) * zoom;
        let strip = crate::scrollpos::StripFrame {
            current: 0,
            current_min: PagePt::ZERO,
            size,
            vp: f.viewport.into(),
            overhang: PageVec::ZERO,
            zoom,
        };
        let page = PageRect::from_min_size(PagePt::ZERO, size);
        let offset = crate::scrollpos::holding(&strip, page, anchor.at, anchor.screen);
        let at = |at: f64, size: f64, vp: f64, offset: f64| {
            at * zoom - geometry::scroll_to_strip(offset, size, vp, 0.0)
        };
        (
            (
                at(anchor.at.x, size.x, f.viewport.0, offset.x),
                at(anchor.at.y, size.y, f.viewport.1, offset.y),
            ),
            offset,
        )
    }

    /// A framing anchor lands its point at the centre of the viewport, at the
    /// scale that was granted — for a region near the middle of the page and
    /// for one hard against its corner, which the pasteboard makes room for.
    #[test]
    fn framing_puts_the_regions_centre_in_the_middle_of_the_viewport() {
        let f = frame(1.0);
        for region in [
            PageRect::from_min_max(page_pt(80.0, 120.0), page_pt(120.0, 180.0)),
            PageRect::from_min_max(PagePt::ZERO, page_pt(40.0, 60.0)),
        ] {
            let anchor = place_centred(region.center(), &f);
            let (landed, offset) = landed(&anchor, &f, 4.0);
            assert!(
                (landed.0 - f.viewport.0 / 2.0).abs() < 0.01
                    && (landed.1 - f.viewport.1 / 2.0).abs() < 0.01,
                "the centre of {region:?} landed at {landed:?}"
            );
            let end = (
                geometry::content_extent(800.0, f.viewport.0, 0.0) - f.viewport.0,
                geometry::content_extent(1200.0, f.viewport.1, 0.0) - f.viewport.1,
            );
            assert!(
                (0.0..=end.0).contains(&offset.x) && (0.0..=end.1).contains(&offset.y),
                "{offset:?} is outside the content"
            );
        }
    }

    /// A one-pixel marquee and a zero-height selection are both grown to
    /// something fittable, about their own centre.
    #[test]
    fn a_degenerate_region_is_grown_about_its_own_centre() {
        let hairline = PageRect::from_min_max(page_pt(100.0, 200.0), page_pt(300.0, 200.0));
        let grown = framed_region(hairline);
        assert!((grown.height() - MIN_REGION_EXTENT).abs() < 1e-4);
        assert!(
            (grown.width() - 200.0).abs() < 1e-4,
            "the wide axis is untouched"
        );
        assert!(
            (grown.center().y - 200.0).abs() < 1e-4,
            "and it stays centred"
        );

        let speck = PageRect::from_min_max(page_pt(10.0, 10.0), page_pt(10.0, 10.0));
        let grown = framed_region(speck);
        assert!((grown.width() - MIN_REGION_EXTENT).abs() < 1e-4);
        assert!((grown.height() - MIN_REGION_EXTENT).abs() < 1e-4);
    }

    /// A marquee dragged up-and-left frames the same region as one dragged
    /// down-and-right. Without the normalisation the negative extents make
    /// `fit_scale` fall back to actual size and the command looks broken in
    /// exactly two of its four directions.
    #[test]
    fn a_backwards_marquee_frames_the_same_region() {
        let forwards = PageRect::from_min_max(page_pt(10.0, 20.0), page_pt(110.0, 220.0));
        let backwards = PageRect::from_two_pos(page_pt(110.0, 220.0), page_pt(10.0, 20.0));
        assert_eq!(framed_region(forwards), framed_region(backwards));
    }

    /// **The ceiling is reported, not hidden.** A region small enough to ask
    /// for more magnification than the page's raster allows still zooms — to
    /// the ceiling — and says that the answer was changed.
    #[test]
    fn a_region_past_the_raster_ceiling_reports_that_it_was_clamped() {
        let clamped = ZoomOutcome::Zoomed {
            requested: 40.0,
            applied: viewer::MAX_ZOOM,
        };
        assert!(clamped.ceiling_changed_the_answer());
        let granted = ZoomOutcome::Zoomed {
            requested: 2.0,
            applied: 2.0,
        };
        assert!(!granted.ceiling_changed_the_answer());
        assert!(!ZoomOutcome::NoBounds.ceiling_changed_the_answer());
    }

    // ---- arming ---------------------------------------------------------

    /// The marquee zoom arms, reports itself armed, and disarms once —
    /// reporting on the way out whether it had been armed, which is what lets
    /// Escape spend itself on exactly one thing.
    #[test]
    fn the_region_zoom_arms_once_and_disarms_once() {
        let ctx = Context::default();
        assert!(!region_zoom_armed(&ctx));
        assert!(
            !disarm_region_zoom(&ctx),
            "disarming an idle canvas retires nothing"
        );
        arm_region_zoom(&ctx);
        assert!(region_zoom_armed(&ctx));
        assert!(disarm_region_zoom(&ctx));
        assert!(!region_zoom_armed(&ctx));
    }

    /// The frame record round-trips, and is absent before the canvas has ever
    /// drawn — the state every entry point declines on rather than guessing.
    #[test]
    fn the_frame_record_is_absent_until_the_canvas_has_drawn() {
        let ctx = Context::default();
        assert!(last_frame(&ctx).is_none());
        remember_frame(&ctx, frame(1.5));
        let back = last_frame(&ctx).expect("the frame was just recorded");
        assert_eq!(back.extent, (200.0, 300.0));
        assert!((back.display.0 - 300.0).abs() < 1e-4);
    }

    /// **Every discrete zoom is recognised, and the wheel is not.**
    #[test]
    fn the_discrete_zooms_are_recognised_and_the_wheel_is_not() {
        assert!(is_discrete_zoom(&Action::ZoomIn));
        assert!(is_discrete_zoom(&Action::ZoomOut));
        assert!(is_discrete_zoom(&Action::ZoomTo(1.0)));
        assert!(
            !is_discrete_zoom(&Action::ZoomBy(1.1)),
            "the wheel arms its own anchor from the pointer it can see"
        );
        assert!(!is_discrete_zoom(&Action::NextPage));
        assert!(
            !is_discrete_zoom(&Action::Fit(FitMode::Page)),
            "a fit mode re-derives from the viewport and centres by construction"
        );
    }

    /// **The bounds a zoom-to-selection needs come from the selection layer,
    /// and an empty selection has none** — the input side of the decline,
    /// asserted where it can be asserted without a document.
    #[test]
    fn an_empty_selection_offers_no_bounds_to_frame() {
        use pdfcer_gui_base::selectionstate::SelectionState;
        assert!(SelectionState::default().outline_union().is_none());
    }

    /// A region far smaller than the page asks for more magnification than the
    /// raster ceiling allows, and the plan carries **both** numbers: the
    /// requested scale and the one that will be pinned.
    #[test]
    fn a_plan_past_the_ceiling_carries_the_clamped_scale_as_well_as_the_asked_one() {
        let f = frame(1.0);
        let plan = plan_framing(
            &f,
            PageRect::from_min_max(page_pt(50.0, 50.0), page_pt(51.0, 51.0)),
            16.0,
            1.0,
            pdfcer_gui_prefs::prefs::RenderQuality::Normal,
            viewer::MAX_ZOOM * 100.0,
            None,
        );
        match plan.outcome {
            ZoomOutcome::Zoomed { requested, applied } => {
                assert!(requested > viewer::MAX_ZOOM, "the ask must be over-range");
                assert!(applied <= viewer::MAX_ZOOM, "the answer must not be");
            }
            other => panic!("a real region must produce a zoom, got {other:?}"),
        }
        assert!(plan.outcome.ceiling_changed_the_answer());
    }

    /// A region the page can actually fit is granted exactly, and the ceiling
    /// reports nothing — the other direction, without which the test above
    /// would pass on a build that clamped everything.
    #[test]
    fn a_plan_within_the_ceiling_is_granted_exactly() {
        let f = frame(1.0);
        // Half the page wide: (400-16)/100 = 3.84, well inside MAX_ZOOM.
        let plan = plan_framing(
            &f,
            PageRect::from_min_max(page_pt(0.0, 0.0), page_pt(100.0, 150.0)),
            16.0,
            1.0,
            pdfcer_gui_prefs::prefs::RenderQuality::Normal,
            pdfcer_gui_prefs::prefs::DEFAULT_MAX_ZOOM_PERCENT,
            None,
        );
        match plan.outcome {
            ZoomOutcome::Zoomed { requested, applied } => {
                assert!((requested - applied).abs() < 1e-6)
            }
            other => panic!("expected a zoom, got {other:?}"),
        }
        assert!(!plan.outcome.ceiling_changed_the_answer());
    }
}
