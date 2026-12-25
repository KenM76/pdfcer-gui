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

/// `fixtures/link-edit.pdf`: one page carrying one link at `[100 180 300 220]`.
pub const LINK_EDIT: Fixture = Fixture {
    file: "link-edit.pdf",
    method: "Rebuild it with `python fixtures/link-edit.PROVENANCE.py`.",
    page: PageGeometry {
        width_pt: 400.0,
        height_pt: 400.0,
    },
};
/// Inside `LINK_EDIT`'s link.
pub const LINK_EDIT_ON_LINK: (f64, f64) = (200.0, 200.0);

/// A one-page PDF painting `inks` distinct `/Separation` inks, each twice so a
/// per-fill tally would read 2 rather than 1. Page group CMYK, so the
/// colorant buffer is engaged.
pub fn spots_pdf(inks: usize) -> Vec<u8> {
    let spaces: String = (0..inks)
        .map(|i| {
            format!(
                "/CS{i} [/Separation /Ink{i} /DeviceCMYK \
                 << /FunctionType 2 /Domain [0 1] /C0 [0 0 0 0] /C1 [0 0.5 1 0] /N 1 >>] "
            )
        })
        .collect();
    let content: String = (0..inks)
        .map(|i| {
            format!(
                "/CS{i} cs 1 scn {x} 10 10 10 re f {x} 30 10 10 re f\n",
                x = 10 + 20 * i
            )
        })
        .collect();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 200 100] >>".to_owned(),
        format!(
            "<< /Type /Page /Parent 2 0 R /Contents 4 0 R \
             /Group << /S /Transparency /CS /DeviceCMYK >> \
             /Resources << /ColorSpace << {spaces}>> >> >>"
        ),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for off in offsets {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    out
}

/// `fixtures/non-navigation-links.pdf`: four links that do not navigate within
/// the document (web, remote file, launch, named).
pub const NON_NAVIGATION_LINKS: Fixture = Fixture {
    file: "non-navigation-links.pdf",
    method: "Checked in; its four links are listed by `pdfcer list-links`.",
    page: PageGeometry {
        width_pt: 612.0,
        height_pt: 792.0,
    },
};

/// `fixtures/drawing-sheets.pdf`: A3-landscape drawing sheets.
pub const DRAWING_SHEETS: Fixture = Fixture {
    file: "drawing-sheets.pdf",
    method: "Rebuild it with `python fixtures/drawing-sheets.PROVENANCE.py`.",
    page: PageGeometry {
        width_pt: 420.0,
        height_pt: 297.0,
    },
};
