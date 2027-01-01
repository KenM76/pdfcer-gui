//! # `pdfcer-gui-markuptools` — drawing a markup annotation
//!
//! The gestures (`markup`) turn a drag, a trail, clicks or a text sweep into
//! an action; `markupswatch` and `toolhighlight` draw the controls that set
//! what the next mark looks like; `nodeplan` turns a node-drag frame into the
//! one engine edit it asks for. Nothing here edits a document.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-markuptools/lib.md`.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;

/// What a markup annotation is, and the gestures that draw one.
pub mod markup;
/// The Markup ▸ Style group's pen control.
pub mod markupswatch;
/// The one engine edit a node-drag frame asks for, and its action.
pub mod nodeplan;
/// This crate's wording, beside the shared catalog's.
pub mod text;
/// The highlighter's block in the Properties panel's Tool Options.
pub mod toolhighlight;
