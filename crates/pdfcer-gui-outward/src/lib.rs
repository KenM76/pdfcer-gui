//! # `pdfcer-gui-outward` — what leaves the document
//!
//! [`links`] decides a web link, a `/Launch` and a `/GoToR` against
//! Security ▸ Trust; [`weblink`], [`launch`] and [`trust_sites`] are its
//! prompts; [`handover`] gives the document to Acrobat. The app implements
//! [`links::LinkHost`] and [`handover::HandoverHost`] and keeps the slots.
//!
//! Depends on base, never on `pdfcer-gui`.

pub(crate) use pdfcer_gui_base::diag;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod handover;
pub mod launch;
pub mod links;
pub mod trust_sites;
pub mod weblink;
