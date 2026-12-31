# `text::redact` — every word the redaction surface says

Consumed by [`pdfcer_gui_redact::panel`] (mark and review) and
[`crate::dialogs::redact`] (the apply transaction and its report).


> The wording rules here are stricter than anywhere else in this catalog,
> because **this is the one feature where a comfortable sentence is a
> security defect.** Three of them, and binding on anyone editing these
> strings:
>
> 1. **Never say "removed" without qualification when anything was left.**
>    A residual is named in the SAME sentence as the success, never in a
>    footnote the operator can miss.
> 2. **Never say "verified" unless a verification step actually ran.** One
>    does — [`crate::redact::prepare_redaction_apply`] greps the finished
>    bytes — so the word is earned; but [`verified_line`] is the only place
>    it may appear, and only from a clean
>    [`crate::redact::AbsenceVerification`].
> 3. **Never put the word "Undo" near a post-apply state.** Every OTHER edit
>    in pdfcer teaches the operator that undo is available until save; this
>    is the one moment that learned expectation is wrong, so the copy
>    corrects it on screen instead of leaving it to be assumed.


Rule 3 was written for a world in which an apply was a write, and it survived
`Pass 250.1`'s collapsing verb because that verb destroyed the undo log
outright. `Pass 250.2` makes it false as stated: the deferred route
**preserves undo completely**, and a staged removal can be undone — by
stepping back over the marks, or by calling it off with
[`cancel_button_staged`]. A rule forbidding the word "Undo" near that state
would forbid the true and useful sentence.

What the rule was actually protecting is the state where undo genuinely does
not help, and that state is now precisely nameable:

> **3′. Never suggest that Undo can recover content that has reached a
> file.** Before the save, undo works and the copy may say so. After it, no
> sentence may offer undo as a way back — not on the write-now
> destinations, not on the deferred one after
> [`saved_applying_redaction`], not anywhere.

The distinction is the whole of it: undo reaches the **arming**, and never
reaches the **removal**. `tests::no_post_apply_sentence_mentions_undo_as_a_way_back`
enforces 3′ over the sentences the removal has happened in, and the sweep's
membership list is now the load-bearing half — a sentence about a
*pre*-save state belongs out of it, and one about a post-save state belongs
in it.

## The one distinction every string here has to keep alive

`pdfcer_gui_commandtext::text::edit_redact`'s shipped tooltip states it in four
words — ***"Marking is reversible; applying is not"*** — and
`pdfcer_gui_chrome::ribbontabs::edit` explains why the two commands sit together in
that order: *"the asymmetry between them is the dangerous part."*

The single most-cited real-world redaction failure is an operator who
believes marking **is** redacting and ships the marked file. So the marking
copy never says "removed", the review count says the content is *still
there*, and the apply copy leads with permanence rather than burying it.

## A departure from the source, and it is about this shell rather than
about copy

The old shell's permanence statement already deviated from its own ui-spec,
because apply there wrote a **new file** and left the open document alone.
That was true here too until 2026-09-04, when the operator asked for the
choice every other edit in this shell gives him — *"why can't it just wait on
saving until I choose to save over the existing file or save as a new
file?"* — so the permanence statement now has **three** forms, one per
destination: [`permanence_statement`]`(false)` for a new file,
[`permanence_statement`]`(true)` for replacing the open file, and
[`permanence_statement_deferred`] for the destination that lands in the open
document and writes nothing, which is the default and the one he actually
asked for. The clause that does **not** change between the three is the full
rewrite and the impossibility of getting the content back; what changes is
what happens to the file he opened. What is new is that this shell's *ordinary*
save is incremental
and promises so on `file.save_copy`'s tooltip — which makes
[`single_revision_note`] carry more weight here than it did there: it is the
one place an operator is told that this write does **not** behave like the
save they already know.

## Conventions

[`crate::text`]'s, unchanged: sentence case and no trailing period on a
label, full sentences with punctuation for prose, an ellipsis on a control
that asks a question before acting.

One addition of this module's own: **`⚠` is the residual mark and the only
non-ASCII character used here.** It is measured drawable — `DEFECTS.md` D12
records the correction that established it — and
`crate::text::glyphs::tests::every_glyph_the_catalog_draws_has_a_glyph`
sweeps this file with the rest of the catalog, so a decorative glyph added
later that the bundled fonts cannot draw fails a test rather than shipping
as a box. That matters more on this surface than on any other: a residual
line whose first character is a broken box reads as a rendering failure, and
an operator who has decided a surface is broken stops reading it.

## Item notes

### `fn panel_intro`

States the whole two-phase model in one line, because an operator who
believes marking IS redacting is the single most-cited real-world redaction
failure. Carried verbatim from the old shell's `redact_panel_intro`.

### `fn search_hint`

The scanned-page caveat is mandatory rather than decorative, and it is
carried in **both** modes deliberately. A silent zero-match result on a
scanned page is a named real-world failure: an operator reads *"no matches"*
as *"nothing sensitive here"* rather than as *"nothing SEARCHABLE here"*,
and dropping the warning from one of two hints is how it stops being read.

The pattern form states the whole syntax, because it is two characters long
and an operator who has to go looking for it will type a literal instead and
get nothing.

### `fn mark_row`

The size is shown because two marks on one page are otherwise
indistinguishable in a list, and *"which one is the one I mis-marked?"* is
the question the list exists to answer.

