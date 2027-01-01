//! What a render hands back: pixels, or a typed refusal.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-render/renderworker.md`.

use pdfcer_render::{Diagnostics, tiny_skia::Pixmap};

use super::RenderKey;

/// A finished rasterization, ready for the shell to upload as a texture.
pub struct RenderedPixels {
    /// The rasterized page.
    pub pixmap: Pixmap,
    /// Render-time findings for the diagnostics surface.
    ///
    /// The renderer's honesty report — which glyphs were substituted, which
    /// features were skipped, which blends fell back to the wrong space. It
    /// travels with the pixels because a render that produced it and threw it
    /// away would have to be re-run to get it back, and because the surfaces
    /// that read it (`tools.render_diagnostics`, the status-bar disclosure)
    /// are describing *this* raster, not the next one.
    pub diagnostics: Diagnostics,
    /// Everything this render was *of*, so the shell can key its texture.
    ///
    /// One field rather than a copy of each input: the texture's staleness is
    /// decided by comparing this against the key the shell currently wants,
    /// and a hand-copied subset is how an input silently stops being
    /// compared. See [`RenderKey`].
    pub key: RenderKey,
    /// **How long the rasterization itself took.**
    ///
    /// Measured around the `pdfcer_render` call and nothing else — not around
    /// the spawn, not around the channel, not around the texture upload — so
    /// the number answers *"how expensive is this page to draw?"* rather than
    /// *"how busy was the machine?"*. Those are different questions, and the
    /// second one already has an answer in the trace (`render-async-done ms=`
    /// includes the queueing).
    ///
    /// Carried on the result rather than left in the trace because
    /// `tools.render_diagnostics` shows it to the operator, and a number a
    /// surface displays cannot come from a diagnostic line nothing parses.
    /// It matters because ~99 % of render cost is resolution-independent on
    /// dense CAD: *how long* and *at what scale* only mean something
    /// together, which is why the two travel on one struct.
    pub elapsed: std::time::Duration,
    /// Which way it was drawn, for the render notes.
    pub card: crate::rendercard::CardNote,
}

/// What a worker sends back: pixels, a failure, or nothing at all.
pub(super) enum Outcome {
    Done(Box<RenderedPixels>),
    /// Packed for the card on the worker; `land` draws it.
    Scene(Box<crate::rendercard::ScenePixels>),
    Failed(RenderRefusal),
    /// The render observed its cancellation token and stopped early.
    /// Distinguished from a failure so the shell does not report a
    /// deliberate abandonment as a render error.
    Cancelled,
}

/// **Why a render came back with no pixels**, as a fact the shell can act on
/// rather than only repeat.
pub struct RenderRefusal {
    /// What the operator is told, worded by `crate::text::render_refusal`.
    pub reason: RefusalReason,
    /// What the shell is told.
    pub kind: RefusalKind,
}

/// The two kinds of refusal the shell treats differently — O186.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalKind {
    /// **The renderer cannot produce pixels for this page at this scale, and
    /// it never will.** Either the whole-page pixmap exceeds
    /// `pdfcer_render::MAX_PIXMAP_EDGE` ([`pdfcer_render::RenderError::BadRasterSize`])
    /// or the rasterizer's own arithmetic gave out
    /// ([`pdfcer_render::RenderError::RasterizerLimit`]).
    ///
    /// **Monotonic in the scale, which is the whole property that makes it
    /// learnable.** Both limits are overflows of a product of the page's own
    /// extent and the scale, so a page that refused at a scale refuses at
    /// every larger one. That is what lets
    /// `pdfcer_gui::app::state::OpenDoc::learn_raster_ceiling` turn one refusal
    /// into a permanent ceiling instead of a failure the operator meets again
    /// on every notch.
    ///
    /// It is **not** monotonic in the page, which is why the ceiling is
    /// learned per page and never for the document: an E-size sheet was
    /// measured failing at scale 284,964 where a business card reached
    /// 8,053,069.
    BeyondRaster,
    /// Anything else: a content stream that would not decode, a worker that
    /// stopped, a font the engine refused.
    ///
    /// **Must never be learned as a ceiling.** A page that will not decode
    /// fails at *every* scale including the fit zoom, so treating it as a
    /// raster limit would pin the operator's zoom to wherever they happened to
    /// be standing and word it as a magnification limit — a wrong sentence
    /// about a real defect, which is worse than the defect alone.
    Other,
}

/// What a completed render hands back: pixels, or a typed refusal.
///
/// Named rather than spelled out at the three signatures that return it, so a
/// future third member of the error side is one edit rather than four.
pub type RenderOutcome = Result<RenderedPixels, RenderRefusal>;

impl RenderRefusal {
    /// A refusal that says nothing about how far this page can be magnified.
    pub(super) fn other(reason: RefusalReason) -> Self {
        Self {
            reason,
            kind: RefusalKind::Other,
        }
    }

    /// A refusal that **is** this page's magnification limit at this scale.
    pub(super) fn beyond_raster() -> Self {
        Self {
            reason: RefusalReason::PastRasterizer,
            kind: RefusalKind::BeyondRaster,
        }
    }
}

/// What a refusal tells the operator. The shell's own sentences are
/// instructions; the engine's prose passes through only where it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalReason {
    /// The zoom is further in than the rasterizer can draw.
    PastRasterizer,
    /// The page box is empty.
    NoArea,
    /// The worker thread died without reporting.
    WorkerStopped,
    /// The engine's own sentence.
    Engine(String),
}
