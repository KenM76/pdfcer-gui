//! # `pdfcer-gui-objectclip` — what a copy of the selection holds
//!
//! The selection lifted into a clip, the slot every kind of clip is parked in,
//! and the gates and edits a cut, a paste and a duplicate make of it. Nothing
//! here presents a page; the command bodies that call it are
//! `pdfcer-gui-clipverbs`.

#![forbid(unsafe_code)]

/// The annotation half of a selection clip.
pub mod annotclip;
/// The slot, and cut, copy and paste of a selection.
pub mod clipboard;
/// Whether another program wrote the clipboard since pdfcer last copied.
pub mod clipseq;
/// A selection another pdfcer-gui window copied, adopted for a paste here.
pub mod clipshared;
/// Would a cut survive the round trip? Asked before the press.
pub mod cutgate;
/// Ctrl+D: the selection pasted back at the offset, clipboard untouched.
pub mod duplicate;
/// The form-field clipboard: `pdfcer_gui_forms::fieldclip` wired to
/// [`clipboard`]'s slot, which a `/Widget` shares with every other clip kind.
pub mod fieldclip;
/// Copy and cut of parts selected inside a placed drawing.
pub mod formclip;
/// The selection lifted into a clip, for Copy and Duplicate.
pub mod take;
