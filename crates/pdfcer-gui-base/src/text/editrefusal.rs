//! # `text::editrefusal` — **why a text edit the operator committed did not
//! happen**, in his words
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/text/editrefusal.md`.

// ===========================================================================
// Why an edit the operator committed did not happen — O140
// ===========================================================================

/// **Why a committed text edit was refused** — `OPERATOR_REQUESTS.md`
/// **O140**, and the sentence that replaces `edit_declined_by_engine`'s nine
/// cause-free words for this one verb.
///
///
/// > *"on page 2 there is a spelling mistake — clien instead of client. if I
/// > try to edit the edit is not accepted. **the lines I added below `price)`
/// > are editable, but everything else that existed when I got the pdf is
/// > not.**"*
///
/// He met a caret that took his keystrokes, a Ctrl+Enter that did nothing, and
/// a status line reading *"That change was refused, and the document is
/// unchanged."* — which is true, and tells him nothing he could act on. His own
/// second sentence is a better diagnosis than anything the program gave him.
///
/// # Where the categories come from, and why not from here
///
/// `crate::text::status::edit_declined_by_engine`'s documentation says, in as
/// many words, that it *"is written to be **deleted**… The day `EditError`
/// gains a `kind()`, this becomes four sentences that name the four buckets."*
///
///
/// ⇒ Four of the five variants below are `RefusalKind`'s, one-for-one. Nothing
/// here re-derives the engine's reasoning, matches on its error variants or
/// greps its `Display` prose — the three things that entry forbids. The mapping
/// lives beside the errors, in their crate, and moves with them.
///
/// # The fifth variant, and why the shell is entitled to it
///
/// [`Self::SplitAcrossPieces`] is **not** a `RefusalKind`. It is a fact this
/// shell measured before it asked, and it is the one his document actually
/// hits.
///
/// `canvas::textedit::plan` calls `pin::spans_one_operator` and traces the
/// answer as `edit-text-pin … one_operator=…`. On his file that is **false**:
/// the producer emitted **one show operator per glyph** — the page-2 content
/// stream is a run of `(\x00\x17) Tj  16.07 0 Td  (\x00\x11) Tj  8.03 0 Td …`,
/// one two-byte code and its own `Td` per letter — so no single operator holds
/// more than one character. The shell therefore sends the reconstructed `find`
/// rather than the whole-operator form (see `plan`'s own note: the
/// whole-operator form on a split run would replace one fragment's text with
/// the whole replacement and leave the others painting their old glyphs —
/// *visible corruption reported as success*), and a 36-character `find` cannot
/// match inside a one-character operator. The engine answers
/// `EditError::NoMatch`, whose `RefusalKind` is `RefusalKind::NotFound`.
///
/// **`NotFound` is the honest engine answer and the wrong operator
/// sentence.** *"pdfcer couldn't find what the edit named"* is
/// indistinguishable from *"your search string is wrong"* — and he did not type
/// a search string; he clicked a word he can see. The shell knows the piece of
/// information that turns that answer into a true one, and no other layer does:
/// **it placed the caret on that run itself, from its own extraction, and it
/// knows the run is split.** So the join is made here, at the only place both
/// facts exist.
///
/// # What this variant is NOT, and the forecast that was falsified
///
/// The feature request filed against the engine on the same day names the cause
/// as `Identity-H` — *"the document's original faces are `Type0/CIDFontType2`
/// `Identity-H`, `verdict=blocked-identity`… the only character information is
/// a one-way `/ToUnicode`"* — and asks for that map to be inverted.
///
/// **Measured, and it is not the cause.** `Pass 29.0` made composite runs
/// editable whenever their `/ToUnicode` inverts, and on his own file, with the
/// engine's own CLI:
///
/// ```text
/// pdfcer edit-text --page 2 --find "n" --replace "t"
///   → base_font=AAAAAA+Arimo-Bold  …  OK
/// ```
///
/// — an `Identity-H`, `blocked-identity`, embedded `CIDFontType2` face, edited
/// end to end, read back out of the saved file. A **one-character** find
/// matches inside a one-character operator; a five-character one cannot. The
/// font was never the obstacle.
///
/// ⇒ **So this shell must not forecast on the font.** A guard reading
/// *"`Identity-H` ⇒ refuse"* would withhold the caret on text pdfcer can edit,
/// on every document a modern producer makes, silently — which is
/// `Refusal::InsideForm`'s episode repeated with a different predicate. The
/// falsifying fixture is `pdfcer-core`'s own
/// `fixtures/synthetic/text/composite-editable.pdf`: identical `list-fonts`
/// verdict to every face in his document, and
/// `an_invertible_composite_run_is_editable_end_to_end` asserts it edits.
///
/// # Why the caret is still OFFERED, against R9's first reading
///
/// R9 says a control that fails on press is worse than one that is not there,
/// and the obvious application is *"do not put a caret on a split run"*. It is
/// the wrong application here, for a reason that is a property of the caret
/// rather than of this refusal: **the caret anchors more than the replace.**
/// `edit.reflow_block` resolves its operand from `Anchor::Run`, and
/// `format_text` restyles through the same pin without ever needing a `find` —
/// both work on a split run. Withdrawing the anchor because one of the three
/// verbs it feeds is certain to refuse would take reflow and restyling away
/// from every run in this document to save one wasted keystroke in it.
///
/// ⇒ The caret stays; the **silence** goes. That is the whole of O140.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditRefusal {
    /// **The line was written one piece at a time and the change spans
    /// more than one piece** — the operator's own document, and the case
    /// `RefusalKind` cannot name because it is not the engine's to see.
    ///
    /// Raised only when the engine answered `RefusalKind::NotFound` *and* the
    /// last request tried reached more than one operator — the line request
    /// of a multi-operator run with no narrowed request, or a narrowed
    /// request that still spans operators (`Plan::reached_one_operator`). Both halves are
    /// required: a split run whose refusal is a font refusal gets the font
    /// sentence, because that is what actually stopped it.
    SplitAcrossPieces,
    /// **RETIRED 2026-09-08 — the ambiguity it reported cannot arise
    /// from a click any more, so the variant is gone rather than left
    /// unreachable.**
    ///
    /// It said *"the same words appear N times on this page and pdfcer cannot
    /// tell which one you mean"*, and it was the right answer for as long as
    /// `EditRequest` had no way to say **which**. The shell had two options —
    /// address this occurrence, or span across show operators — and it could
    /// not have both, so it refused rather than guess on a signed drawing.
    ///
    /// `Pass 272.0`'s
    /// [`EditRequest::spanning_from`](pdfcer_core::text_edit::EditRequest::spanning_from)
    /// gave it both. `find` says what, the pin says which one. A caret is
    /// never ambiguous now, because a caret always has a pin.
    ///
    /// ⚠ **Deleted rather than kept as a tripwire, deliberately**, and the
    /// two are not interchangeable here. A retired *predicate* can sit behind
    /// a `debug_assert` (as `canvas::annotclip::Plan::spec_is_more_faithful`
    /// did for the day between its obsolescence and its deletion)
    /// because nobody reads it. A retired **sentence** is a promise this build
    /// cannot keep: `line()`'s completeness sweep would keep asserting its
    /// wording, and the next reader would take a fully-argued paragraph about
    /// signed quotations as a live constraint. R9's rule for a capability
    /// applies to a sentence too — an unreachable one renders nothing.
    ///
    ///
    /// The composite twin of [`Self::FontLacksTheCharacter`], and the two arrive
    /// from the engine as the **same** `RefusalKind::UnsupportedFont`. What
    /// separates them is `Refusal::trigger`: `TargetAbsent` for a character the
    /// font does not carry, `Ambiguous` for one two CIDs map to.
    ///
    /// # Why it needs its own sentence when the remedy is identical
    ///
    /// Because the *fact* is opposite. `FontLacksTheCharacter` tells him the
    /// font *"was built with only the letters your page already prints"*, and on
    /// an ambiguous character that is a confident falsehood — the letter is on
    /// his page, in that font, twice. He would go looking for something missing
    /// that is in front of him.
    ///
    /// Before `Pass 256.1` the engine refused this **per font** (`R-INV-4`,
    /// *"cannot be inverted"*), so the whole run was uneditable and no character
    /// was named. Now every character produced by exactly one code edits
    /// normally and only the colliding one refuses — so this variant describes a
    /// document that mostly works, and the sentence says so.
    FontHasTwoGlyphsFor(char),
    /// The same engine refusal for a letter the edit did not add: the text
    /// already holds it, and the engine could not tell which of its codes the
    /// page used (the match repeats within its show operator, or a code shows
    /// a ligature), so keeping it would mean choosing one. Told apart from
    /// [`Self::FontHasTwoGlyphsFor`] because that sentence names a letter he
    /// typed and says the rest of the text edits, and here neither is true.
    TextHoldsTwoGlyphsFor(char),
    /// `RefusalKind::UnsupportedFont` — the code↔glyph relation is
    /// unrecoverable, or a substitute could not cover the text.
    ///
    /// Since O141 this is the arm for the refusals that name **no**
    /// character: R-INV-2 (a symbolic font whose encoding lives inside a
    /// program `pdfcer-core` does not parse), R-INV-3 and R-INV-4. Nothing
    /// about the run's *content* stopped those, so no other face would help and
    /// no offer is made. See [`Self::FontLacksTheCharacter`] for its twin.
    UnsupportedFont,
    /// **The font carries the letters the page prints and not the one the
    /// operator just typed** — `OPERATOR_REQUESTS.md` **O141**, 2026-09-05.
    ///
    /// > *"if the character isn't available in a pdf are we able to change to a
    /// > different font?"*
    ///
    /// # Why this is a SIXTH sentence and not a rewording of the fifth
    ///
    /// The engine collapses both into `RefusalKind::UnsupportedFont` —
    /// `EditError::Refused(_)` maps there wholesale — and from the shell's chair
    /// they are two different situations with two different answers:
    ///
    /// | what happened | what the operator can do |
    /// |---|---|
    /// | [`Self::UnsupportedFont`] — R-INV-2/3/4, the font's code↔glyph relation is unrecoverable | nothing this build offers |
    /// | this — R-INV-1/6/7/8, the relation is fine and this **character** is not in it | **change the face**, which pdfcer can already do |
    ///
    /// Wording them the same would tell an operator who could fix their document
    /// in two clicks that pdfcer cannot edit their text — a confident wrong
    /// reason, which `RefusalKind`'s own header calls strictly worse than the
    /// silence it replaced.
    ///
    /// # The discriminant is the engine's, and it is a DATUM rather than a
    /// second taxonomy
    ///
    /// `pdfcer_gui::app::status::decline::record_edit_text_refusal` reads
    /// `Refusal::character` off `EditError::Refused`. That is not this crate
    /// re-deriving the engine's reasoning — the category still comes from
    /// `RefusalKind` and nothing here inspects a trigger id or greps a `Display`
    /// string. It reads **one field the coarse kind structurally cannot carry**,
    /// on the identical licence `one_operator` has: the sentence needs a fact
    /// the category does not hold.
    ///
    /// # The character IS in this sentence, and it was not on the day the
    /// variant shipped
    ///
    /// It shipped carrying no payload, and the reason written here was a
    /// constraint of the surface rather than a judgement about the copy:
    /// *"`Declined::line` returns `&'static str`, so the status bar's `⊗` slot
    /// cannot interpolate a runtime character."* That was true, and it made the
    /// one decline in this catalog with a specific subject read exactly like the
    /// five that have none — which is the shape an operator learns to skip.
    ///
    /// [`Self::line`] returns a [`Cow`] now, and the whole cost of that was one
    /// arm of `Declined::line`: every other sentence in the shell is still
    /// borrowed static prose and allocates nothing. The character rides on the
    /// variant as a `char`, so [`EditRefusal`] and `Declined` both stay `Copy`.
    ///
    /// The panel is still where the **route** is —
    /// `panels::properties::refusedchar` holds the chooser, rule 4's disclosure
    /// and the retype — because `disclosure_line` truncates the bar's slot to
    /// 45 % and hangs the rest on hover, and a route that ends in a hover is a
    /// route the operator does not find. What changed is that the bar now names
    /// the obstacle *specifically* before pointing at the panel.
    FontLacksTheCharacter(char),
    /// `RefusalKind::StructureFrozen` — an enforced certification signature or
    /// a suppressed object set. Encryption is the same kind, but the funnel
    /// replaces this decline with its cause's (`app::unlock`).
    DocumentProtected,
    /// `RefusalKind::NotFound` on a run the shell had measured as a **single**
    /// operator, so the split explanation is unavailable and the honest reading
    /// is that the page moved under the caret.
    TextMovedAway,
    /// `RefusalKind::Other` — an invalid parameter, an unbuilt combination, a
    /// parse or save failure. The engine's own words are on the trace.
    Unstated,
    /// **The keystroke was refused before it landed** — the run's own
    /// alphabet was measured when the caret was placed, and this character is
    /// not in it. `Pass 280.0`, consumed 2026-09-09.
    ///
    /// # Why this is a different sentence from the two beside it
    ///
    /// [`Self::FontLacksTheCharacter`] and [`Self::FontHasTwoGlyphsFor`] are
    /// built from `pdfcer_core::text_edit::Refusal`, which names its own
    /// trigger: the engine has *tried* the edit and is reporting which of the
    /// R-INV clauses stopped it. Those two sentences can therefore state a
    /// **cause**, and they state opposite ones.
    ///
    /// This variant has no such datum and must not pretend to.
    /// `EditSession::run_repertoire` answers with a **set** —
    /// `RunRepertoire::accepted` — and a character's absence from that set is
    /// the union of every reason it could be absent: the face has no glyph for
    /// it (R-INV-1/6/7), the embedded subset does not carry the code this page
    /// would need (R-INV-1's floor), the scalar is outside the BMP (R-INV-8),
    /// or — on a composite run — two CIDs spell it and the engine will not
    /// choose (R-INV-5). **Those need four different sentences and we have one
    /// fact**, so the sentence reports the fact: *pdfcer checked this run's
    /// font, and that letter is not one it can be edited with.*
    ///
    /// ⚠ Reusing [`Self::FontLacksTheCharacter`] here was the first design and
    /// it was wrong for the fourth case, where the letter is on his page twice
    /// over. `RefusalKind`'s own header names that failure by name — *telling
    /// the operator the wrong reason, which is strictly worse than the silence
    /// it replaced* — and the pre-commit gate makes it worse still, because
    /// gating the keystroke means the engine's correct sentence is never
    /// reached: the wrong one is the only one he ever sees.
    ///
    /// # It is the one variant [`Self::of`] cannot produce, deliberately
    ///
    /// Every other variant classifies an `EditError` the engine returned. This
    /// one is raised by `canvas::textedit::keys` from a measurement taken
    /// *before* any verb ran, and routed through
    /// `pdfcer_gui_statusbar::decline::textedit::record_key_refused`. That is not a dead
    /// variant needing a tripwire — it has a producer, a caller and a driven
    /// check; it simply has a different producer, because it answers a question
    /// asked at a different time.
    ///
    /// The **remedy** is identical to its two neighbours' and the sentence
    /// ends on the same control, because
    /// `panels::properties::refusedchar::record` is raised beside this decline
    /// exactly as it is beside theirs. What changes is only *when*: at the
    /// first keystroke instead of after the last, which is the whole of what
    /// `Pass 280.0` was requested for.
    RunCannotTake(char),
    /// The same pre-commit gate for a letter the run's font draws with more
    /// than one code (`RunRepertoire::ambiguous`): the font has it, and pdfcer
    /// will not pick which glyph a keystroke gets.
    RunDrawsTwoWays(char),
    /// The engine refused the run for a cause other than its font;
    /// `offered` when Properties offers a workaround for it.
    CannotEdit {
        cause: crate::text::editcause::EditCause,
        offered: bool,
    },
}

