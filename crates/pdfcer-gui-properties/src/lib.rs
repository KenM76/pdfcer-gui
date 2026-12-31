//! The Properties panel's selection sections that need nothing from the
//! application: an annotation's deletion, flags and markup style, a link, a ce
//! dimension, a path's paint and stroke, and the face chooser. A form field's
//! sections are `pdfcer-gui-fieldprops`. `pdfcer-gui` re-exports each at `panels::properties::*` and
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
/// The **face chooser**, which is one control drawn on two surfaces — this
/// panel's text section and the ribbon's Format ▸ Font group in
/// `pdfcer_gui_bands::fontband`, which draw the one loop from the one place.
pub mod face;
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
/// One text run's width, typed in points (`G038`).
pub mod runwidth;
/// How a placed stamp is sized to its box.
pub mod stampfit;
/// Line width, dash and opacity of selected page objects.
pub mod strokestyle;
/// Tracking, word spacing, width and baseline of the selected text.
pub mod textspacing;
/// The seven tolerance forms of a ce dimension and their editors.
pub mod tolerance;
