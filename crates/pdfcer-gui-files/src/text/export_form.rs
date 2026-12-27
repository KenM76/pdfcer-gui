//! # `text::export_form` — the words form-data export says
//!
//!
//! ## The sentence this module exists for
//!
//! [`neutralised`]. Everything else here is a count and a path.
//!
//! `formcsv::to_csv` rewrites any value beginning `=`, `+`, `-` or `@` so a
//! spreadsheet does not execute it as a formula when the file is opened. That
//! is the right thing to do — it is a real and well-documented injection route
//! — and doing it **silently** would leave an operator believing their exported
//! data is byte-identical to what the form holds. It is not.
//!
//! Rule 4's half that survives: *inferences the operator cannot see still owe
//! an off-canvas report.* A neutralised value looks completely ordinary in the
//! CSV; nothing about the file says a character was added. So the count is
//! stated and the fields are named.
//!
//! It is a **disclosure**, not a warning, and the wording keeps that
//! distinction. pdfcer did something correct and is saying what it did. A
//! sentence shaped as an alarm would invite the operator to undo a protection
//! they did not ask for and should keep.
//!
//! ## Why the counts are stated at all
//!
//! Because an export is a file the operator cannot see from here. *"Written"*
//! alone is true of a zero-field export and of a four-hundred-field one, and
//! the number is the only thing that distinguishes "it worked" from "it worked
//! on nothing". `export_dxf`'s own outcome sentences make the same argument.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-files/text/export_form.md`.

/// The save dialog's title bar.
#[must_use]
pub const fn save_dialog_title() -> &'static str {
    "Export form data — type .fdf, .xfdf or .csv"
}

/// The import dialog's title bar.
#[must_use]
pub const fn import_dialog_title() -> &'static str {
    "Import form data — .fdf, .xfdf or .csv"
}

/// **What an import did, and what it could not find.**
#[must_use]
pub fn imported(applied: usize, skipped: usize) -> String {
    if skipped == 0 {
        format!("Imported {applied} field value(s).")
    } else {
        format!(
            "Imported {applied} field value(s). {skipped} name(s) in the file are not fields in \
             this document and were left alone."
        )
    }
}

/// Disclosure: password fields in an import were filled but not saved.
#[must_use]
pub fn import_passwords_withheld(count: usize) -> String {
    format!(
        "{count} of those are password field(s): they show the typed characters as *, but the \
         values were not saved in the file."
    )
}

/// The file could not be read from disk.
#[must_use]
pub fn import_unreadable(detail: &str) -> String {
    format!("That file could not be read: {detail}")
}

/// The bytes were read and are not form data pdfcer can parse.
#[must_use]
pub fn import_unparseable(detail: &str) -> String {
    format!("That file is not form data pdfcer can read: {detail}")
}

/// The engine refused the import outright.
#[must_use]
pub fn import_refused(detail: &str) -> String {
    format!("pdfcer would not import into this document: {detail}")
}

/// The write failed, with the operating system's own reason.
#[must_use]
pub fn export_failed(detail: &str) -> String {
    format!("The form data could not be written: {detail}")
}
