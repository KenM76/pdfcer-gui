//! # ui-verify — verification that drives the running application
//!
//! ## The standing rule this crate exists to serve
//!
//! `GUI_ROADMAP.md` § "A standing rule this investigation earned":
//!
//! Design and rationale: `docs/modules/ui-verify/lib.md`.

pub mod checks;
/// The harness, from `ui-verify-core`, at the paths every check names.
pub use ui_verify_core::{
    bail, capture, coords, error, fixture, geom, image, input, launch, pixels, png, profile,
    report, sandbox, sys, trace,
};
