//! # `note` — the note on an annotation, its replies and its `/Open`
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/lib.md`, Item notes.

use pdfcer_model::object::ObjId;

use crate::host::{AnnotDoc, vector_edit};

/// `text` as a note signed by `author` (none when blank) and dated now in UTC
/// (none when the clock is before 1970). `/T` and `/M` are reachable only
/// through a note, so a mark with no words still passes an empty one.
pub fn signed_note(text: &str, author: Option<&str>) -> pdfcer_annot::markup_note::MarkupNote {
    // Builders, not a struct literal: `MarkupNote` is `#[non_exhaustive]`.
    let mut note = pdfcer_annot::markup_note::MarkupNote::new(text);
    if let Some(author) = author.map(str::trim).filter(|a| !a.is_empty()) {
        note = note.by(author);
    }
    if let Some(stamp) = crate::clock::pdf_date_utc() {
        note = note.at(stamp);
    }
    note
}

/// **Write the note on an annotation that already exists** — `/Contents`, and
/// conditionally `/T` and `/M` — as one undoable command.
pub(crate) fn set_note(doc: &mut AnnotDoc<'_>, id: ObjId, text: &str, author: Option<&str>) {
    let note = signed_note(text, author);
    vector_edit(doc, "set-markup-note", 0, 1, |session| {
        session
            .annotations_mut()
            .set_markup_note(id, &note)
            .map(|change| {
                trace_note(id, text, &change);
                note_notes(&change)
            })
    });
}

/// The `-applied` line: `keys` is what moved, `rebaked` the half a screenshot
/// cannot see, `rich_dropped` a count of the keys the engine removed.
fn trace_note(
    id: ObjId,
    text: &str,
    change: &pdfcer_forms::verbs::markup_author::MarkupNoteChange,
) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "set-markup-note-applied id={} chars={} keys={} replaced={} \
             subtype={} rebaked={} rich_dropped={}",
            id.num,
            text.chars().count(),
            change.keys_written.join("+"),
            change.replaced.is_some(),
            change.subtype,
            change.appearance_rebaked,
            change.rich_text_dropped.len()
        )
    });
}

/// The status sentences, in order: the text box that kept its picture, the
/// words replaced, then the rich text dropped (the only good news, so last).
fn note_notes(change: &pdfcer_forms::verbs::markup_author::MarkupNoteChange) -> Vec<String> {
    crate::text::textannot::note_edit_disclosure(&change.subtype, change.appearance_rebaked)
        .map(str::to_owned)
        .into_iter()
        .chain(
            change
                .replaced
                .as_deref()
                .and_then(crate::text::markup::note_replaced),
        )
        .chain(pdfcer_gui_base::text::markup::rich_text_dropped(
            &change.rich_text_dropped,
        ))
        .collect()
}

/// **Remove an annotation's note entirely** — `/Contents`, `/T` and `/M` — as
/// one undoable command.
pub(crate) fn clear_note(doc: &mut AnnotDoc<'_>, id: ObjId) {
    vector_edit(doc, "clear-markup-note", 0, 1, |session| {
        session
            .annotations_mut()
            .clear_markup_note(id)
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    format!(
                        "clear-markup-note-applied id={} keys={} had_note={} had_author={} \
                     subtype={} rebaked={} rich_dropped={}",
                        id.num,
                        change.keys_written.join("+"),
                        change.replaced.is_some(),
                        change.replaced_author.is_some(),
                        change.subtype,
                        change.appearance_rebaked,
                        change.rich_text_dropped.len()
                    )
                });
                // First, for the same reason as `set_note` — and the surprise is
                // worse here. On a text box whose appearance pdfcer did not draw,
                // removing the comment takes away the only copy the operator can
                // edit and leaves the copy they cannot, still on the page, saying
                // what it always said.
                //
                // On one it DID draw, `clear_markup_note` empties the painted
                // box in the same command — so `appearance_rebaked` is `true`,
                // nothing is left unsaid, and this stays quiet.
                //
                // **And the rich-text drop applies here too**, which is easy to
                // miss because *removing* a note sounds like it could not leave a
                // stale copy behind. It could: `/RC` is a second copy of the same
                // comment, so clearing `/Contents` without it would leave the
                // pop-up — and, on a `/FreeText`, the page — still showing words
                // the operator has just deleted.
                //
                // Wired in both arms rather than in one of them. A disclosure
                // attached to one of two paths through the same engine report is
                // how a surface comes to be right on one route and wrong on the
                // other.
                crate::text::textannot::note_clear_disclosure(
                    &change.subtype,
                    change.appearance_rebaked,
                )
                .map(str::to_owned)
                .into_iter()
                .chain(
                    change
                        .replaced
                        .as_deref()
                        .and_then(crate::text::markup::note_removed),
                )
                .chain(pdfcer_gui_base::text::markup::rich_text_dropped(
                    &change.rich_text_dropped,
                ))
                .collect()
            })
    });
}

/// **Answer a comment** — `EditSession::add_reply`, §12.5.6.2 Table 170.
pub(crate) fn add_reply(doc: &mut AnnotDoc<'_>, parent: ObjId, text: &str, author: Option<&str>) {
    let note = signed_note(text, author);
    vector_edit(doc, "add-reply", 0, 1, |session| {
        session
            .annotations_mut()
            .add_reply(parent, &note)
            .map(|added| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    //
                    // `-applied`, per the convention `set_note` records: the
                    // funnel writes its own bare-named line for the same edit and
                    // `.last()` would read that one instead.
                    //
                    // `reply_id` and `page` are the two facts nothing on screen
                    // can report. The reply is drawn inside its parent's thread,
                    // at the parent's own coordinates, so a screenshot cannot tell
                    // a reply that landed on page 3 from one that landed on page 1
                    // — and `add_reply` chooses the page itself, by walking to the
                    // parent, which is exactly the kind of engine-side decision a
                    // trace exists to make visible.
                    format!(
                        "add-reply-applied parent={} reply={} page={} chars={} \
                     parent_had_popup={} reply_has_popup={}",
                        added.parent_id.num,
                        added.reply_id.num,
                        added.page_index,
                        text.chars().count(),
                        added.parent_had_popup,
                        added.reply_has_popup
                    )
                });
                crate::text::panels::comments::reply_posted(added.reply_has_popup)
                    .map(str::to_owned)
                    .into_iter()
                    .collect()
            })
    });
}

/// **Record a comment's pop-up state IN THE FILE** —
/// `EditSession::set_annotation_open`.
pub(crate) fn set_open(doc: &mut AnnotDoc<'_>, id: ObjId, open: bool) {
    vector_edit(doc, "set-annotation-open", 0, 1, |session| {
        session
            .annotations_mut()
            .set_annotation_open(id, open)
            .map(|change| {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed.
                    //
                    // `was` is the field worth tracing beside the request: it is
                    // the engine's answer to *"did the file already say this?"*,
                    // and `None` distinguishes an absent key from an explicit
                    // `false`. Nothing on screen can show that difference, and it
                    // is the difference between honouring another producer's
                    // intent and defaulting over it.
                    format!(
                        "set-annotation-open-applied id={} subtype={} open={open} was={:?} \
                     annot_written={} popup_written={}",
                        id.num,
                        change.subtype,
                        change.was,
                        change.annotation_written,
                        change.popup_written
                    )
                });
                crate::text::annotpopup::open_state_written(
                    change.annotation_written,
                    change.popup_written,
                )
                .map(str::to_owned)
                .into_iter()
                .collect()
            })
    });
}
