//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// The words for **content that is in the file but not on the
/// sheet** — the census window's copy. Its header carries the sentence the
/// whole module exists for: off-page marks do not render and are still
/// extractable, so the disclosure leads with WHAT THEY SAY rather than with a
/// count. Consumed by `pdfcer_gui::dialogs::offpage` and
/// `pdfcer_gui::app::actions::offpage`.
pub mod offpage;
/// This crate's share of the `redact` wording.
pub mod redact;
/// This crate's share of the `region` wording.
pub mod region;