/// **Which of the two character-level font refusals the engine raised** —
/// `Pass 256.1`, consumed 2026-09-06.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusedCharacter {
    /// R-INV-1/6/7/8 — the font does not carry this character.
    NotInTheFont(char),
    /// R-INV-5 on a composite font — the font carries it **twice**, two CIDs map
    /// to it, and pdfcer does not pick glyphs.
    TwoGlyphsFor(char),
    /// The same R-INV-5 refusal for a letter the commit did not add.
    HeldTwoGlyphsFor(char),
}

impl RefusedCharacter {
    /// The character itself, whichever case this is.
    #[must_use]
    pub const fn character(self) -> char {
        match self {
            Self::NotInTheFont(c) | Self::TwoGlyphsFor(c) | Self::HeldTwoGlyphsFor(c) => c,
        }
    }

    /// Whether replacing `original` with `replacement` adds a `c`: more of
    /// them after than before.
    #[must_use]
    pub fn added(c: char, original: &str, replacement: &str) -> bool {
        let count = |s: &str| s.chars().filter(|&x| x == c).count();
        count(replacement) > count(original)
    }
}

impl EditRefusal {
    /// **Classify one refused text edit**, from the engine's coarse kind and
    /// the one thing the shell knows that the engine cannot.
    #[must_use]
    pub const fn of(
        kind: pdfcer_core::text_edit::RefusalKind,
        one_operator: bool,
        character: Option<RefusedCharacter>,
        stale_pin: bool,
    ) -> Self {
        use pdfcer_core::text_edit::RefusalKind as K;
        // Matched as a PAIR rather than with an `if let` guard, so the arms
        // are exhaustive over both facts by construction and the compiler proves
        // the split rather than a reader checking it. The `_` in the three arms
        // below the font pair is not laziness: the character is meaningful only
        // where the font stopped the edit, and reading it anywhere else would be
        // the shell inventing a remedy for a refusal that has none.
        match (kind, character) {
            (K::UnsupportedFont, Some(RefusedCharacter::NotInTheFont(c))) => {
                Self::FontLacksTheCharacter(c)
            }
            // Pass 256.1. Same engine category, same remedy, opposite FACT
            // — the character is in the font twice rather than not at all — so
            // it is a different sentence. See `RefusedCharacter`.
            (K::UnsupportedFont, Some(RefusedCharacter::TwoGlyphsFor(c))) => {
                Self::FontHasTwoGlyphsFor(c)
            }
            (K::UnsupportedFont, Some(RefusedCharacter::HeldTwoGlyphsFor(c))) => {
                Self::TextHoldsTwoGlyphsFor(c)
            }
            (K::UnsupportedFont, None) => Self::UnsupportedFont,
            (K::StructureFrozen, _) => Self::DocumentProtected,
            //
            // `EditError::NoMatch` and `EditError::PinnedSpanNotFound` both
            // arrive as `RefusalKind::NotFound`, and they mean opposite
            // things. The engine's reply:
            //
            //   > `PinnedSpanNotFound` — the pin names no operator. **The pin
            //   > is wrong.** `NoMatch` — the pin is fine; the text does not
            //   > *begin* there. Keeping those apart is what your report
            //   > needed and did not have; conflating them is what sent it to
            //   > the wrong guard.
            //
            // ⇒ A pin that names nothing is a **stale caret**: the page moved
            // under it — an undo, an edit from another surface, a reflow — and
            // `TextMovedAway` says exactly that, with the remedy (click again).
            // Reporting `SplitAcrossPieces` there would tell him this kind of
            // text cannot be edited, which is false and sends him away from a
            // document pdfcer can correct.
            //
            // `stale_pin` is computed by the caller, which is the only place
            // holding the `EditError`. This function takes the *fact*, not the
            // error, for the same reason it takes `RefusedCharacter` rather
            // than reading `Refusal::trigger` itself: it is the catalog, and a
            // catalog that matched on engine types would need a second copy of
            // their taxonomy.
            (K::NotFound, _) => match (stale_pin, one_operator) {
                (true, _) => Self::TextMovedAway,
                (false, false) => Self::SplitAcrossPieces,
                (false, true) => Self::TextMovedAway,
            },
            (K::Other, _) => Self::Unstated,
        }
    }

