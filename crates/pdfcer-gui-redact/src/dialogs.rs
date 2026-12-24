//! # `dialogs` — the redaction windows
//!
//! [`redact`] applies the marks; [`offpage`] lists and cuts what is drawn
//! off the sheet.

pub mod offpage;
pub mod redact;
/// Redact outside the region: which pages, and the outside hatched meanwhile.
pub mod redact_outside;
