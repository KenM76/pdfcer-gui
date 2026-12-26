//! The signature windows: Sign (`sign`), *Sign here* (`handsign`), the warning
//! before a save that invalidates a signature (`signature`), Add validation
//! evidence (`evidence`), Add archive time-stamp (`archive`), the
//! Encrypt / Permissions window (`protect`) and the Signatures panel
//! (`signatures`). `pdfcer-gui` owns their slots, opens them and applies the
//! actions they queue; it re-exports each at `dialogs::`, and the panel at
//! `panels::signatures`. App-only answers arrive through [`host::Host`]. See
//! `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;
#[cfg(feature = "signing")]
pub(crate) use pdfcer_gui_base::secret;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod host;

#[cfg(feature = "timestamp")]
pub mod archive;
#[cfg(feature = "signing")]
pub mod evidence;
pub mod handsign;
pub mod protect;
#[cfg(feature = "signing")]
pub mod sign;
pub mod signature;
pub mod signatures;
pub mod verbs;