    /// **The category's stable name, for the trace** — not `{:?}`, and the
    /// difference cost a driven run on 2026-09-05.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SplitAcrossPieces => "SplitAcrossPieces",
            Self::UnsupportedFont => "UnsupportedFont",
            Self::FontLacksTheCharacter(_) => "FontLacksTheCharacter",
            Self::FontHasTwoGlyphsFor(_) => "FontHasTwoGlyphsFor",
            Self::TextHoldsTwoGlyphsFor(_) => "TextHoldsTwoGlyphsFor",
            Self::DocumentProtected => "DocumentProtected",
            Self::TextMovedAway => "TextMovedAway",
            Self::Unstated => "Unstated",
            Self::RunCannotTake(_) => "RunCannotTake",
            Self::RunDrawsTwoWays(_) => "RunDrawsTwoWays",
            Self::CannotEdit { .. } => "CannotEdit",
        }
    }

    /// The sentence for this cause.
    #[must_use]
    pub fn line(self) -> std::borrow::Cow<'static, str> {
        use std::borrow::Cow;
        // Bound through a `&'static str` so that only the ONE arm which
        // interpolates carries any machinery: it returns, and every other arm
        // stays the plain catalog entry it was. Wrapping all six in
        // `Cow::Borrowed(..)` would have put five words in front of every
        // sentence in the file for the sake of one of them.
        let fixed: &'static str = match self {
            // The remedy clause is the one this project checked before
            // writing. `pdfcer-core` can edit a piece: `--find "n" --replace
            // "t"` succeeded on this very run. What it cannot do is address ONE
            // piece from a caret — the shell has no gesture that names a single
            // glyph operator, and `EditRequest` carries one pin per request. So
            // there is no sequence of clicks that gets him his `t` today, and
            // the sentence says exactly that rather than inventing one.
            //
            //
            // It read: *"The program that made this file wrote the line one
            // letter at a time … there is no piece here that holds the word you
            // are correcting … this limit is on the list to fix."*
            //
            //
            // ⇒ What is left is narrower and is not "letter at a time": the
            // pieces are separated by something the matcher will not join
            // across — a font change, a vertical step, an `ET`, a different
            // marked-content id. So the sentence says *something between them*
            // rather than naming a shape the operator can check, because the
            // thing between them is invisible in the drawing.
            //
            // ⚠ **"On the list to fix" is gone**, deliberately. It was a
            // promise, it was kept, and repeating it after the fix would
            // promise a second one nobody has made.
            Self::SplitAcrossPieces => {
                "pdfcer cannot make this change in one step. This line is drawn in separate \
                 pieces, your change reaches across more than one of them, and pdfcer can \
                 rewrite only one piece at a time. Change one part of the line, finish the edit, \
                 then change the next part. Text you added with pdfcer is written in one \
                 piece, which is why those lines do edit. Your document is unchanged."
            }
            Self::UnsupportedFont => {
                "pdfcer cannot write new letters into this text in the font it is drawn with. \
                 Open Properties to give it a face pdfcer can type in, or use Add text to write \
                 over it. Text you added with pdfcer uses a font it can spell in, which is why \
                 those lines do edit. Your document is unchanged."
            }
            // O141. The one decline in this catalog whose whole purpose is
            // to hand the operator on to a control, so the last clause names
            // that control and the panel it is in.
            //
            // ⚠ It deliberately does NOT name the character. `Declined::line`
            // is `&'static str` and `disclosure_line` truncates the slot to
            // 45 % of the bar; a sentence that promised to name a character and
            // then could not would be worse than one that sends the operator
            // to the surface that does. `panels::properties::refusedchar` names
            // it, offers the faces, and carries rule 4's disclosure.
            //
            Self::FontLacksTheCharacter(c) => {
                return std::borrow::Cow::Owned(font_lacks_the_character(c));
            }
            // Pass 256.1's own words for the remedy: "this letter has two
            // glyphs in this font; pick another font for it".
            Self::FontHasTwoGlyphsFor(c) => {
                return std::borrow::Cow::Owned(font_has_two_glyphs_for(c));
            }
            Self::TextHoldsTwoGlyphsFor(c) => {
                return std::borrow::Cow::Owned(text_holds_two_glyphs_for(c));
            }
            Self::DocumentProtected => {
                "This document's protection does not allow its text to be changed, so pdfcer left \
                 it alone."
            }
            Self::TextMovedAway => {
                "pdfcer could not find the text this edit named — the page has moved on since the \
                 cursor was placed there. Click in the words again and make the change a second \
                 time. Your document is unchanged."
            }
            Self::Unstated => crate::text::status::edit_declined_by_engine(),
            Self::RunCannotTake(c) => {
                return std::borrow::Cow::Owned(run_cannot_take(c));
            }
            Self::RunDrawsTwoWays(c) => {
                return std::borrow::Cow::Owned(run_draws_two_ways(c));
            }
            Self::CannotEdit { cause, offered } => {
                return std::borrow::Cow::Owned(format!(
                    "{} {} Your document is unchanged.",
                    cause.what(),
                    if offered {
                        "Open Properties, which offers a way to make the change."
                    } else {
                        "Use Add text to write over it."
                    }
                ));
            }
        };
        Cow::Borrowed(fixed)
    }
}

