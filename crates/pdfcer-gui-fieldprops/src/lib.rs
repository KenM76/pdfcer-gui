//! The Properties panel's form-field sections: the selected field's name,
//! flags, text, options and scripts, the box it is drawn in, and the
//! application-held drafts behind them. [`formfield::section`] draws them all;
//! `pdfcer-gui-panels` orders that section among the others.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

/// A push button's picture and its caption position, under the box's rows.
pub mod buttonicon;
/// A check box's mark, in place of the caption box.
pub mod checkmark;
/// A choice field's `/Opt` list and the three `/Ff` flags that describe it.
pub mod choiceopts;
/// The selected form field's half-typed drafts, held by the application.
pub mod drafts;
/// The delete buttons for several selected form fields.
pub mod fielddelete;
/// The editable half of a placed form field's properties:
/// `EditSession::edit_field`.
pub mod fieldedit;
/// A text field's scrolling, spell-check and file-select flags, and every
/// field's export name.
pub mod fieldextras;
/// A text or drop-down field's format, validate and calculate scripts.
pub mod fieldscripts;
/// The clicked form field's section: its facts, rename and delete, and the
/// order of every other section here.
pub mod formfield;
/// A radio button's group, and moving it into another.
pub mod radiogroup;
/// A form field's format, validate and calculate scripts, as drafts.
pub mod scriptdrafts;
/// The dash of a form field box's border.
mod widgetdash;
/// The box a form field is drawn in: `EditSession::edit_widget`, whose scope
/// is one widget where [`fieldedit`]'s is the field.
pub mod widgetedit;
/// A form field box's quarter turns, free tilt and opacity rows.
pub mod widgetturn;
