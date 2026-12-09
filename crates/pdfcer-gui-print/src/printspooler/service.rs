//! The print-service device: a PDF handed to the operating system's print
//! service, whose own dialog then picks the printer, copies and sides
//! (`pdfcer_print::service`). It is the only device on Android. A desktop build
//! lists it only under [`DIAG_FILE`], and writes the PDF to that file.

use pdfcer_print::compose::{RasterOptions, RasterSheet, raster_sheets};
use pdfcer_print::service;
use pdfcer_render::tiny_skia;

use super::probe::{Caps, DeviceReport};
use super::{DeviceFeatures, DeviceGeometry, PageBitmap, PaperChoice, Printer, Unavailable};

/// Names the file a desktop build writes the handed PDF to, and lists the device.
pub const DIAG_FILE: &str = "PDFCER_DIAG_PRINT_SERVICE"; // ui-text-exempt: an environment variable name, never displayed

/// Whether the device is offered: always on Android, else only under [`DIAG_FILE`].
pub fn listed() -> bool {
    cfg!(target_os = "android") || (crate::diag::enabled() && std::env::var_os(DIAG_FILE).is_some())
}

/// Whether `printer` names this device.
pub fn is_service(printer: &str) -> bool {
    printer == service::PRINTER_NAME
}

/// The device as the printer list shows it.
pub fn printer() -> Printer {
    Printer {
        name: service::PRINTER_NAME.to_owned(),
        driver: String::new(),
        port: String::new(),
        is_default: true,
    }
}

/// The sheets it offers. No duplex and one copy: the service's dialog owns both.
pub fn report() -> DeviceReport {
    DeviceReport {
        features: DeviceFeatures {
            max_copies: 1,
            ..DeviceFeatures::default()
        },
        forms: service::forms()
            .iter()
            .map(super::device::form_from_engine)
            .collect(),
    }
}

/// The geometry of `paper`: the whole sheet is printable.
pub fn caps(paper: PaperChoice) -> Result<Caps, Unavailable> {
    service::caps(super::to_engine_paper(paper)).map_err(|e| Unavailable::Device(e.to_string()))
}

/// `bitmaps` laid on `device`'s sheets at `dpi` and written as a PDF, one page
/// per sheet; a sheet marked in `plated` is written as a grey plate.
pub fn raster_pdf(
    bitmaps: &[PageBitmap],
    plated: &[bool],
    device: &DeviceGeometry,
    dpi: u32,
) -> Result<Vec<u8>, String> {
    let px_per_pt = f64::from(dpi) / 72.0;
    let sheets = bitmaps
        .iter()
        .map(|b| on_sheet(b, device, px_per_pt))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| crate::text::print::impose::impose_sheet_too_large().to_owned())?;
    let raster: Vec<RasterSheet<'_>> = sheets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let make = if plated.get(i).copied().unwrap_or(false) {
                RasterSheet::plate
            } else {
                RasterSheet::rgb
            };
            make(s.data(), s.width(), s.height(), device.physical_pt)
        })
        .collect();
    raster_sheets(&raster, &RasterOptions::default()).map_err(|e| e.to_string())
}

/// One sheet: white, with `bitmap` drawn where its placement puts it.
fn on_sheet(
    bitmap: &PageBitmap,
    device: &DeviceGeometry,
    px_per_pt: f64,
) -> Option<tiny_skia::Pixmap> {
    let px = |v: f64| (v * px_per_pt).round();
    let mut sheet = tiny_skia::Pixmap::new(
        px(device.physical_pt.0).max(1.0) as u32,
        px(device.physical_pt.1).max(1.0) as u32,
    )?;
    sheet.fill(tiny_skia::Color::WHITE);
    let page = tiny_skia::PixmapRef::from_bytes(&bitmap.rgba, bitmap.width, bitmap.height)?;
    sheet.draw_pixmap(
        px(device.offset_pt.0 + bitmap.placement.offset_x_pt) as i32,
        px(device.offset_pt.1 + bitmap.placement.offset_y_pt) as i32,
        page,
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );
    Some(sheet)
}

/// Writes `pdf` to the [`DIAG_FILE`] file; `None` when the switch is unset.
pub fn diag_write(pdf: &[u8]) -> Option<Result<(), String>> {
    let path = std::env::var_os(DIAG_FILE).filter(|_| crate::diag::enabled())?;
    crate::diag::trace(|| format!("print-service-pdf bytes={}", pdf.len())); // ui-text-exempt: diagnostic trace
    Some(std::fs::write(path, pdf).map_err(|e| e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{DeviceGeometry, PageBitmap, raster_pdf};
    use crate::printspooler::Placement;

    fn bitmap(width: u32, height: u32) -> PageBitmap {
        PageBitmap {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
            placement: Placement {
                scale: 1.0,
                offset_x_pt: 36.0,
                offset_y_pt: 36.0,
                clipped: false,
            },
            page_pt: (72.0, 72.0),
            metafile: None,
            image_reason: None,
            tally: Default::default(),
        }
    }

    #[test]
    fn two_bitmaps_write_two_letter_sheets() {
        let letter = DeviceGeometry {
            dpi: (72, 72),
            printable_pt: (612.0, 792.0),
            physical_pt: (612.0, 792.0),
            offset_pt: (0.0, 0.0),
        };
        let pdf = raster_pdf(
            &[bitmap(72, 72), bitmap(72, 72)],
            &[false, true],
            &letter,
            72,
        )
        .expect("two sheets compose");
        let text = String::from_utf8_lossy(&pdf);
        assert!(pdf.starts_with(b"%PDF"));
        assert!(text.contains("/Count 2"), "two pages");
        assert!(text.contains("612"), "a Letter MediaBox");
    }
}
