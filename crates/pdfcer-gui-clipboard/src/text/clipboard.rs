//! # `text::clipboard` — what the clipboard verbs say on the status row
//!
//!
//! 1. **The object clipboard's four refusals** ([`refusal`]), which are about
//!    copying *within* pdfcer. These are the original contents of this file and
//!    the paragraphs below are about them.
//! 2. **The vector copy-out's disclosure and refusals**
//!    ([`copied_as_vector`], [`copy_out_refusal`]), which are about copying
//!    *out* of pdfcer — `OPERATOR_REQUESTS.md` O120. The copy-out is the one
//!    clipboard verb that says something on **success** as well, because it
//!    alone has two possible operands and the button cannot show which was
//!    taken.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-clipboard/text/clipboard.md`.

use pdfcer_gui_base::refusals::clipboard::Refusal;
// Aliased. Two different refusals share the word in this crate — the object
// clipboard's, imported above, and the vector copy-out's — and importing both
// under one name would be a compile error while importing the second
// unqualified would make `refusal` and `copy_out_refusal` look like two arms of
// one function. The alias says which is which at every use site.
use crate::place::Refusal as CopyOut;

/// The sentence for a refusal.
#[must_use]
pub fn refusal(reason: Refusal) -> String {
    match reason {
        Refusal::NothingSelected => {
            "Nothing is selected. Click something on the page first.".to_owned()
        }
        // `annotdelete`'s own sentence: one fact, one wording on every surface.
        Refusal::DeleteRefused(why) => why.line().to_owned(),
        Refusal::CutWouldNotSurvive(subtype) => cut_would_not_survive(subtype),
        // General on purpose: the engine words its own reasons, and
        // `vector_edit` carries that sentence to the same status row.
        Refusal::EngineRefused => {
            "pdfcer could not copy what is selected. Some things on a page are drawn in a way it \
             cannot lift off and put back, and it will not offer you a paste that would not \
             work."
                .to_owned()
        }
        // One clause per subtype, all of them named: the next move differs for
        // each, and "2 others" would send the reader looking for them.
        Refusal::CannotCarry(subtypes) => cannot_carry(&subtypes),
        Refusal::InsideForm(n) => format!(
            "Nothing was copied. {} cannot be copied on its own yet. Press Escape until the \
             whole drawing is selected, then copy that.",
            in_form_parts(n)
        ),
        // The selected annotation is no longer on the page.
        Refusal::Unreadable => {
            "pdfcer cannot find that comment on the page any more — it may have been changed or \
             removed since you selected it. Click it again."
                .to_owned()
        }
        Refusal::NothingCopied => {
            "Nothing has been copied yet. Select something on the page and press Ctrl+C first."
                .to_owned()
        }
    }
}

/// **Why a cut was refused: the thing selected cannot survive the round trip.**
#[must_use]
pub fn cut_would_not_survive(subtype: &str) -> String {
    match subtype {
        "Redact" => "A redaction mark cannot be cut, because pasting one would arm a redaction \
             nobody had reviewed. Copy it if you want it elsewhere, or press Delete to remove it \
             from here."
            .to_owned(),
        "Widget" => "A form field cannot be cut this way \u{2014} it has its own clipboard. Click \
             the field and press Ctrl+X."
            .to_owned(),
        "Popup" => "A comment's pop-up window cannot be cut on its own. Cut the comment it \
             belongs to and the pop-up goes with it."
            .to_owned(),
        // A named catch-all, not a guess. The engine may refuse a subtype
        // this shell has never seen -- a ce dimension whose sidecar record is
        // missing is the documented fourth case -- and the honest answer names
        // what it was rather than inventing a reason for it.
        other => format!(
            "That {other} cannot be cut: pdfcer could not put it back afterwards. Copy it \
             instead, or press Delete to remove it."
        ),
    }
}

