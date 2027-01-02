//! Finding the operator's Acrobat ([`viewer`]), asking before the document is
//! handed to it ([`prompt`]), and the save, launch and close that follow
//! ([`handover`]). The app implements [`handover::HandoverHost`] and keeps the
//! question's slot.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-acrobat/lib.md`.

#![forbid(unsafe_code)]

pub mod handover;
pub mod prompt;
pub mod text;
pub mod viewer;