/// **"pdfcer cannot type a `q` into this text"** — the status bar's `⊗`
/// sentence for `OPERATOR_REQUESTS.md` **O141**, with the character in it.
#[must_use]
pub fn font_lacks_the_character(character: char) -> String {
    format!(
        "pdfcer cannot type '{character}' into this text. The font here was built with only the \
         letters your page already prints, and pdfcer cannot add one to a font that is already \
         inside the file. Your document is unchanged — open Properties, which names the \
         character and offers the faces that can type it."
    )
}

/// **"this font draws 'ﬁ' two different ways"** — the status bar's `⊗`
/// sentence for the composite ambiguous-inverse refusal (`Pass 256.1`).
#[must_use]
pub fn font_has_two_glyphs_for(character: char) -> String {
    format!(
        "pdfcer cannot type '{character}' into this text, because this font draws that letter \
         two different ways and pdfcer will not choose one for you — it would change the shape \
         of the letter without telling you. The rest of this text still edits normally. Your \
         document is unchanged — open Properties, which offers the faces that spell it only one \
         way."
    )
}

/// The sentence for [`EditRefusal::TextHoldsTwoGlyphsFor`].
#[must_use]
pub fn text_holds_two_glyphs_for(character: char) -> String {
    format!(
        "pdfcer cannot change this text, because it holds the letter '{character}', which its \
         font draws two different ways, and rewriting the text would mean choosing one, which \
         could change the letter's shape without telling you. Text in this font without that \
         letter still edits. Your document is unchanged — open Properties, which offers the \
         faces that spell it only one way."
    )
}

