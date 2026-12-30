//! PDF form fields: the field model the canvas fills (`canvas`: where each
//! widget is, the typing focus, the text and choice editors and the Tab ring),
//! the Forms panel (`panel`), the field clipboard verbs (`fieldclip`), and the
//! field placement and XFA preview windows (`dialogs`). `pdfcer-gui` re-exports them at `canvas::forms`,
//! `panels::forms` and `dialogs::`, draws the per-frame canvas layer, owns the
//! window slots and dispatches the actions. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, viewer};
/// This crate's wording, over the shared catalog it extends.
pub mod text;
/// A form widget's free turn and opacity, read from the file.
pub mod widgetread;

pub mod actions;
/// The picker for what a push button does.
pub mod buttonactionpicker;
pub mod canvas;
pub mod dialogs;
/// Cut, copy and paste of form fields through the app's clipboard slot.
pub mod fieldclip;
/// The Forms ▸ Style band: how the next placed field looks.
pub mod formlookband;
pub mod panel;
/// Tab moves through what the operator clicked on.
pub mod tabnav;
