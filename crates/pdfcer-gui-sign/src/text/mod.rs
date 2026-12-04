//! # text — the Sign feature's wording
//!
//! The catalog for this crate, under the same rule as `pdfcer-gui-base`'s
//! `text`: no operator-visible string is written anywhere else in the crate.

/// Security ▸ Add archive time-stamp….
pub mod archive;
/// The *Create a digital ID* form in the Sign window.
pub mod digital_id;
/// Security ▸ Add validation evidence….
pub mod evidence;
/// Every operator-facing string on the control that SIGNS a document — the
/// write side of a subject whose read side is `text::security` (what a document
/// says about its protection) and `text::trust` (what pdfcer could and could
/// not check about a signature that already exists), both in `pdfcer-gui-base`.
pub mod sign;
/// The Sign window's picture in a visible signature.
pub mod sign_picture;
