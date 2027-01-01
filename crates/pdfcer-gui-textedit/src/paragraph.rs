//! # `pdfcer_gui_textedit::paragraph` — how the paragraphs a press acts on are set now
//!
//! A page stores glyph positions, not a spacing or a width, so both are
//! measured: [`measure`] asks the engine's block reflow what it would keep for
//! a paragraph, without writing. [`current`] is the answer for the runs the
//! controls act on, read once per selection and edit.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/paragraph.md`.

use pdfcer_core::text_edit::{EditableTextModel, ReflowEngine, ReflowRequest};

use crate::fontlook::{Shown, common};
use crate::{engine_model, reflow};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_foundation::linespacing::LineSpacing;

/// The narrowest a paragraph can be made, in points: about two characters of
/// 10 pt text, below which every word is its own line.
pub const MIN_WIDTH_PT: f64 = 18.0;

const CACHE_KEY: &str = "pdfcer-paragraph-cache"; // ui-text-exempt: internal memory id, never displayed

/// One paragraph as the page sets it, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    /// The distance between its baselines; the engine's estimate from the font
    /// size when it has one line.
    pub leading: f64,
    /// Its largest line size, which a multiple of single spacing is taken of.
    pub size: f64,
    /// The width its lines wrap to.
    pub width: f64,
    /// How many lines it has.
    pub lines: usize,
}

/// What the paragraph controls show.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// The page the paragraphs are on.
    pub page: usize,
    /// The paragraphs, in the engine's numbering; never empty.
    pub blocks: Vec<usize>,
    /// The distance between baselines and the font size, over the paragraphs
    /// of more than one line; `None` when every one is a single line.
    pub spacing: Option<Shown<(f64, f64)>>,
    /// The wrap width, when there is one paragraph to widen.
    pub width: Option<f64>,
}

/// The size a multiple is taken of: the largest line size in `block`, and its
/// line count. `None` for a block that is not in `model`.
pub(crate) fn size_and_lines(model: &EditableTextModel<'_>, block: usize) -> Option<(f64, usize)> {
    let lines = &model.blocks().get(block)?.line_indices;
    let size = lines
        .iter()
        .filter_map(|&line| model.lines().get(line))
        .map(|line| f64::from(line.size))
        .fold(0.0_f64, f64::max);
    (size > 0.0).then_some((size, lines.len()))
}

/// Each of `blocks` as the page sets it; a block the engine cannot lay out is
/// left out.
#[must_use]
pub fn measure(doc: &OpenDoc, page: usize, blocks: &[usize]) -> Vec<Measured> {
    let Some(text) = doc.provenance_page_text(page) else {
        return Vec::new();
    };
    let Some(model) = engine_model::recognise(&text, &doc.session.view(), page) else {
        return Vec::new();
    };
    let engine = ReflowEngine::new(&model);
    blocks
        .iter()
        .filter_map(|&block| {
            let (size, lines) = size_and_lines(&model, block)?;
            let kept = engine.preview(block, &ReflowRequest::new()).ok()?;
            Some(Measured {
                leading: kept.leading,
                size,
                width: kept.wrap_width,
                lines,
            })
        })
        .collect()
}

/// A hundredth of a point: what two paragraphs must agree to, and finer than
/// the controls show.
fn hundredths(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The look of the paragraphs `runs` of `page` touch; `None` when they touch
/// none.
#[must_use]
pub fn look(doc: &OpenDoc, page: usize, runs: &[usize]) -> Option<Look> {
    let blocks = reflow::blocks_of_runs(doc, page, runs);
    let measured = measure(doc, page, &blocks);
    if blocks.is_empty() || measured.is_empty() {
        return None;
    }
    let spacing = common(
        measured
            .iter()
            .filter(|m| m.lines > 1)
            .map(|m| (hundredths(m.leading), hundredths(m.size))),
    );
    let width = match measured.as_slice() {
        [only] if blocks.len() == 1 => Some(hundredths(only.width)),
        _ => None,
    };
    Some(Look {
        page,
        blocks,
        spacing,
        width,
    })
}

/// [`look`], read once per selection and edit.
pub fn current(ctx: &egui::Context, doc: &OpenDoc, page: usize, runs: &[usize]) -> Option<Look> {
    type Key = (usize, Vec<usize>, u64);
    let id = egui::Id::new(CACHE_KEY);
    let key: Key = (page, runs.to_vec(), doc.edit_epoch);
    if let Some((_, hit)) = ctx
        .data(|d| d.get_temp::<(Key, Option<Look>)>(id))
        .filter(|(k, _)| *k == key)
    {
        return hit;
    }
    let found = look(doc, page, runs);
    ctx.data_mut(|d| d.insert_temp(id, (key, found.clone())));
    found
}

const PARKED_KEY: &str = "pdfcer-line-spacing-parked"; // ui-text-exempt: internal memory id, never displayed

/// Hold the spacing a control chose for the line-spacing command it is about
/// to run.
pub fn park(ctx: &egui::Context, spacing: LineSpacing) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(PARKED_KEY), spacing));
}

/// The held spacing, which is then no longer held.
pub fn take_parked(ctx: &egui::Context) -> Option<LineSpacing> {
    ctx.data_mut(|d| d.remove_temp(egui::Id::new(PARKED_KEY)))
}
