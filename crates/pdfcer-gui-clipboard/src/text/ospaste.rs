//! The words for pasting what another program copied.

use crate::clippaste::dib::DibError;

/// The name a pasted drawing's stamp carries.
#[must_use]
pub const fn pasted_drawing() -> &'static str {
    "Pasted drawing"
}

/// Why a clipboard bitmap could not be decoded.
#[must_use]
pub fn dib_error(e: DibError) -> &'static str {
    match e {
        DibError::Truncated => "the bitmap is shorter than its header says",
        DibError::Unsupported => "it is a kind of bitmap pdfcer does not read",
        DibError::Size => "the bitmap has no area or is impossibly large",
    }
}
