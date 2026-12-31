//! PDF form fields: the field model the canvas fills (`canvas`: where each
//! widget is, the typing focus, the text and choice editors and the Tab ring),
//! the Forms panel (`panel`) and the field clipboard verbs (`fieldclip`). The
//! form windows and the verbs that change a field are
//! `pdfcer-gui-formdialogs`, which depends on this crate and never the
//! reverse. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, viewer};
/// This crate's wording, over the shared catalog it extends.
pub mod text;
/// A form widget's free turn and opacity, read from the file.
pub mod widgetread;

/// The picker for what a push button does.
pub mod buttonactionpicker;
pub mod canvas;
/// Cut, copy and paste of form fields through the app's clipboard slot.
pub mod fieldclip;
/// The Forms ▸ Style band: how the next placed field looks.
pub mod formlookband;
pub mod panel;
/// Tab moves through what the operator clicked on.
pub mod tabnav;
