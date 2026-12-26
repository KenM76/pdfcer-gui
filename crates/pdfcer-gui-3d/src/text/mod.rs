//! The 3D viewer's wording that only the viewer shows.

/// The 3D viewer's lens choice.
pub mod model3dlens;
/// The 3D viewer's light strength, aimed sun and lamp cost.
pub mod model3dlight;
/// The 3D viewer's light-level colouring and its legend.
pub mod model3dmap;
/// The 3D viewer's measure tool.
pub mod model3dmeasure;
/// How the 3D viewer's face, edge and corner measure says its figures.
pub mod model3dreadout;
/// The 3D viewer's face, edge and corner measure.
pub mod model3dselect;

pub use pdfcer_gui_base::text::*;

/// The question asked before a document with an open 3D window closes.
pub mod model3dclose;

/// This crate's panel wording, over the shared panel catalog.
pub mod panels;

/// The 3D viewer's options tabs and its Picture tab.
pub mod model3dshot;
