//! The Properties panel's selection sections that need nothing from the
//! application: an annotation's deletion, flags and markup style, a link, a ce
//! dimension, a form field and its box, a path's paint and stroke, and the
//! face chooser. `pdfcer-gui` re-exports each at `panels::properties::*` and
//! keeps the panel body that orders them, plus the sections tied to the
//! canvas, the text pen and the dispatch. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

/// **Whether the selected annotation can be deleted, and what would go with
/// it** — `EditSession::annotation_deletion_refusal` and
/// `annotation_deletion_preview`.
pub mod annotdelete;
/// The selected annotation's show, print and lock switches.
pub mod annotflags;
/// A push button's picture and its caption position, under the box's rows.
pub mod buttonicon;
/// A check box's mark, in place of the caption box.
pub mod checkmark;
/// A **choice field's `/Opt` list** and the three `/Ff` flags Acrobat groups
/// with it. Its own module under R2 and on the seam the code takes:
/// [`fieldedit`] draws a field's flags, this draws the list those flags
/// describe.
pub mod choiceopts;
/// The **selected ce dimension's** own properties — a contextual section
/// drawn above this panel's object form.
pub mod dimension;
/// A ce dimension's text and tolerance overrides.
pub mod dimensionoverrides;
/// A ce dimension's named line-type chooser.
pub mod dimlinetype;
/// A ce dimension's circle and centre-part style rows.
pub mod dimpartrows;
/// **The Tool panel's disclosure block, re-homed** —
/// `OPERATOR_REQUESTS.md` O123.
pub mod disclose;
/// The selected form field's half-typed drafts, held by the application.
pub mod drafts;
/// The **face chooser**, which is one control drawn on two surfaces — this
/// panel's text section and the ribbon's Format ▸ Font group in
/// `pdfcer_gui_bands::fontband`, which draw the one loop from the one place.
pub mod face;
pub mod fielddelete;
/// The editable half of a placed form field's properties —
/// `EditSession::edit_field`. See its header for the sentence it deletes and
/// for the field-vs-widget scope rule.
pub mod fieldedit;
/// A text field's scrolling, spell-check and file-select flags, and every
/// field's export name.
pub mod fieldextras;
/// A text or drop-down field's format, validate and calculate scripts.
pub mod fieldscripts;
pub mod formfield;
/// A selected link's target and border.
pub mod link;
/// The controls a link is made and changed with.
pub mod linkform;
/// Restyling a markup that is already on the page — colour, line width and
/// opacity, through `EditSession::set_markup_style`.
pub mod markup;
/// One opacity field, or the sentence saying the file's cannot be read.
pub mod opacityrow;
/// The colour of a selected path. `OPERATOR_REQUESTS.md` O89's vector half, and
/// the colour of a whole **selection** of paths, with the indeterminate state
/// the product class already agrees on.
pub mod paint;
/// A radio button's group, and moving it into another.
pub mod radiogroup;
/// One text run's width, typed in points (`G038`).
pub mod runwidth;
/// A form field's format, validate and calculate scripts, as drafts.
pub mod scriptdrafts;
/// How a placed stamp is sized to its box.
pub mod stampfit;
/// Line width, dash and opacity of selected page objects.
pub mod strokestyle;
/// Tracking, word spacing, width and baseline of the selected text.
pub mod textspacing;
/// The seven tolerance forms of a ce dimension and their editors.
pub mod tolerance;
/// The **box** a form field is drawn in — `EditSession::edit_widget`. Its own
/// file rather than four more rows in [`fieldedit`],
/// because the engine has two verbs and Acrobat's own scripting model has two
/// scopes; see its header.
pub mod widgetdash;
pub mod widgetedit;
/// A form field box's quarter turns, free tilt and opacity rows.
pub mod widgetturn;
