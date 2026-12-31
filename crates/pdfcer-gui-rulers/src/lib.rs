//! The canvas rulers and guides: the gutters, their tick ladder and their
//! drawing ([`rulers`]), and the draggable alignment lines ([`guides`]).
//!
//! The canvas adapts its own geometry and calls these; nothing here knows the
//! armed tool. The guide model and its store are `pdfcer-gui-base`'s.

#![forbid(unsafe_code)]

pub mod guides;
/// The ruler gutters and the tick ladder the drawing grid shares.
pub mod rulers;
