//! **Which picture this page needs** — the raster-tier decision, and nothing
//! else.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/tier.md`.

use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::viewer;

use super::trace;

/// Decide this frame's raster tier for the page being acted on, and record it
/// on `doc`.
pub(super) fn decide(
    doc: &mut OpenDoc,
    layout: &viewer::strip::Strip,
    current: usize,
    raster_scale: f32,
    deep: bool,
    visible_rect: egui::Rect,
    avail: egui::Vec2,
) {
    // O24's REGION TIER, decided here because only the canvas knows
    // where the operator is looking.
    //
    //
    // > *"I got a requested raster size 14580x18868 is empty or exceeds
    // > MAX_PIXMAP_EDGE"*
    //
    // 18,868 device pixels against a 16,384 cap. Above that ceiling the
    // whole-page raster cannot be made at all, so the request becomes the
    // visible rectangle instead — whose device size is a multiple of the
    // WINDOW and therefore constant at every zoom.
    //
    // Set for the page being acted on only. A region is in one page's
    // own coordinate space, and `OpenDoc::region_for` refuses it for any
    // other page rather than rasterizing the wrong part of a neighbour.
    doc.raster_region = None;
    if let Some(place) = layout.rect_of(current) {
        let extent = viewer::page_extent_pts(&doc.pages[current]);
        let frame = pdfcer_gui_base::rasterregion::PageFrame::of(&doc.pages[current]);
        // O23's "see" half. Where the ink on this page actually
        // reaches — which on a page with an object dragged off the sheet
        // is bigger than the sheet.
        //
        // `_if_known` and not a build: the decomposition costs 469 ms on
        // the operator's own drawing and this runs every frame. It is
        // built from `app::settle`, after the picture has landed, so
        // the halo appears a frame after the page rather than the edit
        // stalling for half a second. See
        // `OpenDoc::content_bounds_if_known` for the whole argument.
        //
        // **THE GATE.** `None` here is *"this page reaches nowhere past
        // its sheet"*, and handing it that answer deliberately is how the
        // operator's switch turns O23's "see" half off: the halo tier below
        // asks for no halo, and `halo::reach` in the region tier returns
        // `place` unchanged. One substitution takes both branches, which is
        // why it is a `let` and not two `if`s further down — two gates for
        // one switch is how a deep-zoom view comes to disagree with a
        // shallow one about whether the feature is on.
        let content = if doc.view.off_page {
            doc.content_bounds_if_known()
        } else {
            None
        };
        doc.learn_ink(current);
        // Between the halo's wall and the sheet's, the whole-page raster still
        // fits but has no pixels off the sheet; the region tier, whose request
        // `halo::reach` widens, is the one that can draw what hangs over.
        let walled = pdfcer_gui_base::rasterhalo::walled(frame.crop(), content, raster_scale);
        let sheet_region =
            pdfcer_gui_base::rasterstrategy::for_page(extent, raster_scale, doc.ink_at(current))
                == pdfcer_gui_base::rasterstrategy::Strategy::Region;
        if (sheet_region || walled) && place.width() > 0.0 && place.height() > 0.0 {
            // What is visible OF THIS PAGE, in strip space, then in the
            // page's own points. The two scales are derived from the
            // placement rather than from the zoom, so a page whose
            // placement has been rounded still maps exactly onto itself.
            // At tier 3 the visible rect comes from the ANCHOR, for the
            // same reason the placement does: `place` has a magnitude of
            // ~10^12 at deep zoom, and `seen.min.x - place.min.x` subtracts
            // two huge `f32`s to get a small one — losing exactly the
            // precision the answer needs. `DeepAnchor::visible_rect` does
            // that subtraction in `f64`.
            let visible_canvas = if deep {
                let anchor = doc
                    .frame
                    .deep_anchor
                    .unwrap_or_else(viewer::deep::DeepAnchor::origin);
                Some(anchor.visible_rect((avail.x, avail.y), f64::from(doc.view.zoom)))
            } else {
                // `halo::reach(place, ..)` and NOT `place`. Above the
                // pixmap ceiling the request is the visible rectangle, and
                // intersecting it with the SHEET is what kept an off-page
                // object out of the raster at every deep zoom even after
                // the halo tier covered every shallow one. `reach` returns
                // `place` unchanged on an ordinary page, so this line is a
                // no-op for every document that has no off-page content.
                let seen = visible_rect.intersect(pdfcer_gui_base::rasterhalo::reach(
                    place, extent, frame, content,
                ));
                if seen.width() > 0.0 && seen.height() > 0.0 {
                    let sx = extent.0 / place.width();
                    let sy = extent.1 / place.height();
                    // Widened to `f64`, losslessly. Below the deep
                    // threshold the `f32` arithmetic was never the
                    // problem — the rect is a fair fraction of the page
                    // there — but `page_region` takes one type, and a
                    // second entry point that narrowed would be the seam
                    // the defect crawled back through.
                    Some((
                        f64::from((seen.min.x - place.min.x) * sx),
                        f64::from((seen.min.y - place.min.y) * sy),
                        f64::from((seen.max.x - place.min.x) * sx),
                        f64::from((seen.max.y - place.min.y) * sy),
                    ))
                } else {
                    None
                }
            };
            if let Some(visible_canvas) = visible_canvas {
                doc.raster_region = Some((
                    current,
                    pdfcer_gui_base::rasterregion::page_region(visible_canvas, frame),
                ));
            }
            trace::halo(
                if sheet_region { "region" } else { "walled" },
                content.is_some(),
                doc.view.off_page,
                doc.region_for(current),
            );
        } else {
            // THE HALO TIER — O23's "see" half, and the reason an
            // object placed off the sheet is drawn at all.
            //
            // `render_page` sizes its pixmap to the `/CropBox`. Nothing
            // culls the content — `rasteroffpage` proves that against
            // the pinned engine — there are simply no pixels out there to
            // put it in. So when this page's ink reaches past the sheet,
            // ask for the bigger box instead.
            //
            // SECOND, after the region tier, and the order is the
            // safety argument: a halo is never smaller than the crop box,
            // so if the whole page does not fit, the halo certainly does
            // not. Reaching this branch at all means the whole-page
            // raster fits and the halo is not `walled`, so `halo::region`
            // answers `None` here only for a page with nothing off its sheet.
            let halo = pdfcer_gui_base::rasterhalo::region(frame.crop(), content, raster_scale);
            if let Some(halo) = halo {
                doc.raster_region = Some((current, halo));
            }
            trace::halo(
                if halo.is_some() { "halo" } else { "whole" },
                content.is_some(),
                doc.view.off_page,
                halo,
            );
        }
    }
}

