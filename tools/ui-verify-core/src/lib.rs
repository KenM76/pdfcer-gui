//! ui-verify-core — the harness every ui-verify check crate drives the
//! application through: launching it, scripted and real input, the trace, the
//! coordinate seam, sandboxing, capture, the [`check::Check`] contract and the
//! drive helpers more than one check family uses.
//!
//! Contract: nothing here names a check. A check crate depends on this one and
//! on nothing else of the harness; `ui-verify` registers the checks.
//!
//! Design and rationale: `docs/modules/ui-verify-core/lib.md`.

pub mod capture;
pub mod check;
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

/// This crate's source directory, for the bin's staleness guard.
pub const SOURCE_DIR: &str = env!("CARGO_MANIFEST_DIR");
