//! Fixtures more than one check family drives, as the `Fixture` records
//! `dimdrive` launches on.

use crate::checks::dimdrive::Fixture;
use crate::coords::PageGeometry;

/// `fixtures/ocr-layer.pdf`: a page with an invisible OCR text layer.
pub const OCR_LAYER: Fixture = Fixture {
    file: "ocr-layer.pdf",
    method: "Regenerate it: python tools/gen-ocr-layer-fixture.py.",
    page: PageGeometry {
        width_pt: 612.0,
        height_pt: 792.0,
    },
};
