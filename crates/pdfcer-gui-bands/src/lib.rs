//! # `pdfcer-gui-bands` — the ribbon's Font and Markup controls and the armed-tool banner
//!
//! Each renderer draws one custom ribbon item, or the dock's strip, and hands
//! back what the operator chose; none of them writes to a document or a setting.

#![forbid(unsafe_code)]

/// The Format ▸ Font controls: a face chooser, a size field and a colour swatch.
pub mod fontband;
/// The Format ▸ Markup controls, which restyle a mark already on the page.
pub mod markupband;
/// The View ▸ Display blend slider; it changes what is on screen and nothing
/// else.
pub mod ocrband;
mod spacingband;
/// The one-line status of the armed tool.
pub mod toolstatus;
/// The Edit ▸ Content word-gap switch and slider; reports a ratio on release.
pub mod wordgapband;