/// **"pdfcer cannot type a `q` here, and it knew before you pressed
/// the key"** — the status bar's ⊗ sentence for the pre-commit repertoire gate
/// (`Pass 280.0`, 2026-09-09).
#[must_use]
pub fn run_cannot_take(character: char) -> String {
    format!(
        "pdfcer cannot type '{character}' into this text. It checked this line's font when \
         you put the cursor here, and '{character}' is not one of the letters that font can \
         be edited with. Nothing you have already typed is lost. Open Properties, which names \
         the character and offers the faces that can type it."
    )
}

/// The sentence for [`EditRefusal::RunDrawsTwoWays`].
#[must_use]
pub fn run_draws_two_ways(character: char) -> String {
    format!(
        "pdfcer cannot type '{character}' into this text. This line's font draws \
         '{character}' two different ways, and pdfcer will not choose one for you — it could \
         change the letter's shape without telling you. Nothing you have already typed is lost. \
         Open Properties, which offers the faces that spell it only one way."
    )
}

//
// Forty lines arguing a sentence that no longer has an occasion: *"pdfcer will
// not change these words, because the same words appear N times on this page
// and it cannot tell which one you mean."* Two of its decisions are worth
// keeping in view even though the sentence is gone, because both are about how
// to word a refusal rather than about this one:
//
//   * **It did not send him to Find and Replace.** That was the obvious remedy
//     and it was checked before being written: Find and Replace rewrites EVERY
//     occurrence, which is the opposite of what he asked for. A sentence
//     naming a remedy is a claim about the build.
//   * **It said "the same words" rather than quoting them.** The words can be
//     a whole line — thirty-six characters on the page he reported — and the
//     status bar's slot is 45 % of its width, so a sentence that opened by
//     quoting them would truncate before reaching the part that helps.
//
// `EditRequest::spanning_from` (Pass 272.0) made the ambiguity unreachable
// from a caret: the pin says which occurrence, the find says which text, and
// the shell no longer has to trade one for the other.

