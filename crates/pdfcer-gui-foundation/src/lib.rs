//! # pdfcer-gui-foundation — what every GUI feature crate needs
//!
//! Sits beneath the feature crates (signing first), which sit beneath
//! `pdfcer-gui-base`. Names no other GUI crate. `pdfcer-gui-base` re-exports
//! each module here under its old path, so `crate::diag` still resolves there.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-foundation/lib.md`.

#![forbid(unsafe_code)]

/// The opt-in trace of what the shell actually received.
pub mod diag;

/// A string the operator typed that must never reach a log — one type, and its
/// whole reason for existing is its `Debug`. See its header: a `{:?}` on an
/// action carrying a password writes it into the trace file `tools/ui-verify`
/// keeps as evidence.
pub mod secret;

/// The label and tooltip a command carries.
pub mod commandtext;