/// **Why a copy could not carry what was selected**, naming the subtypes.
fn cannot_carry(subtypes: &[String]) -> String {
    let mut clauses: Vec<String> = subtypes
        .iter()
        .map(|subtype| match subtype.as_str() {
            "Widget" => "a form field, which is copied from Edit mode so pdfcer can ask what to \
                         call it in the document you paste it into"
                .to_owned(),
            "Popup" => "a comment's pop-up window, which cannot be copied on its own — copy the \
                        comment it belongs to and the pop-up goes with it"
                .to_owned(),
            "Redact" => "a redaction mark, which pdfcer deliberately will not copy: pasting one \
                         would arm a redaction in a document nobody has reviewed"
                .to_owned(),
            other => format!("a {other}, which pdfcer could not put back afterwards"),
        })
        .collect();
    clauses.dedup();
    format!(
        "Nothing was copied. You selected {}.",
        clauses.join("; and ")
    )
}

/// Which gesture lifted the selection; it leads [`partial`]'s sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Took {
    /// Copy or Cut.
    Copied,
    /// Duplicate.
    Duplicated,
}

/// **What a copy or duplicate took, and what it did not** — the one sentence a
/// partial lift owes before the operator finds out by pasting.
#[must_use]
pub fn partial(took: Took, left_behind: &[String], thin: usize, in_form: usize) -> String {
    let mut parts = Vec::new();
    if in_form > 0 {
        parts.push(format!(
            "It left behind {}, which cannot be copied on its own yet.",
            in_form_parts(in_form).to_lowercase()
        ));
    }
    if !left_behind.is_empty() {
        parts.push(
            cannot_carry(left_behind).replace("Nothing was copied. You selected", "It left behind"),
        );
    }
    if thin > 0 {
        let what = if thin == 1 {
            "One comment".to_owned()
        } else {
            format!("{thin} comments")
        };
        parts.push(format!(
            "{what} will paste without the author, the date, the note text or the see-through \
             setting — pdfcer rebuilds that kind of mark from its shape, and those are not part \
             of its shape."
        ));
    }
    let lead = match took {
        Took::Copied => "Copied",
        Took::Duplicated => "Duplicated",
    };
    format!("{lead}, but not all of it. {}", parts.join(" "))
}

/// "A part of a placed drawing" or "N parts of placed drawings".
fn in_form_parts(n: usize) -> String {
    if n == 1 {
        "A part of a placed drawing".to_owned()
    } else {
        format!("{n} parts of placed drawings")
    }
}

/// What a content copy leaves on the **operating system's** clipboard.
#[must_use]
pub fn os_marker(objects: usize, comments: usize) -> String {
    let what = match (objects, comments) {
        (0, 1) => "1 comment".to_owned(),
        (0, n) => format!("{n} comments"),
        (1, 0) => "1 object".to_owned(),
        (n, 0) => format!("{n} objects"),
        (1, 1) => "1 object and 1 comment".to_owned(),
        (1, c) => format!("1 object and {c} comments"),
        (o, 1) => format!("{o} objects and 1 comment"),
        (o, c) => format!("{o} objects and {c} comments"),
    };
    if objects + comments == 1 {
        format!("{what} copied from pdfcer. Paste it back into pdfcer to place it.")
    } else {
        format!("{what} copied from pdfcer. Paste them back into pdfcer to place them.")
    }
}

/// **What a vector copy-out put on the clipboard**, said on the status row.
#[must_use]
pub fn copied_as_vector(selection: bool, formats: usize) -> String {
    let what = if selection {
        "the selection"
    } else {
        "this page"
    };
    format!(
        "Copied {what} to the clipboard in {formats} formats, vectors first. Paste into Word, \
         PowerPoint or a drawing program and the line-work is still editable."
    )
}

/// **What a vector cut put on the clipboard**, said on the status row.
#[must_use]
pub fn cut_as_vector(formats: usize) -> String {
    format!(
        "Cut the selection to the clipboard in {formats} formats, vectors first. One Ctrl+Z \
         brings it back."
    )
}

/// Why Cut as vector did nothing: no page object is selected.
#[must_use]
pub const fn cut_as_vector_needs_objects() -> &'static str {
    "Cut as vector takes objects on the page. Select the line-work to cut first \u{2014} \
     nothing was put on the clipboard."
}

