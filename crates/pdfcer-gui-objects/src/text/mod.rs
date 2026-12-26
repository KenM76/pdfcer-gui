//! # `text` — this crate's wording, over the shared catalog it extends.

pub use pdfcer_gui_base::text::*;

/// Format ▸ Nodes: the sentence for selected nodes a press left alone.
pub mod nodeshape;
/// What another PDF's page placed into a page's content says.
pub mod pagecontent;

/// This crate's panel wording, over the shared panel catalog.
pub mod panels;

/// This crate's `images` wording, over the shared catalog's.
pub mod images;

/// This crate's `grouping` wording, over the shared catalog's.
pub mod grouping;

/// This crate's `placing` wording, over the shared catalog's.
pub mod placing;

/// This crate's `runmerge` wording, over the shared catalog's.
pub mod runmerge;

/// This crate's `runsplit` wording, over the shared catalog's.
pub mod runsplit;

/// This crate's `deleting` wording, over the shared catalog's.
pub mod deleting;
