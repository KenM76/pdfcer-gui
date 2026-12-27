//! # `text::export_form` — this crate's share of the `export_form` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-export/text/export_form.md`.

pub use pdfcer_gui_files::text::export_form::*;

/// The field names, bounded.
fn name_list(fields: &[String]) -> String {
    if fields.len() <= MAX_NAMED_FIELDS {
        return fields.join(", ");
    }
    let shown = fields[..MAX_NAMED_FIELDS].join(", ");
    let rest = fields.len() - MAX_NAMED_FIELDS;
    format!("{shown} and {rest} more")
}

/// How many field names the neutralisation sentence lists before eliding.
const MAX_NAMED_FIELDS: usize = 4;

/// The open document carries no `/AcroForm` at all.
#[must_use]
pub const fn no_form() -> &'static str {
    "This document has no form, so there are no values to export."
}

/// There is an `/AcroForm` and it holds no fields.
#[must_use]
pub const fn no_fields() -> &'static str {
    "This document's form has no fields in it yet, so there is nothing to export."
}

/// FDF written.
#[must_use]
pub fn wrote_fdf(fields: usize) -> String {
    format!("Exported {fields} field value(s) as FDF, the format Acrobat reads.")
}

/// XFDF written.
#[must_use]
pub fn wrote_xfdf(fields: usize) -> String {
    format!("Exported {fields} field value(s) as XFDF, the XML form of the same data.")
}

/// CSV written.
#[must_use]
pub fn wrote_csv(fields: usize) -> String {
    format!("Exported {fields} field value(s) as CSV, for a spreadsheet.")
}

/// **Values were rewritten so a spreadsheet will not execute them.**
#[must_use]
pub fn neutralised(count: usize, fields: &[String]) -> String {
    let names = name_list(fields);
    format!(
        "{count} value(s) started with a character a spreadsheet reads as a formula, so pdfcer \
         put a quote in front of them: {names}."
    )
}

/// Where the file went.
#[must_use]
pub fn written_to(path: &str) -> String {
    format!("Written to {path}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The neutralisation sentence says what was done, not that something
    /// went wrong.**
    #[test]
    fn the_neutralisation_disclosure_reads_as_an_act_not_an_alarm() {
        let line = neutralised(3, &["A".to_owned(), "B".to_owned()]);
        for alarm in ["error", "failed", "warning", "danger", "unsafe"] {
            assert!(
                !line.to_lowercase().contains(alarm),
                "the disclosure reads as an alarm: {line}"
            );
        }
        assert!(line.contains('3'), "it must say how many: {line}");
        assert!(line.contains('A'), "and which: {line}");
    }

    /// **A long field list is elided rather than allowed to run off the bar.**
    #[test]
    fn a_long_field_list_is_bounded() {
        let many: Vec<String> = (0..40).map(|i| format!("Revision.Row{i}.Date")).collect();
        let line = neutralised(many.len(), &many);
        assert!(line.len() < 240, "too long for a status line: {line}");
        assert!(
            line.contains("Revision.Row0.Date"),
            "the first name must survive, so the group is recognisable: {line}"
        );
    }

    /// **"No form" and "an empty form" are different sentences.**
    #[test]
    fn the_two_empty_states_are_told_apart() {
        assert_ne!(no_form(), no_fields());
        assert!(no_fields().contains("no fields"));
    }
}
