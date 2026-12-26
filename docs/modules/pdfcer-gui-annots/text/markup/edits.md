# `text::markup::edits` — pdfcer-gui-annots's part

Source: `crates/pdfcer-gui-annots/src/text/markup/edits.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/markup/edits.md`.

## Item notes

### `fn the_two_tenses_name_the_same_four_consequences`

Pinned by counting: for one set of counts each function names every
consequence the other names. What is deliberately NOT asserted is that
the strings are equal or mechanically derived — they are not, because
*"1 reply is left"* and *"1 reply will be left"* are different English —
and a test that demanded a shared template would forbid the difference
that makes both of them readable.

### `fn neither_tense_promises_redaction`

Deleting an annotation takes an entry out of `/Annots`; it does not touch
page content, and an incremental save leaves the previous revision in the
file. `docs/core-api/03-capabilities.md` §3.4 — *"delete is not
redaction"* — and a preview that promised removal would be the exact
wording `crate::text::redact`'s header forbids, stated one gesture
earlier than the disclosure that already observes the rule.

### `fn deleted_collateral`

# Why a deletion needs to say anything at all

Because the operator named **one** annotation and the engine may legitimately
remove or alter more. `AnnotationDeletion` reports three such cases and each
is a fact about the file rather than about pdfcer:

* a `/Popup` companion goes with its parent — §12.5.6.14 is a `shall`, a
  pop-up *"shall not appear alone but is associated with a markup
  annotation"*, so leaving it would be a clause violation. The spec
  requiring it is a reason, **not a licence to stay quiet**;
* replies hanging off it as `/IRT` targets are **orphaned**, not deleted —
  the thread survives and its root does not;
* group members are **promoted** when the group's primary goes.

Rule 4, in its second clause: pdfcer did something the operator did not ask
for, so pdfcer says so, off-canvas, in words.

# What this deliberately does NOT say

**That the content is gone from the file.** It is not: deleting an
annotation removes an entry from `/Annots` and does not touch page content,
and the previous revision is still in the file after an incremental save.
`docs/core-api/03-capabilities.md` §3.4 states the rule this observes —
*"delete is not redaction"* — and the redaction surface is where that
distinction is made loudly. Saying "removed" here would be the exact wording
`crate::text::redact`'s header forbids.

Returns `None` when nothing but the named annotation was affected, which is
the ordinary case: a disclosure that fires on every delete is one nobody
reads by the third time.

### `fn stroke_width_unchanged`

The engine asks for this sentence by name — *"an operator who scaled a
square 3× and expected a heavier border needs telling it stayed"* — and it is
Rule 4's surviving half in its purest form: the shape grew around the border
and **nothing on the canvas says the border did not grow with it**.

It states the default as a **choice**, not as a limitation, because it is
one: on a CAD drawing a line weight is a drafting standard rather than
decoration, which is this project's own argument and the one the engine
promoted into the rule that decides every future case — *is the property a
length in the space being transformed?* An inset is; a line weight is not.

### `fn appearance_distorted`

Not a defect and not pdfcer's choice — an arithmetic limit. **Neither PDF
nor SVG has a per-axis stroke width**: both are scalars, so a stroke drawn
through a matrix applied *after* stroking cannot keep an even thickness under
a non-uniform scale. A drawing program closed the identical report **Invalid** and
silently produces the distorted stroke.

pdfcer says so instead, which is the whole difference. The operator can see
the result — a border thicker on one axis — and cannot see *why*, so the
sentence names the cause and the remedy: drag a corner with Shift held, or
accept it.

### `fn note_replaced`

Rule 4's surviving half, and `pdfcer-core` commissioned this sentence
itself: *"those words are gone from the document and nothing on the page
shows that they were ever there"*. A shape does not change when its note
does. A sticky's words live in a pop-up window this shell does not draw. So
on every subtype an operator can comment on, overwriting a note is an edit
with **no visible consequence at all** — which is precisely the class this
project's disclosure rule exists for.

It carries **the text, not a count**, because the engine chose to return
the text and said why: a count lets a shell *mention* the loss, and the text
lets it *offer the words back*. They are on the status line for as long as
the edit epoch holds, so an operator who overwrote the wrong comment can
read what was there and retype it — `Ctrl+Z` restores it outright, and this
is the surface that tells them there is something to undo.

`None` when the annotation had no note, which is the ordinary case for
every shape this shell draws: a disclosure that fires on every save is one
nobody reads by the third time. Same rule as [`deleted_collateral`].

# The truncation, and why it is not a formatting decision

A `/Contents` may legitimately be a paragraph. The status line is one
bounded row that elides rather than wraps (`DEFECTS.md` R128), so a long
previous note would be cut by the *layout* with no indication that it had
been. Cutting it here, with an ellipsis and a stated character count, is the
difference between an operator seeing all of a short note and believing they
have seen all of a long one.

### `fn note_removed`

The same argument as [`note_replaced`] at its strongest — a removal leaves
the markup on the page looking exactly as it did — so this fires even for a
short note and never returns `None` for a note that had words.

It says the markup itself stayed, because that is the thing an operator
pressing a button labelled *Remove note* most reasonably fears they have
just done, and the canvas cannot answer it: a shape with a note and the same
shape without one are the same picture.
