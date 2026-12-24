//! # `markup` — what a markup annotation IS, the gestures that draw one, and the pen
//!
//! A markup gesture (band, freehand trail, vertex run or text sweep) becomes
//! an [`Action::CommitMarkup`] or [`Action::CommitTextMarkup`] queued for the
//! application's funnel; nothing here edits a document. What only the
//! application knows (the armed tool, an IME composition, the page's text
//! sweep) is asked through [`Host`], which `pdfcer-gui` supplies once as
//! `canvas::markup::HOST` and re-exports this module at `canvas::markup`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/markup.md`.

use egui::{Color32, Pos2};
use pdfcer_core::annot_author::{Color, LineEnding, MarkupSpec, Quad, TextMarkupKind};
use pdfcer_core::page_tree::Rect as PageRect;

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::canvasmapping::PageMapping;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::textselection::TextSelection;

/// What the markup gestures ask the application.
#[derive(Clone, Copy)]
pub struct Host {
    /// The markup kind of the armed canvas tool, before the highlighter's
    /// shape is resolved; `None` when the armed tool draws no markup.
    pub armed: fn(&egui::Context) -> Option<MarkupKind>,
    /// Whether a text edit is composing, so Enter and Backspace are its.
    pub composing: fn(&egui::Context) -> bool,
    /// The text a drag from `from` to `to` (canvas space) sweeps on page
    /// `page_index` of the document; `None` when it sweeps none.
    pub text_drag: fn(&OpenDoc, usize, Pos2, Pos2) -> Option<TextSelection>,
}

/// Whether a drag is still happening or has just finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The pointer is still down. Draw, do not commit.
    InFlight,
    /// The pointer has been released. Commit.
    Complete,
}

/// The two-point rubber band: Rectangle, Ellipse, Arrow, Highlight.
pub mod band;
pub mod highlight;
/// Freehand: press, follow the pointer, release. `/Ink`.
pub mod ink;

/// **Solid or dashed** — `/BS` `/S` and `/D` (§12.5.4, Table 166), as the
/// four choices this shell offers and the one reading it can only report.
///
pub use pdfcer_gui_base::linestyle;
/// Which markup gesture one drag reaches — band, freehand trail, or the
/// line-grouped quads of a highlight that found text. Split out of
/// `pdfcer-gui`'s `canvas::interact`; its header carries the fallback ordering.
pub mod route;

/// **Acrobat's own markup colours, measured** — the ten values Adobe
/// authors comments in, and the grid the Style swatch offers them from.
pub use pdfcer_gui_base::markuppalette as palette;
#[cfg(test)]
mod palette_tests;

/// The colour and width the next markup is authored with (`RIBBON_IA.md` §5.5 Style).
pub use pdfcer_gui_base::markuppen as pen;
/// The Markup ▸ Style group's `colour_swatch` control.
pub use pdfcer_gui_base::markupswatch as swatch;

/// Underline, strikeout and squiggly — the kinds whose operand is a text
/// selection rather than a pointer gesture. See this module's header for why
/// they are not [`MarkupKind`] variants.
pub mod text;
/// The click-shaped kinds: PolyLine and Polygon, and the two endings that
/// finish them.
pub mod vertex;

/// Which markup annotation the markup tool is currently drawing.
pub use pdfcer_gui_base::markupkind::MarkupKind;

/// The default border/stroke width, in PDF points, every geometric markup is
/// authored with.
pub const PEN_WIDTH_PTS: f64 = 2.0;

pub use pdfcer_gui_base::markupkind::Geometry;