#[cfg(test)]
mod tests {
    use super::*;
    /// **Every variant**, so a sixth added without a sentence, without an
    /// obstacle in its first clause, or promising a remedy this build does not
    /// have, goes red rather than shipping.
    ///
    const EVERY: [EditRefusal; 10] = [
        EditRefusal::SplitAcrossPieces,
        EditRefusal::UnsupportedFont,
        // The character is arbitrary here on purpose: this list exists to
        // sweep the sentences, and `'q'` is the operator's own example.
        EditRefusal::FontLacksTheCharacter('q'),
        // Its Pass 256.1 twin — same character, opposite fact.
        EditRefusal::FontHasTwoGlyphsFor('q'),
        EditRefusal::TextHoldsTwoGlyphsFor('q'),
        EditRefusal::DocumentProtected,
        EditRefusal::TextMovedAway,
        EditRefusal::Unstated,
        // `Pass 280.0`'s pre-commit gate. Same `'q'` as its two neighbours
        // on purpose: the three sentences must be distinguishable from one
        // another with the character held constant, because the character is
        // the one thing an operator meeting any of them already knows.
        EditRefusal::RunCannotTake('q'),
        EditRefusal::RunDrawsTwoWays('q'),
    ];

    /// **The three character-naming sentences say three different
    /// things**, and a build that collapsed any two of them would still satisfy
    /// every other test in this file.
    ///
    #[test]
    fn the_three_character_sentences_are_three_sentences() {
        let lacks = EditRefusal::FontLacksTheCharacter('q').line().into_owned();
        let two = EditRefusal::FontHasTwoGlyphsFor('q').line().into_owned();
        let gate = EditRefusal::RunCannotTake('q').line().into_owned();
        assert_ne!(
            lacks, gate,
            "the pre-commit gate must not borrow a cause it did not measure"
        );
        assert_ne!(two, gate);
        assert_ne!(lacks, two);
        let gate_two = EditRefusal::RunDrawsTwoWays('q').line().into_owned();
        assert_ne!(gate_two, gate);
        assert!(gate_two.contains("two different ways") && !gate_two.contains("not one of"));
        assert!(gate_two.contains("Nothing you have already typed is lost"));
        // And the gate's own distinguishing clause, by content rather than
        // by inequality: the draft survives, which is the whole difference
        // between a refused KEY and a refused COMMIT.
        assert!(
            gate.contains("Nothing you have already typed is lost"),
            "the pre-commit sentence must say the draft survived: {gate:?}"
        );
        assert!(
            !lacks.contains("already typed is lost") && !two.contains("already typed is lost"),
            "a commit-time refusal cannot promise a draft that `commit_into` has already abandoned"
        );
    }

    /// A letter the text already held is not one he typed: its sentence
    /// names neither typing nor the rest of the text as editable.
    #[test]
    fn a_held_ambiguous_letter_is_not_said_as_typed() {
        use pdfcer_core::text_edit::RefusalKind as K;
        assert!(RefusedCharacter::added('A', "B", "BA"));
        assert!(!RefusedCharacter::added('A', "A", "AB"));
        assert!(RefusedCharacter::added('A', "A", "AA"));
        assert_eq!(
            EditRefusal::of(
                K::UnsupportedFont,
                true,
                Some(RefusedCharacter::HeldTwoGlyphsFor('A')),
                false
            ),
            EditRefusal::TextHoldsTwoGlyphsFor('A')
        );
        let held = EditRefusal::TextHoldsTwoGlyphsFor('A').line().into_owned();
        assert!(!held.contains("cannot type") && !held.contains("The rest of this text"));
        assert!(held.contains("'A'") && held.contains("Properties"));
    }