/// Why a vector copy-out did not happen.
#[must_use]
pub fn copy_out_refusal(reason: &CopyOut) -> String {
    match reason {
        CopyOut::NoPage => "There is no page to copy. Open a document first \u{2014} whatever was \
             on the clipboard is still there."
            .to_owned(),
        // The engine's own message is carried rather than paraphrased, for
        // `text::export_image`'s reason: it names the numbers, and a shell
        // rewording is a second account of a failure only the engine saw.
        CopyOut::Render(why) => format!(
            "This could not be recorded as vectors: {why}. Nothing was put on the clipboard."
        ),
        CopyOut::WouldDegrade => {
            "The vector form could not be made, so nothing was copied. A picture-only copy \
             would paste into Word as a flat image that cannot be scaled or recoloured, which \
             is not what this command promises."
                .to_owned()
        }
        CopyOut::Clipboard(err) => clipboard_refusal(err),
        CopyOut::TooLarge(size) => format!(
            "At {} \u{d7} {} pixels the picture is too large for the clipboard's bitmap. \
             Nothing was put on the clipboard; a lower resolution makes it fit.",
            size.width, size.height
        ),
    }
}

/// The sentence for the operating system's own refusal.
fn clipboard_refusal(err: &native_clipboard::PlaceError) -> String {
    match err {
        native_clipboard::PlaceError::Open => {
            "Another program is holding the clipboard. Try the copy again in a moment \
             \u{2014} nothing has changed on it yet."
                .to_owned()
        }
        native_clipboard::PlaceError::Set(_) => {
            "Windows refused part of the copy. The clipboard now holds only some of the \
             formats, so paste the result before relying on it, or copy again."
                .to_owned()
        }
        // Register, Stage, Nothing and Unsupported. None of them is expected on
        // a Windows build with a page to copy, so the sentence says what it can
        // honestly say — nothing was placed — rather than inventing a cause.
        _ => "Windows would not take this copy, so nothing was placed. Whatever was on the \
             clipboard is still there."
            .to_owned(),
    }
}