/// Why a markup gesture committed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The gesture ended where it began: no extent on either axis, or a vertex
    /// run every point of which is the same point. See the module docs on
    /// degenerate input.
    NoExtent,
    /// A coordinate was not finite. Refused rather than authored, because the
    /// alternative is a NaN in an annotation's `/Rect`.
    NotFinite,
    /// The page's device transform is not invertible, so there is no
    /// well-defined page-space position for the gesture. Declining is the only
    /// honest answer; authoring fabricated geometry is not.
    DegeneratePage,
    /// The frame has no page to author onto — a strip whose visible window fell
    /// outside every page, or a document whose pages have not loaded.
    NoPage,
    /// A vertex run too short for its kind: fewer than two for a `/PolyLine`,
    /// fewer than **three** for a `/Polygon`.
    ///
    /// **This is the one place the shell is deliberately stricter than the
    /// engine.** `pdfcer-core`'s `validate_geometry` refuses `vertices.len() < 2`
    /// for both, so a two-vertex `/Polygon` would be accepted and authored: a
    /// closed shape drawn from A to B and back to A, which renders as a single
    /// line and is not a polygon anybody meant. The engine is right to accept it
    /// — it is legal PDF and a CLI caller may have reason — and the shell is
    /// right to refuse it, because a *gesture* that produced it is an operator
    /// who double-clicked one click early.
    TooFewVertices,
    /// The geometry does not describe the kind — a `Band` for `/Ink`, a
    /// `Vertices` for a `/Square`.
    ///
    /// **Structurally unreachable from any gesture**: each family builds its own
    /// [`Geometry`] variant beside the kind it belongs to, and the two are
    /// written on adjacent lines. Refused explicitly anyway, for the reason
    /// [`text::Refusal::NoQuads`] is: an [`Action`] is plain data, it can be
    /// constructed by a test or replayed by a future undo/redo surface, and the
    /// alternative to a named refusal is a panic or a silently wrong annotation.
    Mismatched,
}

pub use pdfcer_gui_properties::markup::CLOUD_INTENSITY;

/// Build the `pdfcer-core` spec one markup gesture authors.
#[must_use]
pub fn spec(kind: MarkupKind, geometry: &Geometry, pen: pen::Pen) -> Option<MarkupSpec> {
    // The pen is a PARAMETER as of 2026-08-17, and this is the seam
    // `MarkupKind::rgb`'s own doc comment named in advance: *"give it a colour
    // and a width from the document's markup state and nothing else in the
    // module changes."* Nothing else in this module did.
    let color = pen.colour_for(kind);
    let width = pen.width_pts;
    // A highlighter shape is a wash: its area takes the colour and it has no
    // outline, so the ellipse or polygon reads as a highlight, not a comment.
    let washed = pen.wash == pen::Wash::Shape;
    let (border, interior) = if washed {
        (None, Some(color))
    } else {
        (Some(color), None)
    };
    match (kind, geometry) {
        (
            MarkupKind::Rectangle | MarkupKind::Ellipse | MarkupKind::Arrow | MarkupKind::Highlight,
            Geometry::Band { start, end },
        ) => Some(band_spec(
            kind, *start, *end, color, width, border, interior,
        )),
        (MarkupKind::PolyLine, Geometry::Vertices(vertices)) => Some(MarkupSpec::PolyLine {
            vertices: vertices.clone(),
            color,
            width,
            // The pen's arrowheads; a freehand stroke with any is routed here.
            endings: pen.ends,
            interior: None,
        }),
        (MarkupKind::Polygon, Geometry::Vertices(vertices)) => Some(MarkupSpec::Polygon {
            vertices: vertices.clone(),
            border,
            interior,
            width,
        }),
        // The revision cloud: `intensity` (see `CLOUD_INTENSITY`) is its only difference from Polygon.
        (MarkupKind::Cloud, Geometry::Vertices(vertices)) => Some(MarkupSpec::Cloud {
            vertices: vertices.clone(),
            border: Some(color),
            // No fill, for the reason every other arm here gives: a filled
            // comment shape hides the drawing it is a comment about, and on a
            // revision cloud that is the *revision* — the thing the cloud was
            // drawn to draw attention to.
            interior: None,
            width,
            intensity: CLOUD_INTENSITY,
        }),
        (MarkupKind::Ink, Geometry::Strokes(strokes)) => Some(MarkupSpec::Ink {
            strokes: strokes.clone(),
            color,
            width,
        }),
        // Every remaining pair is a kind holding another family's geometry. See
        // `Refusal::Mismatched`: unreachable from a gesture, refused rather than
        // guessed.
        _ => None,
    }
}

