//! # `form` — the form's values written out as FDF, XFDF or CSV

use std::path::{Path, PathBuf};

use pdfcer_gui_base::diag::trace;
use pdfcer_gui_base::editdisclosure;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::export_form as t;

use crate::ExportDoc;

/// **Write the form's values out as FDF, XFDF or CSV.**
pub fn form_data(doc: &mut ExportDoc<'_>) {
    // The data first, the picker second — `dxf`'s ordering and its reason:
    // the operator is never asked where to put a file that turns out to be
    // empty. A document with no `/AcroForm` has nothing to export, and that is
    // a decline with a sentence rather than a dialog followed by a zero-byte
    // file.
    let Some(data) = doc.session.forms().export_form_data() else {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-form-data-declined reason=no-acroform".to_owned()
        });
        editdisclosure::record_note(doc.edit_epoch, t::no_form().to_owned());
        return;
    };
    if data.fields.is_empty() {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-form-data-declined reason=no-fields".to_owned()
        });
        editdisclosure::record_note(doc.edit_epoch, t::no_fields().to_owned());
        return;
    }

    let suggested = suggested_form_path(doc);
    let Some(target) = doc.save_path(&suggested, t::save_dialog_title()) else {
        trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            "export-form-data-cancelled".to_owned()
        });
        return;
    };
    write_form(doc, &data, &target);
}

/// Encode `data` in the format `target`'s extension names, write it, and
/// record the receipt or the failure.
fn write_form(doc: &OpenDoc, data: &pdfcer_forms::fdf::FormData, target: &Path) {
    // The document's own path as the FDF `/F` source, so a reader importing
    // the data knows which file it came from. `to_fdf`'s parameter is exactly
    // that, and passing `None` would produce a valid file that has forgotten
    // its subject.
    let source = doc.path.to_string_lossy().into_owned();
    let extension = target
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let (bytes, mut notes) = form_bytes(data, &source, &extension);
    match std::fs::write(target, &bytes) {
        Ok(()) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!(
                    "export-form-data format={extension} fields={} bytes={}", // ui-text-exempt: diagnostic trace
                    data.fields.len(),
                    bytes.len()
                )
            });
            notes.push(t::written_to(&target.display().to_string()));
            editdisclosure::record_edit_disclosure(Some(editdisclosure::EditDisclosure {
                epoch: doc.edit_epoch,
                notes,
            }));
        }
        Err(error) => {
            trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed
                format!("export-form-data-failed detail={error}")
            });
            editdisclosure::record_note(doc.edit_epoch, t::export_failed(&error.to_string()));
        }
    }
}

/// `data` as `extension`'s format (FDF for anything unrecognised), and the
/// receipt's sentences about it.
fn form_bytes(
    data: &pdfcer_forms::fdf::FormData,
    source: &str,
    extension: &str,
) -> (Vec<u8>, Vec<String>) {
    match extension {
        // ui-text-exempt: file extensions, matched not displayed.
        "xfdf" => (
            data.to_xfdf(Some(source)),
            vec![t::wrote_xfdf(data.fields.len())],
        ),
        "csv" => {
            let export = pdfcer_forms::formcsv::to_csv(data);
            let mut notes = vec![t::wrote_csv(data.fields.len())];
            // The neutralisation disclosure, reported only when it fired: a
            // form with no formula-shaped values owes no sentence.
            if export.neutralised > 0 {
                notes.push(t::neutralised(
                    export.neutralised,
                    &export.neutralised_fields,
                ));
            }
            (export.csv, notes)
        }
        _ => (
            data.to_fdf(Some(source)),
            vec![t::wrote_fdf(data.fields.len())],
        ),
    }
}

/// Where the form-data save dialog opens, and what it calls the file.
fn suggested_form_path(doc: &OpenDoc) -> PathBuf {
    let mut path = doc.path.clone();
    let stem = path
        .file_stem()
        .map_or_else(|| "form".to_owned(), |s| s.to_string_lossy().into_owned());
    // `set_file_name`, NOT `set_extension` — see `dxf::suggested_path`, which
    // carries the whole argument. `set_extension` replaces everything after
    // the LAST dot, so a `plan.rev2.pdf` loses its revision here too.
    path.set_file_name(format!("{stem}.fdf")); // ui-text-exempt: a file extension, never displayed as prose
    path
}
