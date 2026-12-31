//! The declines the text caret raises, and the classification of a refused text
//! edit.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-decline/textedit.md`.

use super::{Declined, LAST};

/// **Record that a paragraph reflow did not happen, and why** —
/// `OPERATOR_REQUESTS.md` **O127**, defect 3.
pub fn record_reflow(why: pdfcer_gui_base::text::textedit::ReflowRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::Reflow(why)));
}

/// **Record that Enter could not make a line break here** —
/// `OPERATOR_REQUESTS.md` **O127**, defect 2.
pub fn record_enter_cannot_split(why: pdfcer_gui_base::text::textedit::EnterRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::EnterCannotSplit(why)));
}

/// **Record that a key was declined before it reached the draft** —
/// `OPERATOR_REQUESTS.md` **O140/O141**, pre-commit half, 2026-09-09.
///
/// The operator's report was *"if I try to edit the edit is not accepted"*, and
/// [`record_edit_text_refusal`] below answered it at the point the engine
/// refused: at `Ctrl+Enter`, after a whole word had been typed and with that
/// word already gone, because `commit_into` calls `abandon` whether or not the
/// engine accepted. That answer is correct and it arrives too late to be much
/// use.
///
///
/// # Which sentence
///
/// A letter in `RunRepertoire::ambiguous` (`two_ways`) is one the font has
/// and draws with more than one code, so it gets
/// [`EditRefusal::RunDrawsTwoWays`]. Any other absence from
/// `RunRepertoire::accepted` is one of several causes — no glyph for the
/// scalar, the embedded subset's floor, a scalar above the BMP — which the
/// repertoire does not tell apart, so [`EditRefusal::RunCannotTake`] reports
/// the measurement (the letter is not in the set) rather than borrowing
/// `FontLacksTheCharacter`'s cause. All of them share one remedy: another face.
///
/// # `typed: None`, and it is not an omission
///
/// [`pdfcer_gui_textprops::refusedchar::record`]'s last argument is *what
/// the operator was trying to write*, and it exists because the commit-time
/// refusal destroys the draft: without it, taking the offer changes the face
/// and leaves the operator to retype the word. **Here the draft is still
/// alive.** He is standing in the text, his caret has not moved, and every
/// character before the refused one is still in the box. Handing the offer a
/// copy of the text to re-apply would make the offer re-write text that has not
/// been lost — the same word twice.
///
/// So this recorder is the *pre*-commit twin of [`record_edit_text_refusal`],
/// and the difference between them is exactly one fact: whether the draft
/// survived. That difference is also the one clause
/// [`EditRefusal::RunCannotTake`]'s sentence carries and its two neighbours
/// cannot — *"nothing you have already typed is lost"* — and it is pinned by a
/// test in `text::editrefusal` so a later edit cannot quietly give it to one of
/// them.
///
/// [`EditRefusal::RunCannotTake`]: pdfcer_gui_base::text::textedit::EditRefusal::RunCannotTake
/// [`EditRefusal::RunDrawsTwoWays`]: pdfcer_gui_base::text::textedit::EditRefusal::RunDrawsTwoWays
pub fn record_key_refused(
    page: usize,
    run: usize,
    character: char,
    two_ways: bool,
    base_font: String,
) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        //
        format!(
            "text-edit-key-declined page={page} run={run} character='{character}' two_ways={} \
             character_font={base_font}",
            u8::from(two_ways)
        )
    });
    record_edit_text(if two_ways {
        pdfcer_gui_base::text::textedit::EditRefusal::RunDrawsTwoWays(character)
    } else {
        pdfcer_gui_base::text::textedit::EditRefusal::RunCannotTake(character)
    });
    // O141's offer, raised in the same breath as the sentence — one event, two
    // surfaces, written together here so a build cannot say one without the
    // other. `typed: None`: see the note above.
    pdfcer_gui_textprops::refusedchar::record(page, run, character, base_font, two_ways, None);
}

