# `text::forms` — every string the Forms panel shows

One area of the catalog described in [`crate::text`]'s header, covering
[`crate::panels::forms`] — the panel that lists an `/AcroForm`'s fields
and lets an operator **fill** them.

It sits beside [`crate::text::panels`] rather than inside it, which is a
deliberate placement rather than an oversight: the Forms panel is not one
of the six report panels that module covers, it is the first panel in this
build that **changes the document**, and its copy is dominated by
*disclosures* and *refusals* rather than by field labels. Keeping it in its
own file means the reviewer of a disclosure sentence is reading a file that
contains nothing but disclosure sentences.

## Almost every sentence here is salvaged verbatim

Carried across from the old shell's `ui_text.rs` **with its doc comments**,
because the doc comment is usually the record of a defect the wording was
changed to fix. ⚠ **Fresh words re-derive a decision already paid for and
have none of the evidence that bought it**, and this area carries more such
decisions per line than any other:

- [`forms_no_acroform`] does not say "no fields found". It says a page can
  *look* like a form without carrying one, because otherwise "no fields"
  reads as pdfcer failing to find something that is plainly on the page.
- [`form_field_password_tooltip`] exists because a masked box reads as
  "secure" to anyone not told otherwise, and the value really is stored as
  plain text in the file.
- [`forms_data_export_carries_rich_text`]'s counterpart in the old catalog
  carries a `` recording that the sentence outlived the behaviour it
  described by one commit. That string is **not** salvaged here (this build
  has no export), and the lesson is: a disclosure that has gone stale is a
  false statement the operator has no way to check.

## The three sentences that are NEW, and why each had to be

| Function | Replaces | Why |
|---|---|---|
| [`forms_xfa_note`] | the old shell's post-fill `fill_xfa_may_disagree` | The old note appeared *after* a value was typed. Whether the document carries an XFA packet is a property of the FILE, knowable before the operator touches anything, so it is said up front. |
| [`form_field_no_on_state_note`] | the old shell's post-toggle `form_field_no_appearance_for_state` | The old one was computed from a predicate that could never be true (see [`crate::panels::forms::rows`]' header, "The salvaged appearance check could not fire"). This one asks a question the model can actually answer. |
| [`forms_no_fillable_fields`] | — | This build derives the "N you can fill here" count from what the panel actually offers, and the count can legitimately be zero on a form full of fields. A silent zero looks like a bug. |

## Conventions, restated from [`crate::text`] because they bind here

- **Sentence case, no trailing period on labels; full sentences with
  punctuation for prose.**
- **Name the thing and what the operator can do about it.**
- **Never state a capability the build does not have.** This build fills;
  it does not create, delete or rename a field, and no string here implies
  otherwise.
- **A warning glyph is never the only cue.** Every `⚠` sentence reads
  correctly with the glyph stripped, because a glyph is a colour-class cue
  and `RIBBON_IA.md` R84 forbids carrying state in one.

## Item notes

### `fn forms_need_appearances_note`

The real trap this closes: a value pdfcer writes is correct in the file, but
a viewer that honours `/NeedAppearances` draws it from the value while one
that does not draws the stale baked appearance — so the same document shows
two different things depending on who opens it.

### `fn recompute_apply_tooltip`

# It says "one undo step per field", and the old catalog said "one undo
step"

The old wording was inherited from a control that writes one command, and
it is wrong here. `pdfcer-core` has no batch-recompute verb — part 3 of the
core API is explicit that *"applying a plan is a loop the shell writes
itself"* — so the shell calls `EditSession::fill_text_field` once per
planned change and each of those is its own undo entry. An operator told
"one undo step" would press Ctrl+Z once, see one field revert, and
reasonably conclude undo is broken.

Stated rather than fixed, because the fix is core's: a single
`apply_recompute` verb would make one command out of the loop. Until then
the honest sentence is the one that matches what happens.

### `fn forms_fill_autosize_note`

A `/DA` of `0 Tf` means auto-size (§12.7.3.3): the field declines to state a
size and leaves the writer to pick one that fits. pdfcer picks one, and the
number it picked is what lands in the file — so **nothing in the saved
document says the number was pdfcer's rather than the author's**, and no
amount of re-reading the field afterwards can recover the distinction. That
is precisely the shape of thing rule 4 exists for: an inference, made on the
operator's behalf, invisible in the result.

It matters because another writer, filling the same field, will choose its
own number — so a form filled here and a form filled elsewhere can legibly
differ, and the operator is entitled to know why before they compare the
two.

The field is named because the disclosure is read somewhere other than
where the value was typed — in a panel, possibly beside forty other rows,
possibly after a fill made by clicking the page.

### `fn forms_fill_autosize_overflow_note`

# Why this is a separate sentence and not a suffix

`AutoFitBound::Floor` is the one outcome where pdfcer's answer is not an
answer. The engine says so at the branch that returns it — *"the one case
where the returned size does NOT fit the constraint that produced it"* —
and stops shrinking at a legibility floor rather than rendering something
unreadable.

⚠⚠ **A point size cannot carry that.** *"pdfcer chose 6.0 pt"* reads as a
decision whether it fitted or not, which is why this note exists beside
[`forms_fill_autosize_note`] rather than inside it. `OPERATOR_REQUESTS.md`
**O86** promises the operator that *"pdfcer now tells you which way it
decided … the box is too small for this text, which will overflow"* — and
**a promise the engine and the CLI keep is not kept by this shell until
this shell says the words.**

It names the **remedy**, because there is one and it is the operator's:
make the box bigger, or put less in it. A disclosure with an available
remedy that withholds it is a complaint.

### `fn forms_fill_autosize_width_note`

Worth its own sentence rather than folding into
[`forms_fill_autosize_note`], because the two point at **different edits**.
A height-bound field gets bigger text by being made taller; a width-bound
one does not — it was already going to be taller and got shrunk sideways,
so making it taller changes nothing and the operator would try that first.

⚠ It still carries the *"another program may choose differently"* clause,
because that is true of every auto-sized field regardless of which bound
won, and it is the half that matters when the sheet is opened in Acrobat.

### `fn forms_fill_unencodable_note`

The field's font is a Base-14 Latin face and `pdfcer-core` encodes into
`WinAnsi`; a character with no code there is written as `?`. The saved value
**is** the substituted one, so re-reading the field tells the operator what
pdfcer wrote and never that it wrote something other than what they typed.

This is the more serious of the two fill disclosures and is worded as such:
an auto-size is a difference of appearance, this is a difference of
*content*. The count is given rather than the characters, because listing
them would mean echoing the operator's own typing back into a surface that
may be screenshotted, and because the count is what tells them whether it
was a stray character or the whole name.

### `fn widget_siblings_unmoved`

The engine's own words for why this is owed: *"A field with widgets on
pages 1, 2 and 3 looks like one thing to an operator who asked to move 'the
signature box'. Moving one and silently leaving two behind is the kind of
partial result that reads as a bug later."*

It says the move was **correct**, not that something went wrong. The
boxes are separate placements of one value and moving one is exactly what
the operator dragged — so the sentence's job is to stop them hunting for a
fault, not to apologise for one.
