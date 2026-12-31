//! This crate's wording. The RC4 sentences are `pdfcer_gui_base::text::rc4`.

/// The keyless-open and keyless-save notes.
pub mod keyless;
/// Remove metadata: the command, the window, the refusals and the receipt.
pub mod metadata;
/// Remove old passwords: the picker, the refusals and the receipt.
pub mod purge_passwords;
