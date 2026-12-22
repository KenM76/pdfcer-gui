//! PDF form fields: the field model the canvas fills (`canvas`: where each
//! widget is, the typing focus, the text and choice editors and the Tab ring)
//! and the Forms panel (`panel`). `pdfcer-gui` re-exports them at
//! `canvas::forms` and `panels::forms`, draws the per-frame canvas layer and
//! dispatches the actions. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{diag, text, viewer};

pub mod actions;
pub mod canvas;
pub mod panel;