/// **How far the pasteboard must grow to hold what this page puts off its
/// sheet**, in SCREEN points — or [`egui::Vec2::ZERO`] when the operator has
/// switched off-page display off.
pub(super) fn overhang(doc: &OpenDoc, current: usize) -> egui::Vec2 {
    // THE GATE'S SECOND HALF. Returning early rather than zeroing the
    // product keeps the peek itself out of the off path — but that is a
    // bonus, not the reason. The reason is the operator's sentence: with the
    // switch off there must be *no gap between pages where the stuff is*, and
    // the only way to guarantee that is for the layout never to be told a
    // number at all. A zero computed from a measured box would be one
    // rounding away from a one-pixel band nobody can explain.
    if !doc.view.off_page {
        return egui::Vec2::ZERO;
    }
    doc.pages.get(current).map_or(egui::Vec2::ZERO, |page| {
        let (ox, oy) = pdfcer_gui_base::rasterhalo::overhang(
            viewer::page_extent_pts(page),
            pdfcer_gui_base::rasterregion::PageFrame::of(page),
            doc.content_bounds_if_known(),
        );
        let z = doc.view.zoom;
        if z.is_finite() && z > 0.0 {
            egui::vec2(ox * z, oy * z)
        } else {
            egui::Vec2::ZERO
        }
    })
}
