//! # pdfcer-gui-ocr — Recognise text: its logic and its wording
//!
//! Paired with the engine's `pdfcer-ocr-host`. Depends on
//! `pdfcer-gui-foundation` and the engine, never on `pdfcer-gui-base`, which
//! re-exports each module here under its old path.

#![forbid(unsafe_code)]

/// OCR: what image the recogniser is shown, the thread it runs on, and the
/// named refusals it can come back with. It authors no PDF — `pdfcer-core`'s
/// `ocr::layer` writes the invisible mode-3 sandwich. See its header for why
/// recognition reads the document as it was OPENED, and for the y-flip it
/// deliberately does not perform.
pub mod ocr;

/// The colour recognised text is drawn in.
pub mod ocrlayerpref;

/// What Recognise text says.
pub mod text;

/// Recognise text's option groups: enlarge before reading, and the output.
pub mod widgets;