/// **Record that a committed text edit was refused, and which kind of
/// refusal it was** — `OPERATOR_REQUESTS.md` **O140**, 2026-09-05.
fn record_edit_text(why: pdfcer_gui_base::text::textedit::EditRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::EditText(why)));
}

/// The refusal naming the engine's `UnsupportedCause`, or `None` when the
/// error carries none or its class is `EditCause::Other`, which keeps the
/// engine's generic sentence.
pub(crate) fn cannot_edit(
    error: &pdfcer_core::text_edit::EditError,
) -> Option<pdfcer_gui_base::text::textedit::EditRefusal> {
    use pdfcer_gui_base::text::editcause::EditCause;
    let pdfcer_core::text_edit::EditError::Unsupported(cause) = error else {
        return None;
    };
    let class = EditCause::of(cause);
    (class != EditCause::Other).then(
        || pdfcer_gui_base::text::textedit::EditRefusal::CannotEdit {
            cause: class,
            offered: cause.workaround().is_some(),
        },
    )
}

/// Whether the engine answered that the find text is on the page only across
/// show operators or text objects it does not join.
pub(crate) fn engine_says_split(error: &pdfcer_core::text_edit::EditError) -> bool {
    use pdfcer_core::text_edit::{EditError, NotFoundReason};
    matches!(
        error,
        EditError::NoMatch {
            reason: NotFoundReason::SplitRun { .. } | NotFoundReason::SpansTextObjects { .. },
            ..
        }
    )
}

/// What a refused text edit turned out to be.
struct Classified {
    kind: pdfcer_core::text_edit::RefusalKind,
    /// The text lies in one show operator, so far as the engine agrees.
    one_operator: bool,
    /// The pinned span names no operator at all.
    stale_pin: bool,
    /// The engine found the text only across pieces it does not join.
    engine_split: bool,
    /// The character the engine could not encode, and the face it refused.
    missing: Option<(char, String)>,
    /// The refused character has two glyphs in the font.
    two_ways: bool,
    why: pdfcer_gui_base::text::textedit::EditRefusal,
}

impl Classified {
    fn of(
        one_operator: bool,
        error: &pdfcer_core::text_edit::EditError,
        typed: Option<&pdfcer_gui_textedit::Committing>,
    ) -> Self {
        use pdfcer_core::text_edit::RefusalClass;
        use pdfcer_gui_base::text::textedit::{EditRefusal, RefusedCharacter};

        let kind = error.refusal_kind();
        // `NoMatch` and `PinnedSpanNotFound` both arrive as
        // `RefusalKind::NotFound` and mean opposite things: *the text does not
        // begin at your pin* versus *your pin names no operator at all*. Only
        // the error tells them apart, and it is matched on the variant because
        // its `Display` is the engine's to reword.
        let stale_pin = matches!(
            error,
            pdfcer_core::text_edit::EditError::PinnedSpanNotFound { .. }
        );
        // The engine says when the text is there only across pieces it will not
        // join; that answer outranks the shell's own operator count, which still
        // decides a pinned request the engine confined to one operator.
        let engine_split = engine_says_split(error);
        let one_operator = one_operator && !engine_split;
        let char_kind = refused_char_kind(error, typed);
        let two_ways = matches!(
            char_kind,
            Some(RefusedCharacter::TwoGlyphsFor(_) | RefusedCharacter::HeldTwoGlyphsFor(_))
        );
        let why = char_kind
            .is_none()
            .then(|| cannot_edit(error))
            .flatten()
            .unwrap_or_else(|| EditRefusal::of(kind, one_operator, char_kind, stale_pin));
        Self {
            kind,
            one_operator,
            stale_pin,
            engine_split,
            missing: missing_character(error),
            two_ways,
            why,
        }
    }

