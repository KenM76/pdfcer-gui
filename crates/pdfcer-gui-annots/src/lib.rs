//! # `pdfcer-gui-annots` — the verbs that place and change an annotation
//!
//! The edit verbs act on an annotation that already exists: move, resize,
//! rotate, delete, flatten, restyle, reshape its nodes, write its note, answer
//! it and record its review status. The placing verbs author one from a
//! dialog or a drag: the sticky note, text box and stamp, the operator's own
//! stamp, the caret and Replace Text, the file, sound and media markers, and
//! a Review mark as an annotation or as page content. The markup gestures
//! (`markup`) turn a drag, a trail, clicks or a text sweep into an action.
//! The placing window (`dialogs::textannot`) takes the words, icon or stamp;
//! `pdfcer-gui` owns its slot and re-exports it at `dialogs::textannot`.
//!
//! Each verb takes an [`AnnotDoc`]; `pdfcer-gui` builds one in
//! `app::actions::annots` with its funnel and decline slot as the [`Host`].
//! A **ce dimension** is a `/Line` the engine refuses from the markup verbs by
//! name, so routing to the dimension verbs is a `match` on the selected
//! target's kind, never a subtype string compared here.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/lib.md`.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::{clock, diag};
/// The note being typed, and the stamp that keeps it honest.
pub mod commentnote;
/// The Markup ▸ Style group's pen control.
pub mod markupswatch;
/// This crate's wording, over the shared catalog it extends.
pub mod text;

/// Attach a file to a page as a marker.
pub mod attachannot;
/// Mark where words are to be inserted, and Replace Text.
pub mod caretannot;
/// The Comments panel: the document's markup as a review work list.
pub mod comments;
pub mod comparemark;
/// Place one of the operator's own stamps.
pub mod customstamp;
/// Delete several annotations as one undo step.
mod deletemany;
pub mod dialogs;
/// The primary of a grouped annotation.
pub mod groupprimary;

/// Delete, move and resize one annotation.
mod edit;
/// One annotation-flag switch.
mod flags;
/// Make one markup part of the page.
mod flatten;
mod host;
/// The ink point and stroke verbs.
mod inknodes;
pub mod links;
/// Several markups resized or turned by one grip drag, as one undo step.
mod many;
/// What a markup annotation is, the gestures that draw one, and its pen.
pub mod markup;
/// Where a Review mark lands: an annotation or the page's content.
pub mod markupdest;
/// Route a `NewComment` to its placing verb.
pub mod newcomment;
/// The one engine edit a node-drag frame asks for, and its action.
pub mod nodeplan;
/// The note, its replies and its window's `/Open`.
mod note;
/// Which note pop-ups are showing, and who decided.
pub mod notepopupopen;
/// Re-span a text markup over other words.
mod respan;
/// Append a review status to an annotation.
pub mod reviewstate;
/// Turn one annotation, or one ce dimension, about a pivot.
mod rotate;
/// Place a media clip in a page region.
pub mod screenannot;
/// Attach a recording to a page.
pub mod soundannot;
pub mod stamps;
/// The `set-markup-style-applied` read-back, for the app's style arm.
pub mod styleread;
/// Author the sticky note, the text box and the stamp.
pub mod textannot;
/// The text-annotation restyle verb and the opacity and marker-colour verbs.
mod textannotstyle;
/// The highlighter's block in the Properties panel's Tool Options.
pub mod toolhighlight;
/// The polygon/polyline node verbs over `reshape_annotation`.
mod vertexnodes;

use pdfcer_gui_base::annotaction::AnnotAction as A;
use pdfcer_gui_base::declined::Declined;

pub use edit::{delete, resize};
pub use flatten::refusal as flatten_refusal;
pub use host::{AnnotDoc, ClipsFn, DrawLayerFn, EditResult, Host};
pub use note::signed_note;
pub use textannotstyle::{set_annot_opacity, set_marker_colour, set_text_annot_style};

/// **Route one annotation verb to its body.** Returns the verb when its body
/// is not here: `Arrange` permutes `/Annots`, which the tab-order panel owns
/// in the application.
pub fn apply(doc: &mut AnnotDoc<'_>, action: A, author_name: &str) -> Option<A> {
    geometry(doc, action)
        .and_then(|action| lifecycle(doc, action))
        .and_then(|action| notes(doc, action, author_name))
        .and_then(|action| nodes(doc, action))
        .and_then(|action| style(doc, action))
}

