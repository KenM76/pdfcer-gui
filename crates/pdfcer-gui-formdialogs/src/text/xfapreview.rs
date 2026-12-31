//! # `text::xfapreview` — this crate's `xfapreview` wording, over the shared catalog's.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-formdialogs/text/xfapreview.md`.

pub use pdfcer_gui_base::text::xfapreview::*;

use pdfcer_xfa::{LayoutWarning, MergeWarningKind, PaintNoteKind, XfaFieldNoteKind};

/// The file says it is a dynamic form but carries no template.
#[must_use]
pub fn no_template() -> &'static str {
    "The file says it is a dynamic form but carries no form template to draw."
}

/// Nothing was left out.
#[must_use]
pub fn notes_clean() -> &'static str {
    "Nothing."
}

/// One kind of drawing note, with how many items it touched.
#[must_use]
pub fn paint_note(kind: PaintNoteKind, count: usize) -> String {
    let what = match kind {
        PaintNoteKind::Content => "rich text, captions or non-text content not drawn",
        PaintNoteKind::Stroke => "borders of an unknown style drawn solid",
        PaintNoteKind::FillType => "fills not drawn",
        PaintNoteKind::Corner => "rounded corners drawn square",
        PaintNoteKind::OpenBreak => "borders split across pages drawn closed",
        PaintNoteKind::Color => "unreadable colours replaced by the default",
        PaintNoteKind::Font => "fonts drawn in the nearest standard face",
        PaintNoteKind::Text => {
            "text drawn approximately (unsupported characters, \
                                 alignment, or lines cut off)"
        }
        PaintNoteKind::Image => "pictures not found in the file or not readable",
        PaintNoteKind::ImageTransparency => "picture transparency flattened onto white",
        PaintNoteKind::StrokeApproximated => "3-D borders drawn as plain lines",
        PaintNoteKind::Shape => "line slopes, arc angles or line ends not understood, drawn plain",
        PaintNoteKind::Rotate => "turns other than quarter turns, or on sections, not applied",
        PaintNoteKind::Script => "page numbers shown from a script that was not run",
        PaintNoteKind::Choice => "list values shown as saved, or list items not filled in",
        PaintNoteKind::Picture => "values shown partly unformatted, or with English names",
        PaintNoteKind::Barcode => "barcodes shown as their text",
        _ => "drawn differently from the form",
    };
    format!("{count} × {what}")
}

/// One layout warning, worded.
#[must_use]
pub fn layout_warning(warning: &LayoutWarning) -> &'static str {
    match warning {
        LayoutWarning::InappropriateLayout { .. } => {
            "A table row outside a table is placed by position."
        }
        LayoutWarning::QualifiedPagination => {
            "Odd/even or first/last page rules are laid out in plain order."
        }
        LayoutWarning::UnboundedBoilerplate { .. } => "A repeating page background is drawn once.",
        LayoutWarning::InvalidBreakTarget { .. } => {
            "A page break names no single page or area; it went to the next one."
        }
        LayoutWarning::InvalidOverflowTarget { .. }
        | LayoutWarning::InvalidBookendTarget { .. } => {
            "A header, footer or overflow target names nothing usable and was skipped."
        }
        LayoutWarning::MinGreaterThanMax { .. } => {
            "A size whose minimum exceeded its maximum had the two swapped."
        }
        LayoutWarning::NegativeCoordinate { .. } => "An item sat at a negative position.",
        LayoutWarning::UnresolvedMeasurement { .. } => {
            "A measurement in an unknown unit was ignored."
        }
        LayoutWarning::ContentDiscarded { .. } => {
            "The form ran out of pages; content after that point is not shown."
        }
        LayoutWarning::ContentOverflow { .. } => {
            "An item too tall for its page runs past the bottom edge."
        }
        LayoutWarning::PageAreaKeep { .. } => "A keep-together rule naming a page was ignored.",
        LayoutWarning::PageLimit => "The preview stops at its page limit.",
        LayoutWarning::ItemLimit => "The preview stops at its item limit.",
        _ => "The layout differs from the form in a way this preview cannot name.",
    }
}

/// How many values the form's data filled in, above the notes, with the
/// fields left empty and the data nothing took when there are any.
#[must_use]
pub fn values_merged(values: usize, has_data: bool, unfilled: usize, unbound: usize) -> String {
    let filled = filled_count(values, has_data);
    match (has_data, unfilled, unbound) {
        (false, _, _) | (true, 0, 0) => filled,
        (true, u, d) => {
            format!("{filled} {u} field(s) took no value; {d} data value(s) fill nothing.")
        }
    }
}

fn filled_count(values: usize, has_data: bool) -> String {
    match (has_data, values) {
        (false, _) => {
            "The form carries no filled-in data, so its fields are drawn empty.".to_owned()
        }
        (true, 0) => {
            "The form's data fills none of the fields this preview can match yet.".to_owned()
        }
        (true, 1) => "1 value filled in from the form's data.".to_owned(),
        (true, n) => format!("{n} values filled in from the form's data."),
    }
}

