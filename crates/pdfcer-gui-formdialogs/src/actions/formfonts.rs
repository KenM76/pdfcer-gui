//! Forms ▸ Manage ▸ Repair fonts: move every inline font in `/AcroForm /DR /Font`
//! into an object of its own, so Acrobat draws filled text fields.
//!
//! Acrobat shows a filled text field blank when its `/DA` font resolves to an
//! inline `/DR` entry; `EditSession::promote_inline_dr_fonts` repairs a form
//! saved that way. The count goes to the status row; zero is a worded decline,
//! so a press on a sound form says so and changes nothing.

use pdfcer_edit_error::EditError;
use pdfcer_gui_base::declined::Declined;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;

/// Why the repair wrote nothing.
pub enum RepairError {
    /// The engine refused.
    Edit(EditError),
    /// The form has no inline `/DR` font to move.
    NothingInline,
}

impl RepairError {
    /// The engine's refusal, when it was one.
    pub fn engine(&self) -> Option<&EditError> {
        match self {
            Self::Edit(e) => Some(e),
            Self::NothingInline => None,
        }
    }
}

impl std::fmt::Display for RepairError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Edit(e) => write!(f, "{e}"),
            Self::NothingInline => f.write_str("no inline /DR font"),
        }
    }
}

/// Run the repair through the edit funnel.
pub fn repair(doc: &mut OpenDoc, funnel: Funnel<RepairError>) {
    funnel.run(doc, "form-repair-fonts", 0, 0, |session| {
        match session.forms_mut().promote_inline_dr_fonts() {
            Ok(0) => {
                (funnel.decline)(Declined::FormFontsNothingToRepair);
                Err(RepairError::NothingInline)
            }
            Ok(n) => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!("form-repair-fonts-applied fonts={n}")
                });
                Ok::<_, RepairError>(vec![crate::text::formfonts::repaired(n)])
            }
            Err(e) => Err(RepairError::Edit(e)),
        }
    });
}
