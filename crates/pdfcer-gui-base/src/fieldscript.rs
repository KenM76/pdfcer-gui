//! # `fieldscript` — the script edit a form field's Apply carries
//!
//! [`ScriptEdit`] rides on `FieldAction::SetScript`; the drafts the Properties
//! panel edits it from are `pdfcer_gui_properties::scriptdrafts`.

use pdfcer_forms::form_script::{AdvisoryHelper, CalcHelper, FormatHelper};

/// One script verb, as `FieldAction::SetScript` carries it. `None` clears.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptEdit {
    /// `/AA /F`, and the paired `/K` the engine writes beside it.
    Format(Option<FormatHelper>),
    /// `/AA /V`.
    Validate(Option<AdvisoryHelper>),
    /// `/AA /C`, and the field's `/CO` entry.
    Calculate(Option<CalcHelper>),
}
