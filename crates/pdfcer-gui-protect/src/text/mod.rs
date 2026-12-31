//! The wording of the Encrypt / Permissions window, and the shared catalog it
//! draws on.

pub use pdfcer_gui_base::text::*;

/// Every word the two controls that **write** protection into a file say. The
/// read side is [`security`], whose wording this module's callers use verbatim
/// wherever one fact serves both.
pub mod protect;
