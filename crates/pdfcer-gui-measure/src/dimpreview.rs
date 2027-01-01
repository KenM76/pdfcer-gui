//! # `canvas::dimpreview` — a ce dimension drawn as the commit will bake it
//!
//! [`bake`] asks `EditSession::dimension_preview` for the appearance the
//! commit would write for a dragged ce dimension's moved geometry, and
//! [`bake_new`] asks `EditSession::new_dimension_preview_on` for the one
//! `add_dimension` would write for a ce dimension still being placed on a
//! page, that page's `/UserUnit` applied; [`paint`] rasterises it with
//! `pdfcer_render::edit_preview::paint_dimension_preview` over the part of its
//! `/Rect` that is on screen, and draws that texture. The pixels are the
//! commit's own, label and extension lines included, so the preview cannot show
//! one dimension and release another.
//!
//! The committed ce dimension is still in the page tiles underneath, and a
//! shortened extension line is a sub-segment of the committed one, so the bake
//! alone would change nothing visible. [`paint`] therefore first covers the
//! committed dimension's `/Rect` with an **underlay**: that region rendered
//! with the dimension's annotation omitted (`RenderOptions::omit_annotations`),
//! once per drag and cached as a texture. Unrotated pages only; on a rotated
//! page the bake is drawn without it. A ce dimension being placed has nothing
//! committed underneath, so it gets no underlay.
//!
//! [`paint`] returning `false` means nothing was drawn and the caller draws
//! the segment outline instead: the bake was refused, the box is off screen,
//! or it would exceed [`MAX_SIDE_PX`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/dimpreview.md`.

use egui::{Color32, Pos2, Rect};
use pdfcer_dimension::{DimensionId, DimensionKind, DimensionPreview, GroupId};
use pdfcer_gui_foundation::pagespace::{page_pt, page_vec};
use pdfcer_render::gstate::Mat64;
use pdfcer_render::tiny_skia;

use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::settings::SettingsExt;

const TEXTURE: &str = "dimension-drag-ink"; // ui-text-exempt: a texture name, never displayed.
const TRACE: &str = "dim-preview"; // ui-text-exempt: diagnostic trace event name.
const UNDERLAY: &str = "dimension-drag-underlay"; // ui-text-exempt: a texture name, never displayed.

/// The largest side, in pixels, the preview is rasterised at. The raster is
/// already clipped to the visible canvas, so this only binds on a very large
/// monitor.
const MAX_SIDE_PX: f32 = 8192.0;

/// A bake and the ce dimension it is of.
#[derive(Debug, Clone)]
pub struct Baked {
    /// The dragged ce dimension, whose committed annotation the underlay
    /// covers; `None` for one being placed, which has none.
    pub id: Option<DimensionId>,
    /// The engine's bake of the moved geometry.
    pub preview: DimensionPreview,
}

/// The engine's bake of `moved` for dimension `id`, or `None` when it refuses.
#[must_use]
pub fn bake(doc: &OpenDoc, id: DimensionId, moved: &DimensionKind) -> Option<Baked> {
    match doc.session.dimensions().dimension_preview(id, moved) {
        Ok(preview) => Some(Baked {
            id: Some(id),
            preview,
        }),
        Err(why) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("{TRACE} id={} baked=0 refused={why}", id.0)
            });
            None
        }
    }
}

/// The engine's bake of a ce dimension `kind` not yet added to `group` on
/// page `page_index`, or `None` when it refuses.
#[must_use]
pub fn bake_new(
    doc: &OpenDoc,
    page_index: usize,
    group: GroupId,
    kind: &DimensionKind,
) -> Option<Baked> {
    match doc
        .session
        .dimensions()
        .new_dimension_preview_on(page_index, group, kind)
    {
        Ok(preview) => Some(Baked { id: None, preview }),
        Err(why) => {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("{TRACE} new=1 baked=0 refused={why}")
            });
            None
        }
    }
}