/// One kind of data reference that was not followed, with how many fields
/// it left at their default value.
#[must_use]
pub fn merge_warning(kind: MergeWarningKind, count: usize) -> String {
    let unfollowed = match kind {
        MergeWarningKind::MixedGlobal => {
            return format!(
                "{count} × values shared between global and ordinary copies of a field, shared anyway"
            );
        }
        MergeWarningKind::ExcessData => {
            return format!(
                "{count} × data groups left over once a repeating section reached its most copies, not shown"
            );
        }
        MergeWarningKind::InstanceLimit => {
            return format!("{count} × repeating sections stopped at the preview's copy limit");
        }
        MergeWarningKind::Unresolved => "fields whose data reference finds no data",
        MergeWarningKind::WrongType => "fields whose data reference finds the wrong kind of data",
        MergeWarningKind::Unsupported => {
            "fields whose data reference uses a form this preview cannot follow yet"
        }
        MergeWarningKind::TooLong => "fields whose data reference is too long to follow",
        _ => "fields whose data reference could not be followed",
    };
    format!("{count} × {unfollowed}, drawn with their default value")
}

/// The button that makes the previewed pages the document's own.
#[must_use]
pub fn use_pages() -> &'static str {
    "Use these pages"
}

/// What pressing [`use_pages`] does, on hover; `fillable` is the
/// [`keep_fillable`] switch.
#[must_use]
pub fn use_pages_hover(fillable: bool) -> &'static str {
    if fillable {
        "Replace the file's stand-in pages with these pages, drawn with the reading choices \
         above. The fields stay fillable, holding the values shown. Ctrl+Z undoes it; Save \
         writes it."
    } else {
        "Replace the file's stand-in pages with these pages, drawn with the reading choices \
         above. The values become part of the drawing and can no longer be filled in. Ctrl+Z \
         undoes it; Save writes it."
    }
}

/// The switch beside [`use_pages`] that keeps the fields fillable.
#[must_use]
pub fn keep_fillable() -> &'static str {
    "Keep the fields fillable"
}

/// What [`keep_fillable`] does, on hover.
#[must_use]
pub fn keep_fillable_hover() -> &'static str {
    "On: each field becomes a fillable field on the new pages, holding its value. Off: the \
     values are drawn into the pages and can no longer be filled in. Scripts and display \
     patterns are not carried; the status row lists the fields they affect."
}

/// The status line after the pages were written; `fields_written` is how
/// many fillable fields the pages carry, `None` when the switch was off.
#[must_use]
pub fn pages_used(
    written: usize,
    replaced: usize,
    fields_dropped: usize,
    fields_written: Option<usize>,
) -> String {
    let fields = if fields_dropped == 0 {
        String::new()
    } else {
        format!(" {fields_dropped} field(s) of the stand-in page went with it.")
    };
    let values = match fields_written {
        None => "its values are drawn, not fillable".to_owned(),
        Some(0) => "none of its fields could be kept fillable, so its values are drawn".to_owned(),
        Some(n) => format!("{n} of its fields are fillable"),
    };
    format!(
        "Replaced the file's {replaced} stand-in page(s) with the form's {written} page(s). Every \
         page is pdfcer's own layout of the form, and {values}.{fields} Press Ctrl+Z to undo."
    )
}

/// What `count` fillable fields do not carry from their form fields;
/// `named` is some of their names, at most `count`.
#[must_use]
pub fn field_note(kind: &XfaFieldNoteKind, count: usize, named: &[String]) -> String {
    let named = if named.is_empty() {
        String::new()
    } else if named.len() < count {
        format!(": {} and {} more", named.join(", "), count - named.len())
    } else {
        format!(": {}", named.join(", "))
    };
    match kind {
        XfaFieldNoteKind::Script => format!(
            "{count} field(s) have scripts the fillable fields do not run, so nothing is \
             calculated or checked as they are filled{named}."
        ),
        XfaFieldNoteKind::Picture => format!(
            "{count} field(s) have a display pattern the fillable fields do not apply, so they \
             show the value as saved{named}."
        ),
        XfaFieldNoteKind::Flat(widget) => format!(
            "{count} field(s) of a kind with no fillable equivalent ({widget}) are drawn on the \
             page, not fillable{named}."
        ),
        XfaFieldNoteKind::Split => {
            format!("{count} field(s) split across pages are drawn, not fillable{named}.")
        }
        XfaFieldNoteKind::Neutral => {
            format!("{count} check box(es) in their in-between state were written off{named}.")
        }
        _ => format!("{count} field(s) were not carried exactly{named}."),
    }
}

/// The typefaces set in a standard face instead, as `(typeface, face)`.
#[must_use]
pub fn pages_fallbacks(fallbacks: &[(String, String)]) -> String {
    let list: Vec<String> = fallbacks
        .iter()
        .map(|(t, f)| format!("{t} as {f}"))
        .collect();
    format!(
        "No matching face among the fonts pdfcer draws with, so drawn in a standard face: {}.",
        list.join(", ")
    )
}

/// The faces named but not embedded, so another viewer substitutes.
#[must_use]
pub fn pages_not_embedded(faces: &[String]) -> String {
    format!(
        "Not embedded, so another viewer may draw them in a different face: {}.",
        faces.join(", ")
    )
}

/// The form's usage-rights signature went with the form.
#[must_use]
pub fn pages_usage_rights_removed() -> &'static str {
    "The form's usage-rights signature was removed with the form it signed."
}

/// What the written pages draw differently, one kind per entry.
#[must_use]
pub fn pages_notes(notes: &[String]) -> String {
    format!("What the pages leave out: {}.", notes.join("; "))
}

/// The hover of a field Form preview cannot fill: its widget's element name.
#[must_use]
pub fn unfillable_hover(name: Option<&str>, widget: &str) -> String {
    let field = name.unwrap_or("This field");
    format!("{field}: a {widget} field, which Form preview cannot fill in")
}
