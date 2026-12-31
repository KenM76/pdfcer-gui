//! What a file keeps that its owner may want gone, and what it says about its
//! encryption: Remove metadata ([`remove_metadata`], its window in
//! [`dialogs`]), Remove old passwords ([`purge_passwords`]), edits under RC4
//! ([`rc4`]) and the notes on open and after a save ([`keyless`]).
//!
//! The two removals write a copy and leave the open document unchanged.

#![forbid(unsafe_code)]

pub mod dialogs;
/// The notes for a file opened without the password its attachments need.
pub mod keyless;
/// Security ▸ Remove old passwords…, written as a copy.
pub mod purge_passwords;
/// Edits to a document kept under RC4, on request only: the File command,
/// its condition and the notes on open and after a save.
pub mod rc4;
/// **Remove metadata** — the chosen items stripped, written as a copy.
pub mod remove_metadata;
pub mod text;
