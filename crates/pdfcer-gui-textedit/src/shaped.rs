//! # `canvas::textedit::shaped` — **an existing run's draft, in the run's own
//! font, where the run is**
//!
//! [`refresh`] runs once a frame after actions apply and asks the engine's
//! layout (`EditSession::edit_text_preview`) for the draft. It caches, per draft text, the replacement's glyph outlines
//! (`pdfcer_render::edit_preview::preview_outlines_at_origin`), each with its
//! page-space origin, and caret stops in page space. [`paint`] draws them over the run. [`read`] returning `None`
//! means the caller draws the shell-font editor box instead; that happens when
//! the draft is an annotation's, the engine would refuse the edit, the
//! font has no outlines (Type 3, unsupported machinery), or glyphs and
//! characters do not pair one to one, so no caret could be placed. Each case is held as a `PreviewFallback` reason
//! ([`fallback`]) for the status bar to word. Keys planned in another face
//! are laid out with that face as the engine's fallback, so they preview in it.
//! An invisible run (render mode 3 or 7, an OCR layer) is drawn in the OCR
//! overlay's colour with no paper cover, since it paints nothing over the scan
//! beneath; `canvas::ocrlayer` leaves the run being edited to this preview.
//! An open paragraph (`Anchor::Block`) is laid out by [`super::shapedblock`]
//! into the same [`Shaped`], one ink per look, and new text by
//! [`super::shapednew`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/shaped.md`.

use std::sync::Arc;

use crate::text::previewfallback::PreviewFallback;
use egui::{Color32, Pos2};
use pdfcer_core::text_edit::{PreviewColour, TextEditPreview};
use pdfcer_gui_base::editmodel::fallbackface;
use pdfcer_gui_foundation::pagespace::{PagePt, PageVec, page_pt, page_vec};
use pdfcer_render::tiny_skia::{self, Path};

use super::{Anchor, Draft, Preview};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::settings::SettingsExt;

const KEY: &str = "textedit-shaped"; // ui-text-exempt: a memory key, never displayed.
const TEXTURE: &str = "textedit-shaped-ink"; // ui-text-exempt: a texture name, never displayed.

/// The largest side, in pixels, the draft's ink is rasterised at. Past it the
/// editor box is drawn instead.
const MAX_SIDE_PX: f32 = 4096.0;

/// What the cached layout is a layout of.
#[derive(Clone, PartialEq, Eq)]
struct Key {
    page: usize,
    /// The run index, or the block index when `block`.
    run: usize,
    block: bool,
    /// A recognised paragraph, numbered among the page's recognised text.
    recognised: bool,
    original: String,
    text: String,
    /// What new text is written in, spelled out; empty for text already on
    /// the page.
    pen: String,
}

impl Key {
    fn of(draft: &Draft) -> Option<Self> {
        let (run, block, recognised, original) = match &draft.anchor {
            // New text has no original: where it goes is what tells one such
            // draft from another.
            at @ (Anchor::Origin { .. } | Anchor::Box { .. }) => {
                (0, false, false, format!("{at:?}"))
            }
            Anchor::Run { run, original } => (*run, false, false, original.clone()),
            Anchor::Block {
                block,
                original,
                recognised,
                ..
            } => (*block, true, *recognised, original.clone()),
            Anchor::FreeText { .. } => return None,
        };
        Some(Self {
            page: draft.page,
            run,
            block,
            recognised,
            original,
            text: draft.text.clone(),
            pen: String::new(),
        })
    }

    /// The same draft, whatever its text: what a held layout is matched on.
    fn same_draft(&self, other: &Self) -> bool {
        self.page == other.page
            && self.run == other.run
            && self.block == other.block
            && self.recognised == other.recognised
            && self.original == other.original
    }
}

/// One drawn glyph: its outline about its own origin, in page units, and that
/// origin on the page.
pub(crate) struct GlyphOutline {
    pub(super) path: Path,
    pub(super) at: PagePt,
}

