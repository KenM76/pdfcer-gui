//! # `pdfcer-gui-siblings` — the transport between pdfcer-gui windows
//!
//! [`wire`] holds the discovery files, the pipe server and the request
//! format. `pdfcer-gui`'s `app::siblings` decides what a request does.
//!
//! Depends on base, never on `pdfcer-gui`.

pub mod wire;

/// A selection released over another window.
pub mod selectiondrop;
