//! # `text::status` — this crate's share of the `status` wording, over the shared catalog.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/text/status.md`.

pub use pdfcer_gui_base::text::status::*;

/// `bold` / `italic` / `bold italic` — the axes, in the operator's words, and
/// **the engine's** words.
///
/// # Why the shell has to choose this word at all now
///
///
///
/// [`StyleSynthesis::axes`] is a public `const fn` on the engine's own type,
/// written for precisely this: its doc says *"for sentences about a style that
/// a REAL face may have supplied (`Pass 179.0`)"*, which is this whole group.
///
/// This function shipped for three hours with a hand-written
/// `match (bold, italic)` and a doc comment explaining that the engine's
/// version *"is private"* and so could not be called. It is not private, it was
/// never called `axes_label`, and **nothing was measured before that was
/// written** — the claim was inferred from the shape of the problem, in a file
/// whose own header says *"a limitation sentence is a citation with an
/// hours-long shelf life."* The cost of believing it would have been a second
/// copy of the engine's word list, drifting the first time a third axis
/// appeared, with a comment beside it explaining why the copy was correct.
///
/// The one case that is NOT delegated: `StyleSynthesis::None` renders as
/// `"nothing"`, which is right for the engine's *"synthesised nothing"* and
/// wrong for *"this text is already nothing"*. It is unreachable from either
/// control — Bold and Italic each send exactly one axis — and it is answered
/// with a word that reads correctly rather than with `unreachable!`, because a
/// catalog function that can panic is a catalog function that can take the
/// program down over a word.
///
/// [`FormatRequest::set_style`]: pdfcer_core::text_edit::FormatRequest::set_style
/// [`StyleSynthesis`]: pdfcer_core::text_edit::StyleSynthesis
/// [`StyleSynthesis::axes`]: pdfcer_core::text_edit::StyleSynthesis::axes
fn axes(bold: bool, italic: bool) -> &'static str {
    let style = pdfcer_core::text_edit::StyleSynthesis::new(bold, italic);
    if style.is_none() {
        // ui-text-exempt: unreachable filler; see the doc comment above
        return "that way";
    }
    style.axes()
}

/// Disclosure, **ladder rung 1, SAME family**: the page already carried the
/// bold or italic form of this text's own typeface, and pdfcer bound it.
///
/// Worded as a **better** outcome rather than as a substitution, because it
/// is one. The operator asked for bold; the page turned out to carry a genuine
/// bold face, so they got a genuine bold face. Wording it as "pdfcer did
/// something other than what you asked" would train them to distrust a control
/// that just did its best possible job.
///
/// It ends by saying the letterforms are **unchanged**, which is the whole
/// reason this sentence and [`text_style_used_other_family`] are two sentences
/// and not one. To a draughtsman those are different events: taking the same
/// family's bold face is invisible on the plot, and taking another family's
/// changes the look of a title block. Only one of the two is worth his
/// attention, and a single sentence covering both would either alarm him about
/// the harmless case or fail to warn him about the visible one.
///
/// # Why this is a PAIR again, and what it cost to be one sentence
///
///
/// What stood here instead named both `/BaseFont`s — *"was set in Calibri and
/// is now set in Times-Bold"* — a fact the shell was entitled to state, needing
/// no family rule, and legible as a family change to whoever read it carefully.
/// Weaker than the sentence it replaced, and not a guess.
///
/// ⇒ It was filed as
/// `request_style_ladder_does_not_say_whether_the_face_it_bound_is_the_same_family.md`
/// and `Pass 295.0` shipped [`StyleLadder::same_family`], so the workaround is
/// **deleted** rather than left dormant: the engine's reply says in as many
/// words that naming both faces was the right call and can now go. The old
/// sentence's `from` argument went with it, which is why nothing here reads
/// `FormatReport::font_change` any more.
///
/// `same_family` is `Option<bool>` and `None` — *nothing was bound* — must
/// **not** be flattened into `Some(false)`. Neither of this pair fires for it;
/// see `pdfcer_gui_textedit::textstyle::ladder_note`, which traces it as an
/// engine invariant breaking rather than inventing a third sentence.
///
/// [`StyleLadder`]: pdfcer_core::text_edit::StyleLadder
/// [`StyleLadder::same_family`]: pdfcer_core::text_edit::StyleLadder::same_family
#[must_use]
pub fn text_style_used_sibling_face(bold: bool, italic: bool, to: &str) -> String {
    let style = axes(bold, italic);
    format!(
        "This page already carried {to}, the {style} form of this text's own typeface, so pdfcer used it rather than thickening or slanting the letters artificially. The letterforms are unchanged."
    )
}

