//! The signature windows: Sign (`sign`), *Sign here* (`handsign`), the warning
//! before a save that invalidates a signature (`signature`), Add validation
//! evidence (`evidence`) and Add archive time-stamp (`archive`). `pdfcer-gui`
//! owns their slots, opens them and applies the actions they queue; it
//! re-exports each at `dialogs::`. App-only answers arrive through
//! [`host::Host`]. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

#[cfg(feature = "signing")]
pub(crate) use pdfcer_gui_base::secret;
pub(crate) use pdfcer_gui_base::{diag, text};

pub mod host;

#[cfg(feature = "timestamp")]
pub mod archive;
#[cfg(feature = "signing")]
pub mod evidence;
pub mod handsign;
#[cfg(feature = "signing")]
pub mod sign;
pub mod signature;
