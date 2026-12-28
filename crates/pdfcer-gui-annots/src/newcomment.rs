//! # `newcomment` — route a [`NewComment`] to its placing verb

use pdfcer_gui_base::markuppen::Pen;
use pdfcer_gui_base::newcomment::NewComment;
use pdfcer_gui_base::wordmarkup::TextAnnotKind;
use pdfcer_gui_prefs::prefs::Prefs;

use crate::AnnotDoc;
use crate::{attachannot, caretannot, screenannot, soundannot};

/// Author `comment` in the pen's colour and opacity for its kind. Returns the
/// comment when its verb is not here: comparison marks are the compare
/// panel's.
pub fn apply(
    doc: &mut AnnotDoc<'_>,
    prefs: &Prefs,
    pen: Pen,
    comment: NewComment,
) -> Option<NewComment> {
    files(doc, prefs, pen, comment).and_then(|comment| carets(doc, prefs, pen, comment))
}

/// The three kinds that embed a picked file.
fn files(
    doc: &mut AnnotDoc<'_>,
    prefs: &Prefs,
    pen: Pen,
    comment: NewComment,
) -> Option<NewComment> {
    let opacity = pen.opacity_option();
    match comment {
        NewComment::Attachment {
            page,
            rect,
            file,
            icon,
            description,
        } => attachannot::place(
            doc,
            prefs,
            &attachannot::Placed {
                page,
                rect,
                file: &file,
                icon,
                description: description.as_deref(),
            },
            pen.text_annot_colour(TextAnnotKind::Attachment),
            opacity,
        ),
        NewComment::Sound {
            page,
            rect,
            file,
            icon,
            description,
            import,
        } => soundannot::place(
            doc,
            prefs,
            &soundannot::Placed {
                page,
                rect,
                file: &file,
                icon,
                description: description.as_deref(),
                import,
            },
            pen.text_annot_colour(TextAnnotKind::Sound),
            opacity,
        ),
        NewComment::Screen {
            page,
            rect,
            file,
            content_type,
            trigger,
            temp_access,
            description,
        } => screenannot::place(
            doc,
            &screenannot::Placed {
                page,
                rect,
                file: &file,
                content_type: &content_type,
                trigger,
                temp_access,
                description: description.as_deref(),
            },
            pen.text_annot_colour(TextAnnotKind::Screen),
            opacity,
        ),
        other => return Some(other),
    }
    None
}

/// The caret and Replace Text, both in the caret pen's colour.
fn carets(
    doc: &mut AnnotDoc<'_>,
    prefs: &Prefs,
    pen: Pen,
    comment: NewComment,
) -> Option<NewComment> {
    let ink = pen.text_annot_colour(TextAnnotKind::Caret);
    let opacity = pen.opacity_option();
    match comment {
        NewComment::Caret {
            page,
            at,
            text,
            paragraph,
        } => caretannot::place(
            doc,
            prefs,
            &caretannot::Placed {
                page,
                at,
                text: text.as_deref(),
                paragraph,
            },
            ink,
            opacity,
        ),
        NewComment::ReplaceText {
            page,
            at,
            text,
            struck,
        } => caretannot::replace(
            doc,
            prefs,
            &caretannot::Replaced {
                page,
                at,
                text: &text,
                struck: &struck,
            },
            ink,
            opacity,
        ),
        other => return Some(other),
    }
    None
}