/// Disclosure, **ladder rung 1, DIFFERENT family**: the only real face that
/// could show this text belonged to another typeface, and pdfcer used it.
///
/// # This is the half of a restyle the operator can SEE
///
/// The engine's own word for a cross-family fallback is that it is *"a bigger
/// change than a weight swap"*, and on a drawing that is literally true: a
/// title block set in `Calibri` and restyled into `Times-Bold` does not merely
/// get heavier, it changes shape, and it changes shape at 1:1 on a plotter
/// where nobody is looking at a status line any more.
///
/// So the sentence leads with the **constraint** — no bold form of the
/// text's own typeface was available — before naming what pdfcer did instead.
/// That order matters: *"pdfcer used Times-Bold"* read cold sounds like a
/// choice somebody made carelessly, where *"nothing in your own typeface could
/// do it, so pdfcer used Times-Bold"* is the same fact with its reason
/// attached, and the reason is what tells the operator whether to accept it or
/// to add a face to the drawing.
///
///
/// [`StyleLadder::same_family`]: pdfcer_core::text_edit::StyleLadder::same_family
#[must_use]
pub fn text_style_used_other_family(bold: bool, italic: bool, to: &str) -> String {
    let style = axes(bold, italic);
    format!(
        "No {style} form of this text's own typeface could show it, so pdfcer used {to} — a real {style} face from a different typeface. The letterforms themselves will look different, not just heavier or slanted."
    )
}

/// Disclosure, **ladder rung 2**: the standard-14 sibling of this text's own
/// family was bound, and nothing was embedded.
#[must_use]
pub fn text_style_used_standard_face(bold: bool, italic: bool, to: &str) -> String {
    let style = axes(bold, italic);
    format!(
        "No {style} face on this page could show this text, so pdfcer set it in {to} — one of the fourteen faces every PDF reader is required to carry. The letters are genuinely {style} rather than thickened or slanted artificially, and nothing was embedded, so the file is essentially no larger."
    )
}

/// Disclosure, **ladder rung 3**: a font file the operator offered was bound,
/// and the letters this text uses were embedded from it.
#[must_use]
pub fn text_style_used_supplied_face(bold: bool, italic: bool, to: &str) -> String {
    let style = axes(bold, italic);
    format!(
        "No {style} face on this page could show this text, so pdfcer set it in {to} from the font file you offered, and copied into the document only the letters this text uses."
    )
}

/// Disclosure, **ladder rung `AlreadyStyled`**: the text was already that way.
#[must_use]
pub fn text_style_already_that_way(bold: bool, italic: bool) -> String {
    let style = axes(bold, italic);
    format!("This text is already {style}, so pdfcer left its weight and slant alone.")
}

/// Disclosure, taking an axis **off** onto a real face: `to` is the face of
/// the text's own typeface without it, from the page (`standard: false`) or
/// the fourteen standard faces.
#[must_use]
pub fn text_style_off_face(bold: bool, italic: bool, to: &str, standard: bool) -> String {
    let style = axes(bold, italic);
    if standard {
        format!(
            "pdfcer set this text in {to}, the form of its own typeface without {style} among the fourteen standard faces every reader carries, so nothing was embedded."
        )
    } else {
        format!(
            "pdfcer set this text in {to}, the form of its own typeface without {style} that this page already carried."
        )
    }
}

