//! ui-verify-optimize — ui-verify's optimize checks: the Optimize window (compact, pictures, fonts, reach, target version), and embedding, unembedding and subsetting fonts.
//!
//! Contract: depends on `ui-verify-core` and on no other check family. The
//! `ui-verify` bin registers these checks in its roster, in its order.

pub mod checks;
/// The harness, from `ui-verify-core`, at the paths every check names.
pub use ui_verify_core::{
    bail, capture, coords, error, fixture, geom, image, input, launch, pixels, png, profile,
    report, sandbox, sys, trace,
};

/// This crate's source directory, for the bin's staleness guard.
pub const SOURCE_DIR: &str = env!("CARGO_MANIFEST_DIR");