    /// Say the classification on the trace.
    ///
    /// Every field is one whitespace-free word a check can compare literally,
    /// so none is `{:?}` of a payload: `character` is spelled as
    /// `props::refusedchar` spells it (`'q'`, or `none`), `said` is
    /// `EditRefusal::name`, and the flags are `0` or `1`.
    fn trace(&self, page: usize, run: usize) {
        pdfcer_gui_base::diag::trace(|| {
            let said = self.why.name();
            let (character, character_font) = match &self.missing {
                Some((c, font)) => (format!("'{c}'"), font.clone()),
                None => ("none".to_owned(), "none".to_owned()),
            };
            let (kind, one_operator) = (self.kind, self.one_operator);
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "edit-text-classified page={page} run={run} kind={kind:?} \
                 one_operator={one_operator} stale_pin={} engine_split={} \
                 character={character} character_font={character_font} said={said}",
                u8::from(self.stale_pin),
                u8::from(self.engine_split)
            )
        });
    }
}

/// **Classify the engine's refusal of a committed text edit, say it on the
/// trace, and put the sentence in the slot** — the one entry point
/// `app::actions::apply`'s `edit_text` arm calls.
pub fn record_edit_text_refusal(
    page: usize,
    run: usize,
    one_operator: bool,
    error: &pdfcer_core::text_edit::EditError,
) {
    // Read from the caret's last commit because the caller holds only the
    // session and the error; what this edit tried to write is known to the
    // function that planned it.
    let typed = pdfcer_gui_textedit::last_commit().filter(|c| c.page == page && c.run == run);
    let found = Classified::of(one_operator, error, typed.as_ref());
    found.trace(page, run);
    record_edit_text(found.why);
    offer_workaround(page, run, error);
    // The offer is raised in the same breath as the sentence: the bar says what
    // stopped, and `props::refusedchar` names the character and holds the
    // control. One without the other leaves the operator with nothing to act on.
    if let Some((character, base_font)) = found.missing {
        pdfcer_gui_textprops::refusedchar::record(
            page,
            run,
            character,
            base_font,
            found.two_ways,
            typed,
        );
    }
}

/// **The character the engine could not encode, and the face it was refused
/// against** — or `None` when the refusal was not about one character.
fn missing_character(error: &pdfcer_core::text_edit::EditError) -> Option<(char, String)> {
    match error {
        pdfcer_core::text_edit::EditError::Refused(refusal) => {
            Some((refusal.character?, refusal.base_font.clone()))
        }
        _ => None,
    }
}

/// Which character-level refusal this is. An ambiguous character the commit
/// did not add is one the text already held. `edit_text` keeps a held letter's
/// code, so this arises only where it cannot tell which code belongs to which
/// letter: the matched text occurs more than once in its show operator, or a
/// code shows a ligature.
fn refused_char_kind(
    error: &pdfcer_core::text_edit::EditError,
    typed: Option<&pdfcer_gui_textedit::Committing>,
) -> Option<pdfcer_gui_base::text::textedit::RefusedCharacter> {
    use pdfcer_core::text_edit::RInvTrigger;
    use pdfcer_gui_base::text::textedit::RefusedCharacter;

    let pdfcer_core::text_edit::EditError::Refused(refusal) = error else {
        return None;
    };
    let c = refusal.character?;
    Some(if refusal.trigger == RInvTrigger::Ambiguous {
        if typed.is_none_or(|t| RefusedCharacter::added(c, &t.original, &t.replacement)) {
            RefusedCharacter::TwoGlyphsFor(c)
        } else {
            RefusedCharacter::HeldTwoGlyphsFor(c)
        }
    } else {
        RefusedCharacter::NotInTheFont(c)
    })
}

/// Raise the Properties panel's offer when the engine names a workaround for
/// this refusal, or say the workaround itself was refused.
fn offer_workaround(page: usize, run: usize, error: &pdfcer_core::text_edit::EditError) {
    use pdfcer_gui_textprops::workaround;
    if let pdfcer_core::text_edit::EditError::WorkaroundRefused { why, .. } = error {
        workaround::record_failed(why.clone());
        return;
    }
    let Some(offered) = error.workaround() else {
        return;
    };
    let typed = pdfcer_gui_textedit::last_commit().filter(|c| c.page == page && c.run == run);
    if let Some(typed) = typed {
        workaround::record(typed, offered);
    }
}