/// Move, resize and rotate. Two rotation arms rather than one with a kind
/// flag: the engine refuses a ce dimension from the annotation verb by name.
fn geometry(doc: &mut AnnotDoc<'_>, action: A) -> Option<A> {
    match action {
        A::Move { id, dx, dy } => edit::move_annot(doc, id, dx, dy),
        A::Resize {
            id,
            anchor,
            sx,
            sy,
            uniform,
            modifiers,
        } => resize(doc, id, anchor, (sx, sy), uniform, modifiers),
        A::Rotate { id, pivot, degrees } => rotate::rotate(doc, id, pivot, degrees),
        A::ResizeMany(m) => many::resize_many(doc, &m),
        A::RotateMany(m) => many::rotate_many(doc, &m),
        A::SetRotation { id, pivot, degrees } => rotate::set_rotation(doc, id, pivot, degrees),
        A::RotateDimension {
            dimension,
            annot,
            pivot,
            degrees,
        } => rotate::rotate_dimension(doc, dimension, annot, pivot, degrees),
        other => return Some(other),
    }
    None
}

/// Delete, flatten, bake appearances and switch flags.
fn lifecycle(doc: &mut AnnotDoc<'_>, action: A) -> Option<A> {
    match action {
        A::Delete { page, id } => delete(doc, page, id),
        A::DeleteMany {
            page,
            ids,
            kept_locked,
        } => deletemany::delete_many(doc, page, &ids, kept_locked),
        A::Flatten { page, id } => flatten::flatten(doc, page, id),
        A::FlattenPage { page } => flatten::flatten_page(doc, page),
        A::StoreAppearances { page } => flatten::store_appearances(doc, page),
        A::SetFlag {
            page,
            id,
            switch,
            on,
        } => flags::set_flag(doc, page, id, switch, on),
        other => return Some(other),
    }
    None
}

/// The note, a reply and `/Open`. A reply asks no `keep_author` question: it
/// is a new annotation with no prior `/T` to preserve, so folding it into
/// `SetNote` would put an answer one boolean away from overwriting the comment
/// it answers. `/Open` is the document's, not whether a bubble is showing.
fn notes(doc: &mut AnnotDoc<'_>, action: A, author_name: &str) -> Option<A> {
    let author = Some(author_name).filter(|a| !a.is_empty());
    match action {
        A::SetNote {
            id,
            text,
            keep_author,
        } => note::set_note(doc, id, &text, author.filter(|_| !keep_author)),
        A::ClearNote { id } => note::clear_note(doc, id),
        A::Reply { parent, text } => note::add_reply(doc, parent, &text, author),
        A::SetOpen { id, open } => note::set_open(doc, id, open),
        other => return Some(other),
    }
    None
}

/// The node verbs. One arm per variant: the action bus does not carry the
/// engine's `VertexEdit`, so a new variant arrives as a compile error in the
/// planner rather than as a silent `..` here.
fn nodes(doc: &mut AnnotDoc<'_>, action: A) -> Option<A> {
    match action {
        A::MoveNode { id, index, dx, dy } => vertexnodes::move_node(doc, id, index, dx, dy),
        A::InsertNode { id, after, at } => vertexnodes::insert_node(doc, id, after, at),
        A::RemoveNode { id, index } => vertexnodes::remove_node(doc, id, index),
        A::MoveInkPoint { .. }
        | A::InsertInkPoint { .. }
        | A::RemoveInkPoint { .. }
        | A::MoveInkStroke { .. }
        | A::RemoveInkStroke { .. } => inknodes::apply(doc, action),
        // The only report a refused node edit produces: the gesture preflights
        // through `reshape_annotation_preview`, so no verb and no funnel runs.
        A::DeclineNodeEdit { why } => (doc.decline())(Declined::MarkupNodeRefused(why)),
        A::RespanTextMarkup { id, quads } => respan::respan(doc, id, &quads),
        other => return Some(other),
    }
    None
}

/// The text-annotation restyle verbs. `set_text_annot_style` reads through
/// `text_spec_from_dict`, which `set_markup_style` lacks; the panel that
/// raises it chooses between them.
fn style(doc: &mut AnnotDoc<'_>, action: A) -> Option<A> {
    match action {
        A::SetTextAnnotStyle { id, style } => set_text_annot_style(doc, id, &style),
        A::SetOpacity { id, opacity } => set_annot_opacity(doc, id, opacity),
        A::SetMarkerColour {
            id,
            color,
            redraw_as_plain,
        } => set_marker_colour(doc, id, color, redraw_as_plain),
        other => return Some(other),
    }
    None
}