### `fn permanence_statement`

The middle clause — the full rewrite, and that nothing brings the content
back — is true either way and is worded identically in both, deliberately:
it is the part the operator must not have to read twice to compare.

### `fn verified_line`

Rule 2 of the module header. It is shown only from a clean
[`crate::redact::AbsenceVerification`], and what licenses it is that a real
search ran over the real output bytes: `crate::redact::proof` re-parses the
finished document, decodes every stream in it, and greps both the decoded
content and the raw buffer.

The three clauses at the end are the three places it looked, named
individually rather than summarised, because *"we checked"* is a claim and
*"we looked in the page content, in every other stream, and in the raw
bytes"* is a description someone could go and repeat.

### `fn raw_residual_line`

Worded so it claims exactly what pdfcer knows and nothing more: the byte run
is there, in *this* kind of place; whether it is a real leftover copy or an
unrelated coincidence is not something pdfcer can decide. See
`crate::redact::proof`'s table for why this is disclosed rather than refused.


This sentence used to end at *"somewhere in the saved file"*, and the
operator's report of that day is what a warning of that shape produces:

> *"it always finds text that wasn't redacted, and it always … counts
> everything I selected as unredactable."*

He was right on the facts and the sentence gave him nothing to do about
them. The commonest cause by far — an embedded font program whose `name`
table happens to spell an ordinary English word — is one an operator can
dismiss in a second **if they are told that is where it is**, and cannot
evaluate at all if they are not. A warning nobody can act on is a warning
everybody learns to click past, which then costs the real one its force.

It still refuses to judge. It says where the bytes are, in the operator's
vocabulary, and then repeats that pdfcer cannot tell a coincidence from a
carrier. Naming the place is more information, not a verdict — the catalog's
rule 1 is *"never say removed without qualification when anything was left"*,
and nothing here says removed.

### `fn confirm_disabled`

# It names WHICH box, because *"tick the box"* is ambiguous here

Two checkboxes gate this button and they do not both appear. The
acknowledgement is always shown; the residual acknowledgement is shown only
when the engine reported content it could not prove was removed — which is
precisely the situation in which an operator is reading carefully and is
least able to afford a vague refusal.

Four states, three of them reachable: the pair is only ever consulted when
the button is off, so `(true, true)` cannot be seen here. It is answered
anyway rather than left to a `_` arm, because a sentence that cannot be
reached is better than a panic and better than a wrong one, and because the
day the gate grows a third term this arm is where the omission shows.


The gate grew a third term: [`overwrite_acknowledgement_checkbox`], asked
for only when the operator has chosen to replace the open file. The comment
above predicted where the omission would show and it showed there — the
`(true, true)` arm stopped being unreachable and started meaning *"both the
boxes I know about are ticked"*, which on a replace would have greyed the
button and said **"Ready."**

So the parameters are now three, and all three are stated as
**outstanding** rather than as *acknowledged*. That is not tidying. A box
that is not being asked for is neither ticked nor untickable, and reading
`residuals_acknowledged == false` as *"go and tick it"* when no such box is
on screen is exactly the vague refusal this function exists to prevent. The
caller — which is the only surface that knows which boxes it drew — answers
the question *"is this one still owed?"*, and the answer for a box that was
never drawn is *no*.

# The order the boxes are named in

Top to bottom as they are drawn, because the operator is being sent to look
at one: the overwrite acknowledgement sits directly under the destination
choice, the residual acknowledgement under that, and the permanence
acknowledgement immediately above the button.

### `fn suggested_suffix`

A suggestion, not a rule — the operator can type anything. It exists so the
default answer is never the file they opened, which on this operation is the
difference between a copy and the destruction of the only remaining source
of the content being removed. `crate::dialogs::ocr::suggested_suffix` and
`crate::text::files::save_copy_suffix` enforce the identical rule for the
two milder writes.

### `fn refusal_message`

Every variant of [`crate::redact::RedactApplyRefusal`] gets its own sentence
rather than one "redaction failed", for `crate::text::ocr`'s reason: the
engine refuses by name because the causes have different remedies, and
folding four named causes into one message throws that away at the last
step.

### `fn save_refused_message`

It is separate from [`refusal_message`] because the moment is different
and so is what the operator is holding. That one is read when he presses
*Review & apply* and nothing has been decided. This is read after he pressed
**Save** and expected a file, so it leads with the fact that no file was
written and ends with the one control that unblocks him — named, because a
refusal an operator cannot act on is a refusal he learns to ignore.

The `_` arm is not a shrug. Every other [`crate::redact::RedactApplyRefusal`]
reaching this path means the engine declined the removal itself — an
undecodable image, an encrypted document, a hybrid base — and those already
carry [`refusal_message`]'s own worded cause. Repeating the cause here in
different words is how two sentences about one event come to disagree; what
this adds is the part [`refusal_message`] cannot know, which is that the
operator was trying to **save**.

### `fn write_failed`

Distinct from [`refusal_message`] because the two happen at different
moments and mean different things to the operator: a refusal happens when
they press *Review & apply* and nothing has been decided yet, and this
happens after they have confirmed, named a destination and expect a file to
be there.

### `fn save_kept_pending_marks`

Fires in ADDITION to the save's own outcome, never instead of it: the save
genuinely succeeded, and the operator also needs to know what it did not do.
This is the sentence that stands between `file.save_copy` and a marked file
leaving the building.