/// The spec for a two-point band kind; `start` and `end` are the raw gesture corners.
fn band_spec(
    kind: MarkupKind,
    start: (f64, f64),
    end: (f64, f64),
    color: Color,
    width: f64,
    border: Option<Color>,
    interior: Option<Color>,
) -> MarkupSpec {
    let rect = PageRect::from_corners(
        start.0.min(end.0),
        start.1.min(end.1),
        start.0.max(end.0),
        start.1.max(end.1),
    );
    match kind {
        MarkupKind::Rectangle => MarkupSpec::Square {
            rect,
            border: Some(color),
            // No fill. A filled comment shape hides the drawing it is a
            // comment about, which on a CAD sheet is the whole content
            // under it.
            interior: None,
            border_width: width,
            //
            // Named explicitly rather than absorbed by a struct update,
            // for the reason `to_engine_settings` states about the same
            // situation in the print adapter: a `..Default::default()`
            // would have taken this field silently and would take the
            // NEXT one too, which is how a shell comes to ignore a
            // capability the engine grew for it. The compile error this
            // replaced is the whole value of naming every field.
            //
            // The cloud is a SEPARATE control — `RIBBON_IA.md` §5.5's
            // revision-cloud row — and giving Rectangle a cloudy border
            // would change what a shipped control draws without asking.
            border_effect: None,
        },
        MarkupKind::Ellipse => MarkupSpec::Circle {
            rect,
            border,
            interior,
            border_width: width,
        },
        // RAW `start` and `end` — see this function's docs.
        MarkupKind::Arrow => MarkupSpec::Line {
            start,
            end,
            color,
            width,
            // Tail then head, in the operator's own words. `None` at the
            // start is what makes the raw-endpoint rule above
            // load-bearing rather than decorative.
            endings: (LineEnding::None, LineEnding::OpenArrow),
            // An open arrowhead has nothing to fill.
            interior: None,
        },
        // Exactly one quad, always, so `validate_geometry`'s empty-quad
        // refusal is structurally unreachable from this path.
        _ => MarkupSpec::TextMarkup {
            kind: TextMarkupKind::Highlight,
            quads: vec![Quad::from_rect(rect)],
            color,
        },
    }
}

/// [`spec`] with the shipped pen — **for tests and for `apply`'s own
/// falsifier only.**
#[must_use]
pub fn spec_default_pen(kind: MarkupKind, geometry: &Geometry) -> Option<MarkupSpec> {
    spec(kind, geometry, pen::Pen::default())
}

/// The ONE action a completed markup gesture becomes.
pub fn action(
    kind: MarkupKind,
    page: usize,
    geometry: Geometry,
    pen: pen::Pen,
) -> Result<Action, Refusal> {
    if !geometry.coordinates().all(f64::is_finite) {
        return Err(Refusal::NotFinite);
    }
    match (&geometry, kind) {
        (Geometry::Band { start, end }, k) if k.is_band() => check_band(*start, *end, k, pen)?,
        (Geometry::Vertices(points), MarkupKind::PolyLine) => {
            if points.len() < 2 {
                return Err(Refusal::TooFewVertices);
            }
            if all_the_same(points) {
                return Err(Refusal::NoExtent);
            }
        }
        // Polygon and Cloud share this arm, and sharing it is the assertion.
        //
        // A cloud IS a polygon in the file — `MarkupSpec::Cloud` writes
        // `/Subtype /Polygon` and differs only by `/BE` — so a vertex run that
        // is too short for one is too short for the other, by exactly the same
        // argument. Two arms with the same body would be two places for that to
        // stop being true.
        //
        // The engine agrees on the floor for the cloud and not for the polygon:
        // `validate_geometry` refuses `vertices.len() < 3` for `Cloud`
        // (Pass 82.1's *"a two-vertex cloud is a line pretending to be an
        // area"*) and `< 2` for `Polygon`. So this arm is redundant for one
        // kind and load-bearing for the other, and it is written once because
        // the SHELL's reason — the module header's "stricter than the engine"
        // note — is the same for both: a *gesture* that produced two vertices
        // is an operator who double-clicked one click early.
        (Geometry::Vertices(points), MarkupKind::Polygon | MarkupKind::Cloud) => {
            // Three, not two — the module header's "stricter than the engine"
            // note, and `Refusal::TooFewVertices`' own docs.
            if points.len() < 3 {
                return Err(Refusal::TooFewVertices);
            }
            if all_the_same(points) {
                return Err(Refusal::NoExtent);
            }
        }
        (Geometry::Strokes(strokes), MarkupKind::Ink) => {
            // A stroke of one point draws nothing at all: `ink`'s builder emits
            // a `move_to` and then paints, which strokes zero length. The engine
            // would accept it (its guard is `strokes.iter().all(Vec::is_empty)`)
            // and the operator would get an invisible annotation and an undo
            // step. Refused as NoExtent, which is the same fact the band kinds'
            // zero-length drag reports.
            if strokes.iter().all(|s| s.len() < 2) {
                return Err(Refusal::NoExtent);
            }
            if strokes.iter().all(|s| all_the_same(s)) {
                return Err(Refusal::NoExtent);
            }
        }
        // A kind holding another family's geometry — see `Refusal::Mismatched`.
        _ => return Err(Refusal::Mismatched),
    }
    Ok(Action::CommitMarkup {
        page,
        kind,
        geometry,
        pen,
    })
}

