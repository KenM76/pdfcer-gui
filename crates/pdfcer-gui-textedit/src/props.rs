//! The Properties panel's text sections: the selected text's style, the
//! clicked object's ink, and the offers that follow a refused text edit.
//!
//! The panel body that orders them is `pdfcer-gui`'s `panels::properties`.
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/props.md`.

pub mod installedletter;
pub mod refusedchar;
pub mod text;
pub mod textobject;
pub mod workaround;
