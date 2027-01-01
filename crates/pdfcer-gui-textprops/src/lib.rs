//! The Properties panel's text sections: the selected text's style, the
//! clicked object's ink, and the offers that follow a refused text edit.
//!
//! The panel body that orders them is `pdfcer_gui_panels::properties`.
//! Design and rationale: `docs/modules/pdfcer-gui-textprops/lib.md`.

#![forbid(unsafe_code)]

pub mod installedletter;
pub mod refusedchar;
pub mod selected;
pub mod spacing;
pub mod text;
pub mod textobject;
pub mod workaround;
