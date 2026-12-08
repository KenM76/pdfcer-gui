//! # ui-verify — verification that drives the running application
//!
//! ## The standing rule this crate exists to serve
//!
//! `GUI_ROADMAP.md` § "A standing rule this investigation earned":
//!
//! Design and rationale: `docs/modules/ui-verify/lib.md`.

pub mod capture;
pub mod checks;
pub mod coords;
/// The pixel oracle and its value types, from `ui-verify-pixels`.
pub use ui_verify_pixels::{bail, error, geom, image, pixels, png};
pub mod fixture;
pub mod input;
pub mod launch;
pub mod profile;
pub mod report;
pub mod sandbox;
pub mod sys;
pub mod trace;
