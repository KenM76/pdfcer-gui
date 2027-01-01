//! The text-box draft's halves that need the application: whether the armed
//! tool owns it, the rubber band its drag draws, and the raster patch its
//! committed appearance is painted through. The rest is
//! `pdfcer_gui_textedit::freetext`, re-exported here.

use egui::{Color32, Pos2, Rect};
use pdfcer_forms::annot_author::FreeTextPreview;
use pdfcer_gui_foundation::pagespace::PagePt;

use crate::tool::CanvasTool;
use pdfcer_gui_base::settings::SettingsExt;
use pdfcer_gui_base::wordmarkup::TextAnnotKind;
use pdfcer_gui_textedit::freetext::*;
use pdfcer_gui_textedit::{Draft, Preview};

const TEXTURE: &str = "text-box-draft-ink"; // ui-text-exempt: a texture name, never displayed.

/// Whether `tool` is the one a text-box draft belongs to.
#[must_use]
pub fn tool_matches(tool: CanvasTool) -> bool {
    matches!(
        tool,
        CanvasTool::TextAnnot(TextAnnotKind::TextBox | TextAnnotKind::Callout)
    )
}

/// Whether a text-box draft is open under its own tool, so the canvas types
/// into it and paints it.
#[must_use]
pub fn live(ctx: &egui::Context, tool: CanvasTool) -> bool {
    tool_matches(tool) && pdfcer_gui_textedit::read(ctx).is_some_and(|d| is(&d))
}

/// The rubber band a drag with `kind` from `from` to `to` draws: a callout's
/// is an arrow whose head is on the point annotated, the others' bound a
/// rectangle.
#[must_use]
pub fn band(
    kind: TextAnnotKind,
    from: PagePt,
    to: PagePt,
) -> pdfcer_gui_markuptools::markup::band::Preview {
    use pdfcer_gui_markuptools::markup::band::Preview;
    use pdfcer_gui_prefs::markupkind::MarkupKind;
    if kind == TextAnnotKind::Callout {
        Preview {
            kind: MarkupKind::Arrow,
            from: to,
            to: from,
        }
    } else {
        Preview {
            kind: MarkupKind::Rectangle,
            from,
            to,
        }
    }
}

/// Paint the committed appearance of `preview`, cached on what it depends on.
#[allow(clippy::cast_possible_truncation)]
fn ink(
    ui: &egui::Ui,
    p: &Preview<'_>,
    m: [f64; 6],
    preview: &FreeTextPreview,
    opacity: f32,
) -> Option<(u32, u32, usize)> {
    use std::hash::{Hash, Hasher};
    let ctx = ui.ctx();
    let pdfcer_gui_measure::dimpreview::Patch {
        body,
        w,
        h,
        to_pixels,
        mut pixmap,
    } = pdfcer_gui_measure::dimpreview::patch(ctx, m, preview.authored.rect, ui.clip_rect())?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    preview.authored.ap_content.hash(&mut hasher);
    let r = preview.authored.rect;
    for v in [r.llx, r.lly, r.urx, r.ury] {
        v.to_bits().hash(&mut hasher);
    }
    for v in m {
        v.to_bits().hash(&mut hasher);
    }
    [body.min.x, body.min.y, body.max.x, body.max.y]
        .map(f32::to_bits)
        .hash(&mut hasher);
    ctx.pixels_per_point().to_bits().hash(&mut hasher);
    let key = hasher.finish();
    let memory = egui::Id::new(TEXTURE);
    let cached = ctx.data(|d| d.get_temp::<(u64, egui::TextureHandle, usize)>(memory));
    let (texture, faults) = if let Some((_, texture, faults)) = cached.filter(|(k, ..)| *k == key) {
        (texture, faults)
    } else {
        let diagnostics = pdfcer_render::edit_preview::paint_text_annotation_preview64(
            &p.doc.session.view(),
            &preview.authored,
            &p.doc.settings.render_options(),
            to_pixels,
            &mut pixmap,
        );
        let image =
            egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pixmap.data());
        pdfcer_gui_render::pressure::record_other(
            ctx,
            pdfcer_gui_render::pressure::Surface::TextDraft,
            w,
            h,
        );
        let texture = ctx.load_texture(TEXTURE, image, egui::TextureOptions::NEAREST);
        let faults = diagnostics.sample_ops.len();
        ctx.data_mut(|d| d.insert_temp(memory, (key, texture.clone(), faults)));
        (texture, faults)
    };
    ui.painter().image(
        texture.id(),
        body,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE.gamma_multiply(opacity), // NOT A THEME COLOUR: the tint that draws the baked page pixels at the pen's opacity
    );
    Some((w, h, faults))
}

/// Paint the open text-box draft on its page, through
/// [`pdfcer_gui_textedit::freetext::paint`].
pub fn paint(ui: &egui::Ui, ctx: &egui::Context, p: &Preview<'_>, draft: &Draft) {
    let Some(page) = p.doc.pages.get(p.page_index) else {
        return;
    };
    let Some(m) = pdfcer_gui_measure::dimpreview::page_to_screen(page, p.map) else {
        return;
    };
    let painter = |ui: &egui::Ui, m: [f64; 6], preview: &FreeTextPreview, opacity: f32| {
        ink(ui, p, m, preview, opacity)
    };
    pdfcer_gui_textedit::freetext::paint(ui, ctx, p, draft, m, &painter);
}