/// The page-space to screen affine, `[a, b, c, d, e, f]` with
/// `x' = a·x + c·y + e`, read off three mapped points.
pub fn page_to_screen(page: &pdfcer_model::page_tree::Page, map: &PageMapping) -> Option<[f64; 6]> {
    let at = |x: f64, y: f64| pdfcer_gui_base::viewer::pdf_space_to_canvas(page_pt(x, y), page);
    let (o, zoom, corner) = (at(0.0, 0.0)?, f64::from(map.zoom()), map.page_min());
    let ex = (at(1.0, 0.0)? - o) * zoom;
    let ey = (at(0.0, 1.0)? - o) * zoom;
    let o = page_vec(corner.0, corner.1) + o.to_vec() * zoom;
    Some([ex.x, ex.y, ey.x, ey.y, o.x, o.y])
}

/// A transparent pixmap covering a page rectangle on screen, and the
/// transform that paints page user space into it.
pub struct Patch {
    /// Where the pixmap lands, in screen points, snapped to whole pixels.
    pub body: Rect,
    /// Pixmap width, device pixels.
    pub w: u32,
    /// Pixmap height, device pixels.
    pub h: u32,
    /// Page user space to pixmap pixels.
    pub to_pixels: Mat64,
    /// The pixels, transparent.
    pub pixmap: tiny_skia::Pixmap,
}

/// The patch for page rectangle `r` under the page-to-screen affine `m`,
/// clipped to `clip`. `None` when nothing of it is on screen or it is larger
/// than [`MAX_SIDE_PX`].
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn patch(
    ctx: &egui::Context,
    m: [f64; 6],
    r: pdfcer_model::page_tree::Rect,
    clip: Rect,
) -> Option<Patch> {
    let corners = [
        (r.llx, r.lly),
        (r.urx, r.lly),
        (r.llx, r.ury),
        (r.urx, r.ury),
    ]
    .map(|(x, y)| {
        Pos2::new(
            (m[0] * x + m[2] * y + m[4]) as f32,
            (m[1] * x + m[3] * y + m[5]) as f32,
        )
    });
    let ppp = ctx.pixels_per_point();
    let clipped = Rect::from_points(&corners).expand(2.0).intersect(clip);
    if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
        return None;
    }
    let body = Rect::from_min_max(
        Pos2::new(
            (clipped.min.x * ppp).floor() / ppp,
            (clipped.min.y * ppp).floor() / ppp,
        ),
        Pos2::new(
            (clipped.max.x * ppp).ceil() / ppp,
            (clipped.max.y * ppp).ceil() / ppp,
        ),
    );
    if body.width() * ppp > MAX_SIDE_PX || body.height() * ppp > MAX_SIDE_PX {
        return None;
    }
    let (w, h) = (
        (body.width() * ppp).round().max(1.0) as u32,
        (body.height() * ppp).round().max(1.0) as u32,
    );
    let pixmap = tiny_skia::Pixmap::new(w, h)?;
    let scale = f64::from(ppp);
    let to_pixels = Mat64::from_row(
        m[0] * scale,
        m[1] * scale,
        m[2] * scale,
        m[3] * scale,
        (m[4] - f64::from(body.min.x)) * scale,
        (m[5] - f64::from(body.min.y)) * scale,
    );
    Some(Patch {
        body,
        w,
        h,
        to_pixels,
        pixmap,
    })
}

/// Draw `preview` on the canvas, clipped to `clip`. `false` when nothing was
/// drawn.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn paint(
    painter: &egui::Painter,
    doc: &OpenDoc,
    page: &pdfcer_model::page_tree::Page,
    map: &PageMapping,
    clip: Rect,
    baked: &Baked,
) -> bool {
    let preview = &baked.preview;
    let ctx = painter.ctx();
    let Some(m) = page_to_screen(page, map) else {
        return false;
    };
    if let Some(id) = baked.id {
        underlay(painter, doc, page, clip, m, id);
    }
    let Some(Patch {
        body,
        w,
        h,
        to_pixels,
        mut pixmap,
    }) = patch(ctx, m, preview.appearance.rect, clip)
    else {
        return false;
    };
    let diagnostics = pdfcer_render::edit_preview::paint_dimension_preview64(
        &doc.session.view(),
        preview,
        &doc.settings.render_options(),
        to_pixels,
        &mut pixmap,
    );
    let image = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pixmap.data());
    pdfcer_gui_render::pressure::record_other(
        ctx,
        pdfcer_gui_render::pressure::Surface::DimensionDrag,
        w,
        h,
    );
    let texture = ctx.load_texture(TEXTURE, image, egui::TextureOptions::NEAREST);
    painter.image(
        texture.id(),
        body,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        // NOT A THEME COLOUR: the identity tint.
        Color32::WHITE,
    );
    let [q0, q1, q2, q3] = preview.appearance.label_quad;
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "{TRACE} baked=1 px={w}x{h} faults={} label={:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1}",
            diagnostics.sample_ops.len(),
            q0.x,
            q0.y,
            q1.x,
            q1.y,
            q2.x,
            q2.y,
            q3.x,
            q3.y
        )
    });
    true
}