/// Refuse a band gesture with no visible extent.
fn check_band(
    start: (f64, f64),
    end: (f64, f64),
    k: MarkupKind,
    pen: pen::Pen,
) -> Result<(), Refusal> {
    // No second threshold, and none in page space. egui's own drag
    // threshold has already separated a click from a drag in SCREEN
    // space; all that is refused here is a drag that ended exactly where
    // it began, which would author a 1-point mark nobody can see. See
    // the module docs.
    if start == end {
        return Err(Refusal::NoExtent);
    }
    // A filled band with no outline — Highlight, or a washed shape —
    // is invisible when flat in either axis.
    let filled_only = k == MarkupKind::Highlight || pen.wash == pen::Wash::Shape;
    if filled_only
        && ((start.0 - end.0).abs() < f64::EPSILON || (start.1 - end.1).abs() < f64::EPSILON)
    {
        return Err(Refusal::NoExtent);
    }
    Ok(())
}

/// Whether every point in a run is the same point.
fn all_the_same(points: &[(f64, f64)]) -> bool {
    points.first().is_none_or(|first| {
        points
            .iter()
            .all(|p| (p.0 - first.0).abs() < f64::EPSILON && (p.1 - first.1).abs() < f64::EPSILON)
    })
}

/// Report a markup gesture that committed nothing, with the reason.
pub fn decline(kind: MarkupKind, page: usize, reason: Refusal) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("markup-declined kind={kind:?} page={page} reason={reason:?}")
    });
}

/// Report a markup that is about to be authored, with its geometry.
pub fn trace_commit(kind: MarkupKind, page: usize, detail: &str) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("markup-commit kind={kind:?} page={page} {detail}")
    });
}

/// The pen's width in **screen** points at this frame's magnification.
pub fn pen_px(mapping: &PageMapping, pen: pen::Pen) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    let width = pen.width_pts as f32;
    let scale = mapping.to_screen(Pos2::new(1.0, 0.0)).x - mapping.to_screen(Pos2::ZERO).x;
    if scale.is_finite() && scale > 0.0 {
        (width * scale).max(1.0)
    } else {
        width.max(1.0)
    }
}

/// The pen colour, as egui sees it.
pub fn pen_color(kind: MarkupKind, pen: pen::Pen) -> Color32 {
    // DOCUMENT COLOUR: the operator's pen, converted for the preview from the
    // exact colour `spec` writes into `/C`, as pdfcer renders it. Deriving it
    // from one source rather than naming a second is what keeps the band the
    // colour of the thing it is previewing.
    pdfcer_gui_base::colourpick::Ink::from(pen.colour_for(kind)).screen()
}

#[cfg(test)]
mod tests;

/// A [`Host`] for this crate's tests: the armed kind is whatever [`testhost::arm`] set.
#[cfg(test)]
pub(crate) mod testhost {
    use super::{Host, MarkupKind};

    const ARMED_KEY: &str = "pdfcer-markup-test-armed"; // ui-text-exempt: test memory id, never displayed

    pub const HOST: Host = Host {
        armed: |ctx| ctx.data(|d| d.get_temp::<Option<MarkupKind>>(egui::Id::new(ARMED_KEY)))?,
        composing: |_| false,
        text_drag: |_, _, _, _| None,
    };

    /// Arm `kind` as the canvas tool's markup kind; `None` arms a non-markup tool.
    pub fn arm(ctx: &egui::Context, kind: Option<MarkupKind>) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new(ARMED_KEY), kind));
    }
}