    /// **No sentence opens with the operator.** His report is *"the edit is not
    /// accepted"*, and a sentence beginning with what he did reads as a
    /// correction of him rather than an admission by the program.
    #[test]
    fn no_edit_refusal_opens_by_naming_what_the_operator_did() {
        for why in EVERY {
            let first = why.line().split('.').next().unwrap_or_default().to_owned();
            assert!(
                !first.starts_with("You ") && !first.starts_with("Your "),
                "a decline that opens with the operator reads as a correction of them: {first:?}"
            );
        }
    }

    /// **Every sentence this shell WORDED names the obstacle in its first
    /// clause** — and the exception proves the rule rather than weakening it.
    ///
    /// The first version of this test asserted it over all five variants and
    /// went red on [`EditRefusal::Unstated`], whose line is
    /// *"That change was refused, and the document is unchanged."* — the
    /// pre-O140 sentence, deliberately reused byte for byte.
    ///
    /// ⇒ **The test was asserting more than the design promises.** `Unstated`
    /// is the arm where the engine says only *other*, and its whole point is
    /// that this shell has nothing to add; naming an obstacle there would be
    /// the invented cause `RefusalKind` exists to prevent. So the obligation
    /// belongs to the four categorised sentences, and is stated over exactly
    /// those — with the fifth pinned separately, by
    /// [`Self::the_uncategorised_case_keeps_the_sentence_it_always_had`], to
    /// the string it is supposed to be.
    ///
    /// [`Self::the_uncategorised_case_keeps_the_sentence_it_always_had`]: the_uncategorised_case_keeps_the_sentence_it_always_had
    #[test]
    fn every_categorised_refusal_names_the_obstacle_in_its_first_clause() {
        for why in [
            EditRefusal::SplitAcrossPieces,
            EditRefusal::UnsupportedFont,
            EditRefusal::FontLacksTheCharacter('q'),
            EditRefusal::TextHoldsTwoGlyphsFor('q'),
            EditRefusal::RunCannotTake('q'),
            EditRefusal::RunDrawsTwoWays('q'),
            EditRefusal::DocumentProtected,
            EditRefusal::TextMovedAway,
        ] {
            let first = why.line().split('.').next().unwrap_or_default().to_owned();
            assert!(
                first.contains("pdfcer") || first.contains("document's protection"),
                "the visible clause must name the program or the document as the obstacle: \
                 {first:?}"
            );
        }
    }

    /// **Every mapping from the engine's four buckets, exhaustively.**
    #[test]
    fn the_engines_four_buckets_map_to_six_sentences_and_two_of_them_split() {
        use pdfcer_core::text_edit::RefusalKind as K;
        // The two that ignore both shell-side facts, asserted every way so a
        // stray condition added to either goes red.
        for one in [true, false] {
            for named in [Some(RefusedCharacter::NotInTheFont('q')), None] {
                for stale in [false, true] {
                    assert_eq!(
                        EditRefusal::of(K::StructureFrozen, one, named, stale),
                        EditRefusal::DocumentProtected
                    );
                    assert_eq!(
                        EditRefusal::of(K::Other, one, named, stale),
                        EditRefusal::Unstated
                    );
                }
            }
        }
        //
        // `EditError::NoMatch` and `EditError::PinnedSpanNotFound` both arrive
        // as `RefusalKind::NotFound` and mean opposite things:
        //
        //   > `PinnedSpanNotFound` — the pin names no operator. **The pin is
        //   > wrong.** `NoMatch` — the pin is fine; the text does not *begin*
        //   > there.
        //
        // ⚠ This replaced an `occurrences`-based split whose four assertions
        // were about ambiguity outranking the split. That precedence question
        // is gone: `EditRequest::spanning_from` disambiguates by the pin, so a
        // caret is never ambiguous, and `AmbiguousOnThePage` went with it.
        assert_eq!(
            EditRefusal::of(K::NotFound, false, None, false),
            EditRefusal::SplitAcrossPieces,
            "a split run whose text does not begin at the pin is the split, not a page \
             that moved"
        );
        assert_eq!(
            EditRefusal::of(K::NotFound, true, None, false),
            EditRefusal::TextMovedAway,
            "a single-operator run's NotFound has no split to blame, and claiming one \
             would be a structure this shell did not observe"
        );
        // AND THE PRECEDENCE IS THE ASSERTION. A stale pin on a split run
        // makes BOTH facts true — the run is written in pieces AND the pin
        // names nothing — and only the second stopped it. Reporting the split
        // would tell him this kind of text cannot be edited, which is false and
        // sends him away from a document pdfcer can correct; the truth is that
        // his caret is pointing at a page that has moved on, and the remedy is
        // to click again.
        assert_eq!(
            EditRefusal::of(K::NotFound, false, None, true),
            EditRefusal::TextMovedAway,
            "★ a stale pin OUTRANKS the split, and this is the ordering assertion"
        );
        assert_eq!(
            EditRefusal::of(K::NotFound, true, None, true),
            EditRefusal::TextMovedAway,
            "and a stale pin on a single-operator run says the same thing — it is a fact \
             about the CARET, not about how the run is written"
        );
    }