/// The engine's layout of a draft. Page space throughout.
pub struct Shaped {
    /// One outline per glyph drawn; `None` for a blank.
    pub(super) outlines: Vec<Option<GlyphOutline>>,
    /// The caret positions: before each character, then after the last.
    pub(super) stops: Vec<PagePt>,
    /// One em along the run's own vertical.
    pub(super) up: PageVec,
    /// The run's ink.
    pub(super) ink: Color32,
    /// Each outline's ink, when the draft mixes looks; empty when every
    /// outline takes `ink`.
    pub(super) inks: Vec<Color32>,
    /// The run paints nothing (render mode 3 or 7).
    pub(super) invisible: bool,
    /// The extent of everything drawn: advance by ascent and descent.
    pub(super) bbox: [f64; 4],
    /// The text laid out.
    pub(super) text: String,
    /// The page-space box `[x0, y0, x1, y1]` of the original glyphs the
    /// replacement covers, when the preview is spliced from a narrowed edit
    /// (`splice`); `None` blanks the whole body.
    pub(super) blank: Option<[f64; 4]>,
    /// The opacity of text not on the page yet, which replaces nothing and so
    /// gets no paper cover; `None` for text already there.
    pub(super) fresh: Option<f32>,
    /// Glyphs whose code reads back as no character, or as another one than
    /// the text holds there. Such a glyph draws some other shape, typically
    /// the font's `.notdef` square.
    pub(super) unread: usize,
}

impl Shaped {
    /// Whether the run paints nothing (render mode 3 or 7).
    #[must_use]
    pub fn invisible(&self) -> bool {
        self.invisible
    }
}

#[derive(Clone)]
struct Cached {
    key: Key,
    shaped: Option<Arc<Shaped>>,
    /// Why `shaped` is `None`; `None` for an empty draft, which has nothing
    /// to draw in any font.
    fallback: Option<PreviewFallback>,
}

/// The latest layout for the run `draft` edits.
///
/// Keystrokes land during the frame and [`refresh`] runs after it, so for one
/// frame the layout can be of the previous text; it is still drawn, rather than
/// dropping to the editor box for that frame and flickering on every key.
#[must_use]
pub fn read(ctx: &egui::Context, draft: &Draft) -> Option<Arc<Shaped>> {
    let key = Key::of(draft)?;
    ctx.data(|d| d.get_temp::<Cached>(egui::Id::new(KEY)))
        .filter(|c| c.key.same_draft(&key))
        .and_then(|c| c.shaped)
}

/// Why the run `draft` edits has no layout: `None` before its first layout,
/// `Some(None)` when it has one or the draft is empty. Matched as [`read`] is.
#[must_use]
pub fn fallback(ctx: &egui::Context, draft: &Draft) -> Option<Option<PreviewFallback>> {
    let key = Key::of(draft)?;
    ctx.data(|d| d.get_temp::<Cached>(egui::Id::new(KEY)))
        .filter(|c| c.key.same_draft(&key))
        .map(|c| c.fallback)
}

/// Lay the current draft out, when its text changed since the last layout.
///
/// The first layout on a page decodes and walks it (hundreds of
/// milliseconds on a dense drawing); later keystrokes cost about ten.
pub fn refresh(ctx: &egui::Context, doc: &OpenDoc) {
    let id = egui::Id::new(KEY);
    let Some(draft) = super::read(ctx) else {
        ctx.data_mut(|d| d.remove::<Cached>(id));
        return;
    };
    let Some(mut key) = Key::of(&draft) else {
        ctx.data_mut(|d| d.remove::<Cached>(id));
        return;
    };
    let new = matches!(draft.anchor, Anchor::Origin { .. } | Anchor::Box { .. });
    let pen = super::pen::read(ctx);
    if new {
        key.pen = format!("{pen:?}");
    }
    if ctx
        .data(|d| d.get_temp::<Cached>(id))
        .is_some_and(|c| c.key == key)
    {
        return;
    }
    let (shaped, refused, tier) = if new {
        let shaped = crate::diag::muted(|| super::shapednew::shape(doc, &draft, pen));
        let refused = matches!(shaped, Err(PreviewFallback::Refused));
        (shaped, refused, "New".to_owned())
    } else if key.block {
        let shaped = crate::diag::muted(|| {
            super::shapedblock::shape(doc, key.page, key.run, &key.text, key.recognised)
        });
        let refused = matches!(shaped, Err(PreviewFallback::Refused));
        (shaped, refused, "Block".to_owned())
    } else {
        layout_run(ctx, doc, &key)
    };
    store(ctx, key, shaped, refused, &tier);
}

