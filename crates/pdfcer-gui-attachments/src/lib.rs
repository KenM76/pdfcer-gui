//! # `pdfcer-gui-attachments` — files and 3D models living inside the document
//!
//! The verbs behind the Attachments panel: attach, paste, remove and save out
//! an embedded file; insert, save, mesh and re-poster a 3D model. Every edit
//! goes through the app's funnel ([`Host::edit`]); the pickers and the draw
//! layer are the app's too. `pdfcer-gui` re-exports [`attachments`] and
//! [`models`] at `app::actions` and fills [`Host`] once, in
//! `app::actions::attaching`. [`dialogs`] holds the 3D model windows.
//!
//! Depends on base, never on `pdfcer-gui`. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use pdfcer_edit_error::EditError;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;
use pdfcer_vector::markup_options::MarkupOptions;

pub(crate) use pdfcer_gui_base::diag;
pub(crate) use pdfcer_gui_base::editdisclosure::{
    EditDisclosure, record_edit_disclosure, record_note,
};
/// This crate's wording, over the shared catalog it extends.
pub mod text;

pub mod attachments;
pub mod dialogs;
mod model_insert;
pub mod models;

/// The options that put a mark on its draw layer, and the layer's receipt.
pub type Layered = (MarkupOptions, Option<String>);

/// What the verbs need from the app. Each picker answers `None` when the
/// operator cancelled or the build cannot ask.
#[derive(Clone, Copy)]
pub struct Host {
    /// The edit funnel every mutating verb runs through.
    pub edit: Funnel<EditError>,
    /// The draw layer a placed model joins, and its receipt; `None` declines
    /// the placement (the app has already said why).
    pub draw_layer: fn(&OpenDoc, &str, MarkupOptions) -> Option<Layered>,
    /// The file to attach.
    pub pick_attachment_source: fn() -> Option<PathBuf>,
    /// Where a saved attachment or model goes, from a suggested path.
    pub pick_attachment_target: fn(&Path) -> Option<PathBuf>,
    /// Where a model's mesh goes; an `.obj` ending chooses OBJ.
    pub pick_mesh_target: fn(&Path) -> Option<PathBuf>,
    /// Where a viewer picture goes; `true` for a 360° sphere.
    pub pick_picture_target: fn(&Path, bool) -> Option<PathBuf>,
    /// The picture a poster is made from, under a window title.
    pub pick_image_source: fn(&str) -> Option<PathBuf>,
}