/// Disclosure, taking an axis **off** that was synthesised: the stroke or
/// slant was undone and the face is unchanged.
#[must_use]
pub fn text_style_off_unsynthesised(bold: bool, italic: bool) -> String {
    let style = axes(bold, italic);
    format!(
        "This text's {style} was drawn by thickening or slanting the letters, and pdfcer undid that; its face is unchanged."
    )
}

/// Disclosure, taking an axis **off** text that did not have it.
#[must_use]
pub fn text_style_already_without(bold: bool, italic: bool) -> String {
    let style = axes(bold, italic);
    format!("This text is not {style}, so pdfcer left its weight and slant alone.")
}

/// Disclosure, **ladder rung 4**: nothing real was available, so the letters
/// were thickened or slanted artificially.
///
/// Both halves of the ladder's failure are named, because they send the
/// operator to different remedies. *"Nothing on this page"* is answered by
/// adding a face to the drawing; *"no standard face for this family"* is
/// answered by choosing a different family. A sentence saying only "pdfcer
/// faked it" leaves them with neither.
///
/// # It still does not name the faces pdfcer tried, and the reason CHANGED
///
///
/// **The structure landed and this sentence still does not use it, which is
/// a decision and not an oversight.** `FormatReport::disclosures` already
/// carries the engine's own *"Passed over (could not show these characters):
/// …"* clause, verbatim, into the very same status line, one line below this
/// one. Adding a shell sentence naming the same faces would be the same fact
/// twice, and this module's own rule — stated in
/// `pdfcer_gui_textedit::textstyle::ladder_note` — is that **a disclosure
/// repeated is a disclosure skipped**.
///
/// ⇒ Where the structure went instead is the surface that had nothing:
/// **the hover, before the press.** `pdfcer_gui::panels::properties::text` reads
/// `EditSession::preview_style_ladder`'s `passed_over` and says which faces
/// pdfcer will pass over and which character defeats each one — in plain words
/// (*"no 'o'"*) rather than the engine's `R-INV-1: character U+006F`. After the
/// press the engine speaks; before it, nothing did.
///
/// [`PassedOver`]: pdfcer_core::text_edit::PassedOver
#[must_use]
pub fn text_style_faked(bold: bool, italic: bool) -> String {
    let style = axes(bold, italic);
    format!(
        "No real {style} face was available for this text — nothing on this page can show these characters that way, and this text's family has no standard {style} face to fall back on — so pdfcer thickened or slanted the letters artificially instead."
    )
}

/// Disclosure, **`StylePolicy::Warn` only**: the weight or slant was faked.
#[must_use]
pub const fn text_style_faked_warning() -> &'static str {
    "pdfcer faked that weight or slant — no real face on this page could show this text that way, so the letters are thickened or shaped artificially rather than set in a genuine bold or italic face."
}

/// Disclosure: the restyled text is now invisible (render mode 3 or 7).
#[must_use]
pub const fn text_render_mode_invisible() -> &'static str {
    "That text is now invisible: it can still be searched, selected and copied, but it is not drawn on screen or in print. This is how an OCR text layer is stored."
}

/// Disclosure: a fitted run's following text was held where it was.
#[must_use]
pub const fn text_run_width_held() -> &'static str {
    "The text was stretched or squeezed to the width you typed. Text after it on the same line stayed where it was, so the gap between them changed."
}

/// Disclosure: how many separate pieces of text one gesture restyled.
#[must_use]
pub fn text_style_multi(count: usize) -> String {
    format!(
        "That selection covered {count} separate pieces of text on the page, so pdfcer restyled each one. One Ctrl+Z takes them all back."
    )
}

/// Disclosure: a restyle too large for one engine call was made in steps.
#[must_use]
pub fn text_style_in_steps(count: usize, step: usize) -> String {
    format!(
        "This change has to be made one piece of text at a time, so pdfcer made its {count} pieces in steps of {step}. One Ctrl+Z still takes them all back."
    )
}
