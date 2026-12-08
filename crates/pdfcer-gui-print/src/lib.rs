//! # pdfcer-gui-print — printing: its logic and its wording
//!
//! Paired with the engine's `pdfcer-print`. Depends on
//! `pdfcer-gui-foundation` and the engine, never on `pdfcer-gui-base`, which
//! re-exports each module here under its old path.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_foundation::{diag, units};

/// The one module that knows `pdfcer-print` exists.
pub mod printspooler;

/// Poster printing: one page across many sheets, with a band along each
/// sheet's top and left for cut marks and the assembly label, and the drawing
/// of both. The tiling is `pdfcer_print::imposition::plan_poster`'s.
pub mod poster;

/// Text and lines drawn into a composed sheet's bitmap: poster labels and
/// booklet instructions, in pdfcer's bundled standard-14 faces.
pub mod sheettext;

/// N-up and booklet printing: several pages on one sheet, and the drawing
/// of that sheet. The layouts are `pdfcer_print::imposition`'s.
pub mod imposition;

/// Which parts of a rendered print sheet actually carry ink.
pub mod printink;

/// The region names the print dialog publishes for the driving harness.
pub mod printregions;

/// What a print-preview bitmap is a picture of.
pub mod printpreviewkey;

/// What the operator has actually LOOKED at in the print preview.
pub mod printverdicts;

/// The print preview's arithmetic, with no dialog in it.
pub mod printgeometry;

/// Pick the print sheet from the pages.
pub mod printautopaper;

/// Where the page sits on the print paper.
pub mod printposition;

/// The names a saved print setting may take.
pub mod presetname;

/// The print dialog's parts that reach neither the dialog nor the document
/// it prints.
pub mod dialog;

/// What printing says.
pub mod text;
