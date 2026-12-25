//! # ui-verify-pixels — the pixel oracle
//!
//! The screenshot buffer, PNG in and out, the contrast and ink measures read
//! from it, and the rectangle and error types they speak in. Depends on std
//! alone; `ui-verify` re-exports each module under its old path.

pub mod error;
pub mod geom;
pub mod image;
pub mod pixels;
pub mod png;

/// This crate's source tree, for the harness's staleness guard.
pub const SOURCE_DIR: &str = env!("CARGO_MANIFEST_DIR");
