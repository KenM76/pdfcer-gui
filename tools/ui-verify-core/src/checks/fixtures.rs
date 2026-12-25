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

/// Review mode with the Centre line tool armed, the tool `TWO_LINES` is drawn for.
pub const CENTRE_LINE_INVOKE: &str = "mode.review,measure.centre_line";

/// `fixtures/two-lines.pdf`: two parallel 200 pt lines, 80 pt apart.
pub const TWO_LINES: Fixture = Fixture {
    file: "two-lines.pdf",
    method: "Rebuild it with `python fixtures/two-lines.PROVENANCE.py`.",
    page: PageGeometry {
        width_pt: 400.0,
        height_pt: 300.0,
    },
};
/// On the lower line, (100,100)-(300,100), away from its ends.
pub const TWO_LINES_LOWER: (f64, f64) = (160.0, 100.0);
/// On the upper line, (100,180)-(300,180).
pub const TWO_LINES_UPPER: (f64, f64) = (240.0, 180.0);