/// What an underlay texture was rendered for; a different key re-renders.
#[derive(Clone, Copy, PartialEq)]
struct UnderlayKey {
    annot: pdfcer_model::object::ObjId,
    body: [u32; 4],
    ppp: u32,
}

/// The page-space region an underlay filling `body` asks for, and where on
/// screen its picture goes: the engine grows the region outward to whole
/// pixels of the page's own grid, which `body`'s screen pixels need not share.
/// `m` maps an unrotated page to the screen.
fn underlay_place(
    page: &pdfcer_model::page_tree::Page,
    m: [f64; 6],
    ppp: f32,
    body: Rect,
) -> (pdfcer_model::page_tree::Rect, Rect) {
    let region = pdfcer_model::page_tree::Rect {
        llx: (f64::from(body.min.x) - m[4]) / m[0],
        urx: (f64::from(body.max.x) - m[4]) / m[0],
        lly: (f64::from(body.max.y) - m[5]) / m[3],
        ury: (f64::from(body.min.y) - m[5]) / m[3],
    };
    let drawn = pdfcer_gui_render::rasterregion::rasterised_region(page, m[0] as f32 * ppp, region);
    let at = Rect::from_two_pos(
        to_screen(m, drawn.llx, drawn.lly),
        to_screen(m, drawn.urx, drawn.ury),
    );
    (region, at)
}

/// A page point on screen, through the unrotated page map `m`.
#[allow(clippy::cast_possible_truncation)]
fn to_screen(m: [f64; 6], x: f64, y: f64) -> Pos2 {
    Pos2::new((m[0] * x + m[4]) as f32, (m[3] * y + m[5]) as f32)
}