/// A run draft's layout: planned as its commit will be, on the first tier the
/// engine accepts; whether the engine refused it, and the tier.
fn layout_run(
    ctx: &egui::Context,
    doc: &OpenDoc,
    key: &Key,
) -> (Result<Shaped, PreviewFallback>, bool, String) {
    // The commit plans again, so this plan's traces and its record of what the
    // commit will write are both kept out of the record.
    let kept = super::last_commit();
    let mut plan =
        crate::diag::muted(|| super::plan::plan(doc, key.page, key.run, &key.original, &key.text));
    if let Some(face) = super::reface::face(ctx, key.page, key.run) {
        plan.options = plan.options.with_fallback(fallbackface::named(&face));
    }
    super::restore_last_commit(kept);
    let (laid, tier) = plan.attempt("preview", |request| {
        doc.session.text().edit_text_preview(request, &plan.options)
    });
    let refused = laid.is_err();
    let shaped = match laid {
        Ok(p) => shape_any(doc, &p, key, tier, &plan),
        Err(_) if super::reface::is_planned(ctx, key.page, key.run) => Err(PreviewFallback::Reface),
        Err(_) => Err(PreviewFallback::Refused),
    };
    (shaped, refused, format!("{tier:?}"))
}

/// Hold `shaped` as the layout of `key`, with its trace line.
fn store(
    ctx: &egui::Context,
    key: Key,
    shaped: Result<Shaped, PreviewFallback>,
    refused: bool,
    tier: &str,
) {
    let id = egui::Id::new(KEY);
    let fallback = shaped
        .as_ref()
        .err()
        .copied()
        .filter(|_| !key.text.is_empty());
    let shaped = shaped.ok().map(Arc::new);
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "text-edit-shaped page={} run={} block={} recognised={} chars={} shaped={} refused={} tier={tier} unread={}",
            key.page,
            key.run,
            u8::from(key.block),
            u8::from(key.recognised),
            key.text.chars().count(),
            u8::from(shaped.is_some()),
            u8::from(refused),
            shaped.as_ref().map_or(0, |s| s.unread),
        )
    });
    ctx.data_mut(|d| {
        // The held ink is keyed by text and place, which a change of the pen's
        // alignment can leave alone.
        d.remove::<HeldInk>(egui::Id::new(TEXTURE));
        d.insert_temp(
            id,
            Cached {
                key,
                shaped,
                fallback,
            },
        );
    });
    ctx.request_repaint();
}

/// The preview of `plan` on `tier`, whole or spliced: a narrowed request lays
/// out its operators, and a request spanning several operators lays out only
/// the part the engine names in `TextEditPreview::rewritten`, a range of the
/// request's `find`.
fn shape_any(
    doc: &OpenDoc,
    preview: &TextEditPreview,
    key: &Key,
    tier: super::tier::Tier,
    plan: &super::plan::Plan,
) -> Result<Shaped, PreviewFallback> {
    use super::splice::Part;
    let splice =
        |part: Part<'_>| super::splice::shape(doc, preview, key.page, key.run, &part, &key.text);
    if let (super::tier::Tier::Narrowed, Some(n)) = (tier, &plan.narrowed) {
        let at = n.touched.original.start;
        return match &preview.rewritten {
            Some((part, replacement)) => splice(Part {
                span: at + part.start..at + part.end,
                replacement,
            }),
            None => splice(Part {
                span: n.touched.original.clone(),
                replacement: &n.touched.replacement,
            }),
        };
    }
    match &preview.rewritten {
        None if preview.glyphs.len() == key.text.chars().count() => shape(doc, preview, &key.text),
        Some((span, replacement)) if plan.request.find == key.original => splice(Part {
            span: span.clone(),
            replacement,
        }),
        _ => Err(PreviewFallback::Unpaired),
    }
}

/// The outline of each of `preview`'s glyphs, in order, `None` for a blank;
/// `NoOutlines` when its font yields none.
pub(super) fn outlines_of(
    view: &pdfcer_model::view::DocumentView<'_>,
    preview: &TextEditPreview,
    fonts: &pdfcer_render::font::FontEnvironment,
) -> Result<Vec<Option<GlyphOutline>>, PreviewFallback> {
    let laid = pdfcer_render::edit_preview::preview_outlines_at_origin(view, preview, fonts);
    if laid.skipped.is_some() {
        return Err(PreviewFallback::NoOutlines);
    }
    let placed = laid.glyphs.into_iter().zip(&preview.glyphs);
    Ok(placed
        .map(|(path, g)| {
            path.map(|path| GlyphOutline {
                path,
                at: page_pt(g.matrix[4], g.matrix[5]),
            })
        })
        .collect())
}