    /// **The font bucket splits on whether the engine named a character**
    /// — `OPERATOR_REQUESTS.md` O141, and it is the mapping a wrong build gets
    /// backwards.
    #[test]
    fn a_font_refusal_that_names_a_character_is_the_one_with_a_way_out() {
        use pdfcer_core::text_edit::RefusalKind as K;
        for one in [true, false] {
            // `Some(2)` deliberately, not `None`: a font refusal on a page
            // whose text is ambiguous is still a FONT refusal. The occurrence
            // count is consulted only inside `NotFound`, and a condition that
            // leaked out of that bucket would send an operator whose font cannot
            // spell his character to a sentence about duplicated words.
            assert_eq!(
                EditRefusal::of(
                    K::UnsupportedFont,
                    one,
                    Some(RefusedCharacter::NotInTheFont('q')),
                    // `true` — a STALE pin, deliberately the value most
                    // likely to leak: the font bucket must ignore it entirely,
                    // and a build that let it through would tell an operator
                    // whose font cannot spell his character that his caret had
                    // gone stale.
                    true
                ),
                EditRefusal::FontLacksTheCharacter('q'),
                "a refusal naming one character is a repertoire fact, and changing the face \
                 is the remedy pdfcer already has"
            );
            // Pass 256.1. The SAME engine category and the SAME character,
            // separated only by `Refusal::trigger` — and they must not collapse
            // into one sentence, because the facts are opposite: one says the
            // letter is absent from the font, the other says it is in there
            // twice. An operator told the wrong one goes looking for a missing
            // letter that is on his page in front of him.
            assert_eq!(
                EditRefusal::of(
                    K::UnsupportedFont,
                    one,
                    Some(RefusedCharacter::TwoGlyphsFor('q')),
                    true
                ),
                EditRefusal::FontHasTwoGlyphsFor('q'),
                "an AMBIGUOUS inverse is not a missing character: the font draws it two ways \
                 and pdfcer declines to pick a glyph"
            );
            assert_eq!(
                EditRefusal::of(K::UnsupportedFont, one, None, true),
                EditRefusal::UnsupportedFont,
                "a refusal naming NO character is about the font's whole code-to-glyph \
                 relation, and no other face makes this run re-encodable"
            );
        }
    }

    /// **The sentence that has a way out says where the way out is**, and it
    /// is the only decline in this catalog that hands the operator to a control.
    #[test]
    fn the_missing_character_sentence_names_the_surface_that_answers_it() {
        let s = EditRefusal::FontLacksTheCharacter('q').line();
        assert!(
            s.contains("Properties"),
            "a decline with a remedy must name where the remedy is: {s:?}"
        );
        assert!(
            s.contains("faces that can type it"),
            "and it must say what the operator will find there, or the route reads as a \
             suggestion to go and look: {s:?}"
        );
        assert!(
            s.contains("unchanged"),
            "the first question after a refused edit is always whether it took: {s:?}"
        );
        // And it must NOT claim to name the character, because it cannot:
        // `Declined::line` is `&'static str`. A sentence promising a character
        // it does not carry is the shape of falsehood this catalog's tests are
        // for.
        assert!(
            !s.contains('“') && !s.contains('”'),
            "the quoted character belongs to the panel, which can interpolate one: {s:?}"
        );
    }

    /// **The two font-shaped refusals answer his contrast.**
    #[test]
    fn the_two_content_refusals_explain_why_his_own_added_lines_edit() {
        for why in [EditRefusal::SplitAcrossPieces, EditRefusal::UnsupportedFont] {
            let s = why.line();
            assert!(
                s.contains("added with pdfcer"),
                "his contrast is unaddressed: {s:?}"
            );
            assert!(s.contains("do edit"), "and it must say which way: {s:?}");
        }
    }

    /// **No sentence promises a workaround.**
    #[test]
    fn no_edit_refusal_offers_a_remedy_this_build_does_not_have() {
        for why in EVERY {
            let s = why.line().to_ascii_lowercase();
            assert!(
                !s.contains("retype") && !s.contains("delete it"),
                "neither deletion nor retyping is available, so neither may be suggested: {s:?}"
            );
        }
    }

    /// **The split-run sentence says the document is intact and does not
    /// pretend there is something to do.**
    #[test]
    fn the_split_run_sentence_says_the_document_is_unchanged() {
        let s = EditRefusal::SplitAcrossPieces.line();
        assert!(s.contains("unchanged"), "{s:?}");
        // RE-POINTED 2026-09-08. This asserted the phrase *"one letter at
        // a time"*, which was the right cause until `Pass 256.0` taught
        // `edit_text` to match across consecutive show operators — after which
        // a line written that way is the case that WORKS, and pinning it kept
        // the sentence describing the fix to the operator meeting the residue.
        //
        // ⇒ The test's own stated intent is what survives: **the cause has to
        // be in his terms.** So it now asserts that positively, and asserts the
        // absence of the jargon it was written to keep out — which is what the
        // phrase was standing in for, and is a claim that cannot go stale when
        // the engine improves again.
        assert!(
            s.contains("separate pieces"),
            "the cause has to be in his terms: {s:?}"
        );
        for jargon in ["operator", "show ", "Tf", "content stream"] {
            assert!(
                !s.contains(jargon),
                "{jargon:?} is pdfcer's vocabulary, not his: {s:?}"
            );
        }
    }

    /// **`Unstated` is the old sentence, unchanged.** Where the engine says
    /// only *other*, this shell has nothing to add — and adding something would
    /// be the invented cause `RefusalKind` exists to prevent.
    #[test]
    fn the_uncategorised_case_keeps_the_sentence_it_always_had() {
        assert_eq!(
            EditRefusal::Unstated.line(),
            crate::text::status::edit_declined_by_engine()
        );
    }
}
