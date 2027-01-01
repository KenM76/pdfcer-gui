//! # `shapednew` — text not placed yet, drawn as it will be placed
//!
//! [`shape`] lays an `Anchor::Box` or `Anchor::Origin` draft out by running the
//! commit's own request against a blank scratch document and reading the glyphs
//! back, so the preview takes the pen's face, size, colour, alignment and line
//! spacing from the same call that will write them.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/shapednew.md`.

use crate::text::previewfallback::PreviewFallback;
use pdfcer_core::edit::EditSession;
use pdfcer_core::text_edit::{AddTextRequest, PreviewGlyph, TextEditPreview, preview_wrap};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::settings::SettingsExt;
use pdfcer_gui_foundation::pagespace::page_vec;
use pdfcer_model::graph::ObjectGraph;
use pdfcer_model::object::Dict;
use pdfcer_model::page_tree::Rect;
use pdfcer_model::view::DocumentView;
use pdfcer_text::text_extract::ExtractedGlyph;

use super::shaped::{Shaped, outlines_of};
use super::shapedblock::{Glyph, Line, line_of, stops};
use crate::actions::addtext::{Placed, request};
use crate::pen::TextPen;
use crate::{Anchor, Draft};

/// How far a line's box reaches above and below its baseline, in ems.
const ASCENT: f64 = 0.9;
const DESCENT: f64 = 0.25;

/// What committing `draft` with `pen` would place; `None` when the draft is
/// not new page text.
fn placed(draft: &Draft, pen: TextPen) -> Option<Placed> {
    let (origin, wrap) = match draft.anchor {
        Anchor::Origin { x, y } => ((x, y), None),
        Anchor::Box { llx, lly, urx, ury } => ((llx, lly), Some((llx, lly, urx, ury))),
        _ => return None,
    };
    Some(Placed {
        page: draft.page,
        origin,
        text: draft.text.clone(),
        pen,
        wrap,
    })
}

/// The new text `draft` laid out as its commit will write it with `pen`.
///
/// # Errors
///
/// [`PreviewFallback::Refused`] when the engine would not place it,
/// [`PreviewFallback::NoOutlines`] when its face has none, and
/// [`PreviewFallback::Unpaired`] when glyphs and characters do not pair; the
/// editor box is drawn instead.
pub(super) fn shape(doc: &OpenDoc, draft: &Draft, pen: TextPen) -> Result<Shaped, PreviewFallback> {
    let crop = doc.pages.get(draft.page).map(|p| p.crop_box);
    // Laid out as visible text whatever the pen says: the recognised-text
    // layer an invisible run joins moves nothing.
    let drawn = TextPen {
        invisible: false,
        ..pen
    };
    let mut placed = placed(draft, drawn).ok_or(PreviewFallback::Unpaired)?;
    placed.page = 0;
    let (req, _) = request(&placed, crop);
    let (session, glyphs) = scratch(doc, &req)?;
    let view = session.view();
    let preview = preview_of(&view, &glyphs)?;
    let outlines = outlines_of(&view, &preview, &doc.settings.render_options().fonts)?;
    let lines = lines_of(&req, crop, &glyphs, pen)?;
    let ink = pen.colour.screen();
    let mut laid: Vec<Glyph> = preview
        .glyphs
        .iter()
        .zip(outlines)
        .map(|(g, outline)| Glyph {
            ch: g.ch,
            matrix: g.matrix,
            outline,
            ink,
            line: line_of(&lines, g.matrix[5]),
        })
        .collect();
    laid.sort_by(|a, b| {
        a.line
            .cmp(&b.line)
            .then(a.matrix[4].total_cmp(&b.matrix[4]))
    });
    let stops = stops(&laid, &lines, &draft.text)?;
    let up = laid
        .first()
        .map(|g| page_vec(g.matrix[2], g.matrix[3]))
        .ok_or(PreviewFallback::Unpaired)?;
    Ok(Shaped {
        bbox: bbox_of(&lines, &draft.anchor, pen.size()),
        outlines: laid.into_iter().map(|g| g.outline).collect(),
        stops,
        up,
        ink,
        inks: Vec::new(),
        invisible: pen.invisible,
        text: draft.text.clone(),
        blank: None,
        fresh: Some(pen.opacity.clamp(0.0, 1.0)),
        unread: 0,
    })
}

/// A glyph the engine wrote and the character it draws.
type Written = (Option<char>, ExtractedGlyph);

