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

/// The answer a preference group gives about a line, and the plain groups.
pub mod prefkeys;

/// A string the operator typed that must never reach a log — one type, and its
/// whole reason for existing is its `Debug`. See its header: a `{:?}` on an
/// action carrying a password writes it into the trace file `tools/ui-verify`
/// keeps as evidence.
pub mod secret;

/// A paragraph's line spacing as the operator chooses it.
pub mod linespacing;

/// Where an address goes on a platform whose entry point opens it.
pub mod opener;

/// A path's file name, for any sentence that names a file.
pub mod filename;

/// The label and tooltip a command carries.
pub mod commandtext;

/// Sentences more than one feature crate says.
pub mod text;

/// One engine verb per item, folded into one undo step.
pub mod foldeach;

/// A canvas rectangle as fractions of its page; the application fills it.
pub mod pagefracs;

/// A point, a displacement and a box on a page, in `f64`.
pub mod pagespace;

// Screen lines and boxes whose ends are far outside the window.
pub mod farlines;

/// **The one length-conversion table for this program.**
///
/// Points to millimetres, inches, metres or any other engine [`Unit`], and
/// back. Every operator-facing length goes through it, and the gate
/// `tools/gates/check-unit-conversion.sh` fails the build when a second copy
/// of the constant appears anywhere under any GUI crate's `src/`.
///
/// It exists because of a measured defect, not for tidiness: a sheet of
/// exactly 210.5 mm rendered `210` in the page-thumbnail tooltip and `211`
/// in the print dialogue. Both surfaces computed the same value; they disagreed
/// on the ROUNDING RULE, because half the program wrote `.round()` (half away
/// from zero, the CAD convention) and the other half wrote `{:.0}` in a format
/// string, which is Rust's default and rounds half to even. The module's header
/// argues that choice rather than leaving it to whichever spelling a caller
/// reached for.
///
/// [`Unit`]: pdfcer_dimension::Unit
pub mod units;

/// The decode budget and the CJK faces this computer lends the renderer.
pub mod machine;

/// The operator's render limits as the renderer takes them.
pub mod renderlimits;
