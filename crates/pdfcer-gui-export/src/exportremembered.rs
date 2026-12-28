//! **What the three export windows remember between jobs** —
//! `OPERATOR_REQUESTS.md` **O196**, the operator's words of 2026-09-13:
//!
//! Design and rationale: `docs/modules/pdfcer-gui-export/exportremembered.md`.

use pdfcer_gui_prefs::prefs::exporting;
use pdfcer_gui_prefs::prefs::{
    ExportDxfPrefs, ExportImagePrefs, ExportTablePrefs, ExportTextPrefs, Prefs,
};

/// Persist the Export-image window's habits.
pub fn remember_image(habits: ExportImagePrefs, prefs: &mut Prefs) {
    if prefs.export.image == habits {
        return;
    }
    prefs.export.image = habits;
    let saved = prefs.save();
    let image = &prefs.export.image;
    pdfcer_gui_base::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "export-image-remembered saved={} format={} scope={} dpi={} transparent={} quality={} keep_text={}",
            saved.is_ok(),
            exporting::image_format_key(image.format),
            // The same reduction the preferences file performs, and it must be
            // the same one: a check that reads this line and then reads the
            // file would otherwise see `Typed` disclosed here and `current` on
            // disk, and conclude the write had gone wrong.
            exporting::page_scope_key_or(image.scope, ExportImagePrefs::default().scope),
            image.dpi,
            u8::from(image.transparent),
            image.quality,
            u8::from(image.keep_text),
        )
    });
}

/// Persist the Export-text window's habits.
pub fn remember_text(habits: ExportTextPrefs, prefs: &mut Prefs) {
    if prefs.export.text == habits {
        return;
    }
    prefs.export.text = habits;
    let saved = prefs.save();
    let text = &prefs.export.text;
    pdfcer_gui_base::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "export-text-remembered saved={} scope={} separator={} order={} endings={} bom={}",
            saved.is_ok(),
            exporting::page_scope_key_or(text.scope, ExportTextPrefs::default().scope),
            exporting::separator_key(text.separator),
            exporting::text_order_key(text.order),
            exporting::line_endings_key(text.line_endings),
            u8::from(text.byte_order_mark),
        )
    });
}

/// Persist the Export-tables window's habits.
pub fn remember_tables(habits: ExportTablePrefs, prefs: &mut Prefs) {
    if prefs.export.tables == habits {
        return;
    }
    prefs.export.tables = habits;
    let saved = prefs.save();
    pdfcer_gui_base::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "export-tables-remembered saved={} scope={} format={} sheets={} numbers={}",
            saved.is_ok(),
            exporting::page_scope_key_or(habits.scope, ExportTablePrefs::default().scope),
            exporting::table_format_key(habits.format),
            habits.sheets.key(),
            habits.numbers.key(),
        )
    });
}

/// Persist the Export-DXF window's habits.
pub fn remember_dxf(habits: ExportDxfPrefs, prefs: &mut Prefs) {
    if prefs.export.dxf == habits {
        return;
    }
    prefs.export.dxf = habits;
    let saved = prefs.save();
    let dxf = &prefs.export.dxf;
    pdfcer_gui_base::diag::trace(|| {
        format!(
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            "export-dxf-remembered saved={} units={} arcs={} text={}",
            saved.is_ok(),
            exporting::dxf_units_key(dxf.units),
            u8::from(dxf.fit_arcs),
            exporting::dxf_text_key(dxf.text),
        )
    });
}