/// A scratch document holding only what `req` writes, and its glyphs in
/// writing order with the character each draws.
fn scratch(
    doc: &OpenDoc,
    req: &AddTextRequest,
) -> Result<(EditSession, Vec<Written>), PreviewFallback> {
    let (blank, _) = pdfcer_gui_base::blank::document().map_err(|_| PreviewFallback::Refused)?;
    let mut session = doc.settings.open_session(blank);
    session
        .text_mut()
        .add_text(req)
        .map_err(|_| PreviewFallback::Refused)?;
    let options = doc.settings.extract_options().with_provenance(true);
    let text = {
        let view = session.view();
        let pages =
            pdfcer_model::page_tree::pages_in(&view).map_err(|_| PreviewFallback::Refused)?;
        let page = pages.first().ok_or(PreviewFallback::Refused)?;
        pdfcer_text::text_extract::extract_page_view(&view, page, 0, &options)
            .map_err(|_| PreviewFallback::Refused)?
    };
    let glyphs = text
        .runs
        .into_iter()
        .flat_map(|run| {
            let words = run.text;
            run.glyphs.into_iter().map(move |g| {
                let ch = words
                    .get(g.text_start as usize..)
                    .filter(|_| g.text_len > 0)
                    .and_then(|rest| rest.chars().next());
                (ch, g)
            })
        })
        .collect();
    Ok((session, glyphs))
}

/// The engine's preview of `glyphs`, all in the one font the scratch page has.
fn preview_of(
    view: &DocumentView<'_>,
    glyphs: &[Written],
) -> Result<TextEditPreview, PreviewFallback> {
    let name = glyphs
        .first()
        .and_then(|(_, g)| g.provenance.as_ref()?.font_resource.clone())
        .ok_or(PreviewFallback::Unpaired)?;
    let font = font_named(view, &name).ok_or(PreviewFallback::NoOutlines)?;
    let base = font
        .get(b"BaseFont")
        .and_then(|o| o.as_name())
        .map(|n| String::from_utf8_lossy(&n.0).into_owned())
        .unwrap_or_default();
    let mut preview = TextEditPreview::new(0, name, font, base);
    preview.glyphs = glyphs
        .iter()
        .map(|(ch, g)| {
            let p = g.provenance.as_ref().ok_or(PreviewFallback::Unpaired)?;
            let size = f64::from(p.tf_size);
            // New text is upright and unscaled: the engine writes `1 0 0 1 x y Tm`.
            let at = [size, 0.0, 0.0, size, g.precise.x, g.precise.y];
            Ok(PreviewGlyph::new(*ch, g.code, at))
        })
        .collect::<Result<_, _>>()?;
    Ok(preview)
}

/// The scratch page's font resource `name`.
fn font_named(view: &DocumentView<'_>, name: &[u8]) -> Option<Dict> {
    let pages = pdfcer_model::page_tree::pages_in(view).ok()?;
    let fonts = view.resolve(pages.first()?.resources.get(b"Font")?);
    let font = view.resolve(fonts.as_dict()?.get(name)?);
    font.as_dict().cloned()
}

/// Every line of the layout, blank ones included, with the width drawn on it.
fn lines_of(
    req: &AddTextRequest,
    crop: Option<Rect>,
    glyphs: &[Written],
    pen: TextPen,
) -> Result<Vec<Line>, PreviewFallback> {
    let mut lines: Vec<Line> = match req.wrap_box {
        None => vec![Line {
            x: req.origin.0,
            y: req.origin.1,
            width: 0.0,
        }],
        Some(wrap) => preview_wrap(
            &req.text,
            wrap,
            crop.unwrap_or(wrap),
            pen.face,
            req.size,
            req.alignment,
            req.leading,
        )
        .map_err(|_| PreviewFallback::Refused)?
        .lines
        .into_iter()
        .map(|l| Line {
            x: l.origin_x,
            y: l.baseline_y,
            width: 0.0,
        })
        .collect(),
    };
    for (_, g) in glyphs {
        let at = line_of(&lines, g.precise.y);
        if let Some(line) = lines.get_mut(at) {
            line.width = line.width.max(g.precise.x + g.precise.advance - line.x);
        }
    }
    Ok(lines)
}

/// The box the editor is drawn round: the lines, and a dragged box's own width.
fn bbox_of(lines: &[Line], anchor: &Anchor, size: f64) -> [f64; 4] {
    let start = match *anchor {
        Anchor::Box { llx, urx, ury, .. } => [llx, ury, urx, ury],
        _ => [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
    };
    lines.iter().fold(start, |[x0, y0, x1, y1], l| {
        [
            x0.min(l.x),
            y0.min(l.y - size * DESCENT),
            x1.max(l.x + l.width),
            y1.max(l.y + size * ASCENT),
        ]
    })
}

#[cfg(test)]
mod tests;
