//! # `pdfcer-gui-measure` — the measure tools and ce dimensions
//!
//! The picks each measure tool takes and the preview it draws, the drags on a
//! placed ce dimension, the Dimension groups panel, the measure tools'
//! options, the Set-scale window and the rulers. `pdfcer-gui` re-exports every
//! module at its old path and keeps what names the armed tool, the panel host or the dispatch:
//! the armed measure kind reaches this crate as a value
//! (`Option<MeasureKind>`), a corner drag's meaning as a `VertexIntent` and a
//! drag's release as `complete: bool`.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-measure/lib.md`.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

/// The placement and corner drags on a selected ce dimension.
/// The ce-dimension verbs, run through the application's edit funnel.
pub mod actions;
/// The display switch a selected ce dimension offers.
pub mod dimdisplay;
pub mod dimdrag;

/// The Dimension groups panel.
pub mod dimension_groups;
/// The extension-line grips on a selected linear ce dimension.
pub mod dimext;
/// The selected ce dimension's text, as a grab target.
pub mod dimlabel;
/// The engine's bake of a ce dimension mid-drag, and the patch it paints.
pub mod dimpreview;
pub mod guides;
/// Showing what a measuring click will pick, before it picks it.
pub mod measurehover;
/// The application's edit funnel, as the pointers this crate's verbs call.
pub use pdfcer_gui_funnel as funnel;
/// The measure tools: the picks, their state between frames and what they draw.
pub mod measure;
/// The ruler gutters and the tick ladder the drawing grid shares.
pub mod rulers;
/// The Set-scale window: what a ce dimension's number means.
pub mod scale_dialog;
/// The measure tools' group and direction rows in Properties ▸ Tool options.
pub mod tooldim;