/// Cover the committed dimension's `/Rect` with the page as it renders without
/// that annotation. Drawn only for an unrotated page (`m` axis-aligned, y
/// flipped); rendered once per key and cached.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::float_cmp
)]
fn underlay(
    painter: &egui::Painter,
    doc: &OpenDoc,
    page: &pdfcer_model::page_tree::Page,
    clip: Rect,
    m: [f64; 6],
    id: DimensionId,
) {
    if m[1] != 0.0 || m[2] != 0.0 || m[0] <= 0.0 || m[3] >= 0.0 {
        return;
    }
    let model = doc.session.dimensions().dimension_model();
    let Some(record) = model.dimensions().iter().find(|r| r.id == id) else {
        return;
    };
    let Some(annot) = record.annot else {
        return;
    };
    let Ok(committed) = doc.session.dimensions().dimension_preview(id, &record.kind) else {
        return;
    };
    let r = committed.appearance.rect;
    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point();
    let clipped = Rect::from_two_pos(to_screen(m, r.llx, r.lly), to_screen(m, r.urx, r.ury))
        .expand(2.0)
        .intersect(clip);
    if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
        return;
    }
    let body = Rect::from_min_max(
        Pos2::new(
            (clipped.min.x * ppp).floor() / ppp,
            (clipped.min.y * ppp).floor() / ppp,
        ),
        Pos2::new(
            (clipped.max.x * ppp).ceil() / ppp,
            (clipped.max.y * ppp).ceil() / ppp,
        ),
    );
    if body.width() * ppp > MAX_SIDE_PX || body.height() * ppp > MAX_SIDE_PX {
        return;
    }
    let key = UnderlayKey {
        annot,
        body: [body.min.x, body.min.y, body.max.x, body.max.y].map(f32::to_bits),
        ppp: ppp.to_bits(),
    };
    let memory = egui::Id::new(UNDERLAY);
    let cached = ctx.data(|d| d.get_temp::<(UnderlayKey, egui::TextureHandle)>(memory));
    let (region, at) = underlay_place(page, m, ppp, body);
    let texture = if let Some((_, texture)) = cached.filter(|(k, _)| *k == key) {
        texture
    } else {
        let options = doc.settings.render_options().with_omit_annotations([annot]);
        let rendered = match pdfcer_render::render_page_region(
            &doc.session.view(),
            page,
            m[0] as f32 * ppp,
            region,
            &options,
        ) {
            Ok(rendered) => rendered,
            Err(why) => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!("{TRACE} underlay=0 refused={why}")
                });
                return;
            }
        };
        let (w, h) = (rendered.pixmap.width(), rendered.pixmap.height());
        let image = egui::ColorImage::from_rgba_premultiplied(
            [w as usize, h as usize],
            rendered.pixmap.data(),
        );
        pdfcer_gui_render::pressure::record_other(
            ctx,
            pdfcer_gui_render::pressure::Surface::DimensionDrag,
            w,
            h,
        );
        let texture = ctx.load_texture(UNDERLAY, image, egui::TextureOptions::NEAREST);
        ctx.data_mut(|d| d.insert_temp(memory, (key, texture.clone())));
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("{TRACE} underlay=1 omit={} px={w}x{h}", annot.num)
        });
        texture
    };
    painter.image(
        texture.id(),
        at,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        // NOT A THEME COLOUR: the identity tint.
        Color32::WHITE,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_gui_base::opendoc::fixtures::{FOUR_PAGES, open_fixture};

    /// **The underlay lies on the page it covers**: a point of the engine's
    /// raster lands where the page map puts it, though the page starts part-way
    /// through a screen pixel.
    #[test]
    fn the_underlay_lies_where_the_engine_drew_it() {
        let page = open_fixture(FOUR_PAGES).pages[0].clone();
        let zoom = 4.0_f32;
        let m = [4.0_f64, 0.0, 0.0, -4.0, 11.4, 37.7 + 4.0 * 792.0];
        let body = Rect::from_min_max(Pos2::new(400.0, 900.0), Pos2::new(480.0, 960.0));
        let (region, at) = underlay_place(&page, m, 1.0, body);
        let g = pdfcer_render::region_base_geometry(&page, zoom, region).expect("a raster");
        for p in [body.min, body.max, body.center()] {
            let (x, y) = (
                (f64::from(p.x) - m[4]) / m[0],
                (f64::from(p.y) - m[5]) / m[3],
            );
            let (px, py) = g.page_to_device(x, y);
            let (px, py) = (px / f64::from(g.width), py / f64::from(g.height));
            let shown = at.min + at.size() * egui::vec2(px as f32, py as f32);
            let off = shown.distance(p);
            assert!(off < 0.02, "{p:?} is drawn {off:.3} px away");
        }
    }

    /// A page point a tenth of a pixel along is a tenth of a pixel along in
    /// the patch, at 20,000 pixels per point and 600 points across.
    #[test]
    fn the_patch_maps_a_page_point_exactly_at_deep_zoom() {
        const ZOOM: f64 = 20_000.0;
        let m = [ZOOM, 0.0, 0.0, -ZOOM, -600.0 * ZOOM, 700.0 * ZOOM];
        let r = pdfcer_model::page_tree::Rect {
            llx: 600.0,
            lly: 699.99,
            urx: 600.01,
            ury: 700.0,
        };
        let clip = Rect::from_min_size(Pos2::ZERO, egui::vec2(300.0, 300.0));
        let p = patch(&egui::Context::default(), m, r, clip).expect("on screen");
        let (x0, y0) = p.to_pixels.map(600.0, 700.0);
        let (x1, y1) = p.to_pixels.map(600.0 + 0.1 / ZOOM, 700.0 - 0.1 / ZOOM);
        assert!((x1 - x0 - 0.1).abs() < 1e-4, "{}", x1 - x0);
        assert!((y1 - y0 - 0.1).abs() < 1e-4, "{}", y1 - y0);
    }
}
