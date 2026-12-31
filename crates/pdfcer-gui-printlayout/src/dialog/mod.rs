//! The print dialog's self-contained parts; `pdfcer_gui_printdialog::print`
//! imports each at its old path.

/// Staple, punch and output tray: the driver's finishing, as pickers.
pub mod finishing;
/// What the password that opened the document allows a print.
pub mod permission;
/// A plain page as its separation plates.
pub mod plates;
