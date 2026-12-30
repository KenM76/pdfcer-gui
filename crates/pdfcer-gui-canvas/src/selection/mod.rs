//! # `canvas::selection` — the selection STATE, and the invariant it exists to hold
//!
//! ## The two halves of this module, and the seam between them
//!
//! [`identity`] holds what a selection **is**: [`Selection`],
//! [`SelectionLevel`], [`ClickHit`] and [`EscapeOutcome`] — four `Copy` types
//! which between them cannot name a place on the screen. That file carries the
//! *"selection is an identity, not a position"* argument in full, because it is
//! an argument about the shape of a **type** and is answered by reading four
//! field declarations.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-canvas/selection/mod.md`.

/// Clicking the things pdfcer itself put on the page — stamps, notes, shapes
/// and ce dimensions. A sibling of [`identity`], not a variant of it: an
/// annotation is addressed by a STABLE `ObjId` where page content is addressed
/// by a paint-order index, and the four ways the two differ are tabulated in
/// its header.
pub mod annot;
pub mod groupmates;
pub mod markshape;

#[cfg(test)]
use pdfcer_gui_base::canvastarget::TargetId;

// The selection algebra's assertions; see its header for why the tests are a
// seam of their own.
#[cfg(test)]
mod tests;
