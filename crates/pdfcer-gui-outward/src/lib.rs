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

/// The prompt before handing the document to Acrobat.
pub mod acrobatprompt;
pub mod handover;
pub mod launch;
pub mod links;
/// A link's target and border, read from the file.
pub mod outward;
pub mod trust_sites;
pub mod weblink;

/// Does this document reach outside itself?
pub mod reachout;