/// The status-row sentence after a formatted text copy, or `None` when the
/// copy guessed and dropped nothing. The counts are the engine's
/// `RichTextOutcome` fields, in characters.
#[must_use]
pub fn rich_copied(
    paragraphs: usize,
    weights_derived: usize,
    families_missing: usize,
    colours_dropped: usize,
    decoration_forms_unread: usize,
    truncated: bool,
) -> Option<String> {
    use pdfcer_gui_base::text::plural;
    let mut parts = Vec::new();
    if truncated {
        parts.push(
            "the copy reached the most one copy can hold and stops there, so the rest of the \
             selection is not in it"
                .to_owned(),
        );
    }
    if weights_derived > 0 {
        parts.push(format!(
            "bold or regular was judged from the font name for {}",
            plural(weights_derived, "character", "characters")
        ));
    }
    if families_missing > 0 {
        parts.push(format!(
            "{} name no font and paste in the default one",
            plural(families_missing, "character", "characters")
        ));
    }
    if colours_dropped > 0 {
        parts.push(format!(
            "{} are in a colour the copy cannot carry and paste in the default colour",
            plural(colours_dropped, "character", "characters")
        ));
    }
    if decoration_forms_unread > 0 {
        parts.push(format!(
            "{} could not be read for underline and strikethrough, so their text pastes without them",
            plural(decoration_forms_unread, "embedded drawing", "embedded drawings")
        ));
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!(
        "Copied {} with formatting; {}.",
        plural(paragraphs, "paragraph", "paragraphs"),
        parts.join("; ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_copy_says_so_even_with_nothing_else_to_report() {
        assert_eq!(rich_copied(3, 0, 0, 0, 0, false), None);
        let said = rich_copied(3, 0, 0, 0, 0, true).expect("a cut copy is told");
        assert!(said.contains("not in it"), "{said}");
    }

    /// **Every refusal says what to do next, or why there is nothing to do.**
    #[test]
    fn every_refusal_is_a_sentence() {
        //
        // `.clone()` because `Refusal` stopped being `Copy` when that
        // variant arrived carrying the subtypes. Cloning in a test costs
        // nothing and is preferable to taking `&Refusal` in the signature —
        // every production call site owns its refusal and moves it, and a
        // by-reference signature would make each of them borrow something they
        // are about to drop.
        for reason in [
            Refusal::NothingSelected,
            Refusal::EngineRefused,
            Refusal::Unreadable,
            Refusal::NothingCopied,
            Refusal::InsideForm(1),
            Refusal::InsideForm(3),
            Refusal::CannotCarry(vec!["Redact".to_owned()]),
            Refusal::CannotCarry(vec!["Widget".to_owned(), "Popup".to_owned()]),
            // A subtype this shell has never seen — the catch-all must still
            // produce a sentence rather than a fragment naming nothing.
            Refusal::CannotCarry(vec!["Movie".to_owned()]),
        ] {
            let s = refusal(reason.clone());
            assert!(
                s.len() > 40,
                "{reason:?} is too short to be an explanation: {s:?}"
            );
            assert!(s.ends_with('.'), "{reason:?} must be a sentence: {s:?}");
        }
    }

    /// **A partial copy's sentence says BOTH what was left behind and what
    /// arrived thin**, and never claims the copy failed.
    #[test]
    fn a_partial_copy_says_what_arrived_and_what_did_not() {
        let both = partial(Took::Copied, &["Redact".to_owned()], 2, 0);
        assert!(
            both.starts_with("Copied, but not all of it."),
            "★ it must say the copy HAPPENED first — an operator who reads a failure retries a \
             gesture that worked: {both:?}"
        );
        assert!(
            both.contains("redaction mark"),
            "the refused subtype must be named: {both:?}"
        );
        assert!(
            both.contains("2 comments"),
            "and so must the count that will paste thin: {both:?}"
        );
        let thin_only = partial(Took::Copied, &[], 1, 0);
        assert!(
            thin_only.contains("One comment") && !thin_only.contains("left behind"),
            "★ with nothing refused it must not invent a second clause: {thin_only:?}"
        );
    }

    /// Parts of a placed drawing that rode along with page content are named.
    #[test]
    fn a_copy_that_left_form_parts_behind_says_so() {
        let s = partial(Took::Copied, &[], 0, 2);
        assert!(s.starts_with("Copied, but not all of it."), "{s:?}");
        assert!(s.contains("2 parts of placed drawings"), "{s:?}");
    }

    /// A partial duplicate leads with the gesture that happened, not a copy.
    #[test]
    fn a_partial_duplicate_says_it_duplicated() {
        let s = partial(Took::Duplicated, &["Redact".to_owned()], 0, 0);
        assert!(s.starts_with("Duplicated, but not all of it."), "{s:?}");
        assert!(s.contains("redaction mark"), "{s:?}");
    }

    /// The OS marker names comments as comments, and a mixed copy as both.
    #[test]
    fn the_os_marker_counts_objects_and_comments_separately() {
        assert!(os_marker(0, 1).starts_with("1 comment copied"));
        assert!(os_marker(1, 0).starts_with("1 object copied"));
        assert!(os_marker(2, 1).starts_with("2 objects and 1 comment copied"));
        assert!(os_marker(1, 3).starts_with("1 object and 3 comments copied"));
        // The trailing pronoun follows the TOTAL, not either count: "Paste
        // it back" over two things is the tell of a template nobody read.
        assert!(os_marker(0, 1).contains("Paste it back"));
        assert!(os_marker(1, 1).contains("Paste them back"));
        // The substring `clipboard_text`'s driven check greps for must survive
        // every one of these branches, or that check goes permanently green.
        for (o, c) in [(0, 1), (1, 0), (3, 0), (0, 4), (2, 2)] {
            assert!(
                os_marker(o, c).contains("copied from pdfcer"),
                "★ ui-verify's `ctrl_c_copies_text_to_the_os_clipboard` greps for this exact \
                 substring to tell an object copy from a text copy; a branch without it makes \
                 that check unable to detect the defect it exists for"
            );
        }
    }
}
