//! # `text::panels` — this crate's panel wording, over the shared panel catalog.

pub use pdfcer_gui_base::text::panels::*;

pub mod modelnav;

/// The 3D viewer's walking, gimbal and full screen.
pub mod modelkeys;

/// The 3D viewer's mesh-fit choice and what it says it inferred.
pub mod meshfit;

pub mod modelfigure;

/// The 3D viewer's *Saved views* menu.
pub mod savedviews;

/// The 3D viewer's phone layout.
pub mod modelphone;
