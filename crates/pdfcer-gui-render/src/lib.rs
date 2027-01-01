//! Turning a page into pixels: the background render worker and its key, the
//! tier and region arithmetic, the raster caches and textures, the graphics
//! card path, and the ledger of uploads under memory pressure.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-render/lib.md`.

#![forbid(unsafe_code)]

/// What each graphics-card path last did on this machine.
pub mod cardstatus;

/// The pixel proof that "line weights off" thins a drawing, in the right
/// direction. Tests only.
mod hairline;

/// Every egui texture upload, and what each was a picture of when a GL error
/// was read.
pub mod pressure;

/// Rendered pixmaps into egui textures, and what each upload is a picture of.
pub mod raster;

/// The per-page raster scale this document has been measured unable to reach,
/// so zoom stops there instead of showing an error.
pub mod rasterceiling;

/// The window's rectangle in PDF user space: the region tier's one conversion.
pub mod rasterregion;

/// Whole page, or just the window: the tier decision, made from numbers.
pub mod rasterstrategy;

/// A canvas page drawn on the graphics card, and the reason when it is not.
pub mod rendercard;

/// Several pages at once, and what an undrawn one says.
pub mod renderstrip;

/// The background render thread: one page raster at a time, cancellable, and
/// a typed refusal when there are no pixels.
pub mod renderworker;

/// The texture cache behind a continuous strip of pages, under a texel budget.
pub mod stripcache;

#[cfg(test)]
mod testpage;

/// Every string the page renderer puts on screen.
pub mod text;
