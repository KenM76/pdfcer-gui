//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// This crate's panel wording, over the shared panel catalog.
pub mod panels;

/// **What this shell says about a digital signature before and after it
/// writes.** The claim-bearing area of the catalog: every sentence is a
/// translation of a distinction `pdfcer-core`'s `signature` module draws, and
/// its header carries the three things no string in it is allowed to say.
/// Consumed by `pdfcer_gui_signdialog::signature` and `pdfcer_gui::app::save`.
pub mod signature;

/// The *Sign here* window.
pub mod handsign;