pub(super) fn shape(
    doc: &OpenDoc,
    preview: &TextEditPreview,
    text: &str,
) -> Result<Shaped, PreviewFallback> {
    let count = text.chars().count();
    if count == 0 || preview.glyphs.len() != count {
        return Err(PreviewFallback::Unpaired);
    }
    let (ink, invisible) = ink_of(preview);
    let outlines = outlines_of(
        &doc.session.view(),
        preview,
        &doc.settings.render_options().fonts,
    )?;
    let origin = |m: &[f64; 6]| page_pt(m[4], m[5]);
    let mut stops: Vec<PagePt> = preview.glyphs.iter().map(|g| origin(&g.matrix)).collect();
    let last = preview
        .glyphs
        .last()
        .ok_or(PreviewFallback::Unpaired)?
        .matrix;
    let along = page_vec(last[0], last[1]);
    if along.length() <= f64::from(f32::EPSILON) {
        return Err(PreviewFallback::Unpaired);
    }
    let unit = along.normalized();
    let from = origin(&last);
    let [x0, y0, x1, y1] = preview.bbox;
    let reach = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)]
        .into_iter()
        .map(|(x, y)| (page_pt(x, y) - from).dot(unit))
        .fold(0.0, f64::max);
    stops.push(from + unit * reach);
    let unread = preview
        .glyphs
        .iter()
        .zip(text.chars())
        .filter(|(g, c)| !g.fallback && g.ch != Some(*c))
        .count();
    Ok(Shaped {
        outlines,
        stops,
        up: page_vec(last[2], last[3]),
        ink: colour(ink),
        inks: Vec::new(),
        invisible,
        bbox: preview.bbox,
        text: text.to_owned(),
        blank: None,
        fresh: None,
        unread,
    })
}

/// The colour a preview's glyphs are drawn in, and whether they paint
/// nothing (render mode 3 or 7).
pub(super) fn ink_of(preview: &TextEditPreview) -> (&PreviewColour, bool) {
    match preview.render_mode {
        1 | 5 => (&preview.stroke, false),
        3 | 7 => (&preview.fill, true),
        _ => (&preview.fill, false),
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(super) fn colour(c: &PreviewColour) -> Color32 {
    // DOCUMENT COLOUR: the run's own fill, as the saved page draws it; an
    // unmodelled space falls back to the PDF's initial fill, black.
    let u = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    match c {
        PreviewColour::Gray(g) => Color32::from_gray(u(*g)),
        PreviewColour::Rgb([r, g, b]) => Color32::from_rgb(u(*r), u(*g), u(*b)),
        PreviewColour::Cmyk([c, m, y, k]) => Color32::from_rgb(
            u((1.0 - c) * (1.0 - k)),
            u((1.0 - m) * (1.0 - k)),
            u((1.0 - y) * (1.0 - k)),
        ),
        // DOCUMENT COLOUR: the PDF's initial fill colour.
        _ => Color32::BLACK,
    }
}

/// The page-space to screen affine, as `[a, b, c, d, e, f]` with
/// `x' = a·x + c·y + e` and `y' = b·x + d·y + f`, read off three mapped points.
pub(crate) fn page_to_screen(
    map: &pdfcer_gui_base::canvasmapping::PageMapping,
    page: &pdfcer_model::page_tree::Page,
) -> Option<[f64; 6]> {
    let zoom = f64::from(map.zoom());
    let at = |x: f64, y: f64| {
        pdfcer_gui_base::viewer::pdf_space_to_canvas(page_pt(x, y), page).map(|c| c.to_vec() * zoom)
    };
    let o = at(0.0, 0.0)?;
    let ex = at(1.0, 0.0)? - o;
    let ey = at(0.0, 1.0)? - o;
    let (left, top) = map.page_min();
    Some([ex.x, ex.y, ey.x, ey.y, left + o.x, top + o.y])
}

/// `q` through the affine `m` (as [`page_to_screen`] writes it).
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn apply(m: &[f64; 6], q: PagePt) -> Pos2 {
    Pos2::new(
        (m[0] * q.x + m[2] * q.y + m[4]) as f32,
        (m[1] * q.x + m[3] * q.y + m[5]) as f32,
    )
}

/// **Draw the draft as it will be written**: the run's own glyphs, in its own
/// ink, over a paper-white cover of what they replace; the selection under
/// them; the caret; an accent edge marking the editor as open. `covered` is the
/// original run's box on screen. Returns `false` when nothing was drawn and
/// the caller must draw the editor box.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn paint(
    ui: &egui::Ui,
    ctx: &egui::Context,
    p: &Preview<'_>,
    draft: &Draft,
    shaped: &Shaped,
    covered: egui::Rect,
) -> bool {
    let Some(page) = p.doc.pages.get(p.page_index) else {
        return false;
    };
    let Some(m) = page_to_screen(p.map, page) else {
        return false;
    };
    let [x0, y0, x1, y1] = shaped.bbox;
    let ink_box = egui::Rect::from_points(
        &[(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| apply(&m, page_pt(x, y))),
    );
    let body = ink_box.union(covered).expand(1.0);
    let ppp = ctx.pixels_per_point();
    if body.width() * ppp > MAX_SIDE_PX || body.height() * ppp > MAX_SIDE_PX {
        return false;
    }
    let colour = if shaped.invisible {
        pdfcer_gui_base::ocrlayerpref::colour32(ctx)
    } else {
        shaped.ink
    };
    let Some(ink) = ink_texture(ctx, &m, shaped, colour, body) else {
        return false;
    };
    let theme = egui_shell::theme::Theme::of(ctx);
    let painter = ui.painter();
    let up = |at: PagePt, by: f64| apply(&m, at + shaped.up * by);

    let white = shaped.blank.map_or(body, |[x0, y0, x1, y1]| {
        let held = egui::Rect::from_points(
            &[(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| apply(&m, page_pt(x, y))),
        );
        ink_box.union(held).expand(1.0)
    });
    if !shaped.invisible && shaped.fresh.is_none() {
        // NOT A THEME COLOUR: paper white, the page's own background, which
        // the cover must match; the image tint below is the identity.
        painter.rect_filled(white, 0.0, Color32::WHITE);
    }
    if let Some((from, to)) = super::caret::range(draft.mark, draft.caret) {
        let em = shaped.up.length().max(f64::from(f32::EPSILON));
        for i in from..to.min(shaped.stops.len() - 1) {
            let (a, b) = (shaped.stops[i], shaped.stops[i + 1]);
            // Two stops on different lines bound no selected ink.
            if ((b - a).dot(shaped.up) / em).abs() > em * 0.3 {
                continue;
            }
            painter.add(egui::Shape::convex_polygon(
                vec![up(a, -0.25), up(b, -0.25), up(b, 0.9), up(a, 0.9)],
                theme.palette.selection_fill,
                egui::Stroke::NONE,
            ));
        }
    }
    // An invisible run is drawn at the OCR layer's opacity, as the layer
    // draws the rest of it.
    let opacity = match (shaped.invisible, p.doc.view.ocr_overlay) {
        (true, Some(strength)) => pdfcer_gui_base::ocrlayerpref::painted_fraction(strength),
        _ => shaped.fresh.unwrap_or(1.0),
    };
    painter.image(
        ink.id(),
        body,
        egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        // NOT A THEME COLOUR: the identity tint, scaled to the run's opacity.
        Color32::WHITE.gamma_multiply(opacity),
    );
    painter.rect_stroke(
        body,
        0.0,
        egui::Stroke::new(1.0, theme.palette.accent),
        egui::StrokeKind::Outside,
    );
    let on = (ui.input(|i| i.time) * 1.6) as i64 % 2 == 0;
    ctx.request_repaint_after(std::time::Duration::from_millis(400));
    if on {
        let at = shaped.stops[draft.caret.min(shaped.stops.len() - 1)];
        painter.line_segment(
            [up(at, -0.25), up(at, 0.9)],
            egui::Stroke::new(1.5, theme.palette.accent),
        );
    }
    crate::diag::ui_rect(super::paint::REGION_BOX, body);
    super::hit::publish(
        ctx,
        super::hit::Layout {
            body,
            body_canvas: p.map.rect_to_page(body),
            caret: super::hit::Caret::Stops(shaped.stops.iter().map(|s| apply(&m, *s)).collect()),
        },
    );
    true
}

/// The last raster of a draft's ink, and what it is of: its text and colour,
/// and where it landed on screen.
type HeldInk = (((String, [u8; 4]), [i64; 5]), egui::TextureHandle);

/// The draft's glyphs rasterised to cover `body`, reused while neither the
/// text nor where it lands on screen has changed.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn ink_texture(
    ctx: &egui::Context,
    m: &[f64; 6],
    shaped: &Shaped,
    colour: Color32,
    body: egui::Rect,
) -> Option<egui::TextureHandle> {
    let ppp = ctx.pixels_per_point();
    let key = (
        (shaped.text.clone(), colour.to_array()),
        [body.min.x, body.min.y, body.max.x, body.max.y, ppp].map(|v| (v * 8.0).round() as i64),
    );
    let id = egui::Id::new(TEXTURE);
    if let Some((held, texture)) = ctx.data(|d| d.get_temp::<HeldInk>(id))
        && held == key
    {
        return Some(texture);
    }
    let inked = shaped.outlines.iter().enumerate().filter_map(|(i, path)| {
        let ink = match shaped.inks.get(i) {
            Some(&ink) if colour == shaped.ink => ink,
            _ => colour,
        };
        path.as_ref().map(|p| (p, ink))
    });
    let image = fill_glyphs(inked, m, body, ppp)?;
    let [w, h] = image.size;
    pdfcer_gui_render::pressure::record_other(
        ctx,
        pdfcer_gui_render::pressure::Surface::TextDraft,
        w as u32,
        h as u32,
    );
    let texture = ctx.load_texture(TEXTURE, image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, (key, texture.clone())));
    Some(texture)
}

/// `glyphs`, each filled in its colour, through the page-to-screen affine `m`
/// into an image of the screen rectangle `body` at `ppp` pixels per point.
///
/// Each origin is carried to the image in `f64`, so a glyph far across a large
/// page lands within a small fraction of a pixel at any zoom.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) fn fill_glyphs<'a>(
    glyphs: impl IntoIterator<Item = (&'a GlyphOutline, Color32)>,
    m: &[f64; 6],
    body: egui::Rect,
    ppp: f32,
) -> Option<egui::ColorImage> {
    let (w, h) = (
        (body.width() * ppp).ceil().max(1.0) as u32,
        (body.height() * ppp).ceil().max(1.0) as u32,
    );
    let mut pixmap = tiny_skia::Pixmap::new(w, h)?;
    let scale = f64::from(ppp);
    let to_pixels = |at: PagePt| {
        let x = m[0] * at.x + m[2] * at.y + m[4] - f64::from(body.min.x);
        let y = m[1] * at.x + m[3] * at.y + m[5] - f64::from(body.min.y);
        tiny_skia::Transform::from_row(
            (m[0] * scale) as f32,
            (m[1] * scale) as f32,
            (m[2] * scale) as f32,
            (m[3] * scale) as f32,
            (x * scale) as f32,
            (y * scale) as f32,
        )
    };
    let mut paint = tiny_skia::Paint {
        anti_alias: true,
        ..Default::default()
    };
    for (glyph, colour) in glyphs {
        paint.set_color_rgba8(colour.r(), colour.g(), colour.b(), 255);
        pixmap.fill_path(
            &glyph.path,
            &paint,
            tiny_skia::FillRule::Winding,
            to_pixels(glyph.at),
            None,
        );
    }
    Some(egui::ColorImage::from_rgba_premultiplied(
        [w as usize, h as usize],
        pixmap.data(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At 20,000 pixels per point a glyph placed half a pixel along
    /// covers half of each edge pixel; rounded to `f32` it covers the first one whole.
    #[test]
    fn a_glyph_lands_where_f64_puts_it_at_deep_zoom() {
        const ZOOM: f64 = 20_000.0;
        let side = (20.0 / ZOOM) as f32;
        let rect = tiny_skia::Rect::from_xywh(0.0, 0.0, side, side).expect("a square");
        let glyph = GlyphOutline {
            path: tiny_skia::PathBuilder::from_rect(rect),
            at: page_pt(600.0 + 0.5 / ZOOM, 0.0),
        };
        let m = [ZOOM, 0.0, 0.0, ZOOM, -600.0 * ZOOM, 0.0];
        let body = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(30.0, 20.0));
        // NOT A THEME COLOUR: a test glyph's ink.
        let image = fill_glyphs([(&glyph, Color32::BLACK)], &m, body, 1.0).expect("a raster");
        let alpha = |x: usize| f32::from(image.pixels[10 * 30 + x].a()) / 255.0;
        assert!((alpha(0) - 0.5).abs() < 0.02, "left edge {}", alpha(0));
        assert!((alpha(20) - 0.5).abs() < 0.02, "right edge {}", alpha(20));
    }
}
