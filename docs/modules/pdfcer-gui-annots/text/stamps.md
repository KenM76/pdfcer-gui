# `text::stamps` — pdfcer-gui-annots's part

Source: `crates/pdfcer-gui-annots/src/text/stamps.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/stamps.md`.

## Item notes

### `fn default_category_file_stem`

Reachable when a category is entirely punctuation — `***` — which
sanitises to nothing. The collection still writes; only its filename falls
back, and Acrobat reads the category from inside the file regardless.

### `fn reopened_note`

It exists to answer a question the window would otherwise raise and
leave: *"where did these names come from?"*. With names already in the
rows, an operator has no way to tell pdfcer's defaults from his own
previous work, and the difference decides whether he reads every row or
none of them.

Shown only in that case. A sentence saying "these are defaults" on every
ordinary document would be one more line nobody reads.

### `fn adjustments_heading`

Shown **only when there is something to say**. A permanently-present box
reading *"no adjustments"* trains an operator to stop reading the place
adjustments appear.

### `fn adjustments_intro`

Says *why there are two names* — the single most confusing thing about
this file format, and the reason every adjustment below exists. Acrobat's
own files carry it (`SBApproved=Approved`) and an operator who does not
know about the hidden half will read every sentence below as pdfcer having
mangled what he typed.

### `fn short_by`

⚠ **Should be unreachable.** The plan's name list and its page list are the
same filter over the same rows, so a shortfall means this shell built an
inconsistent pair — which is why the sentence blames pdfcer rather than the
document, and says the collection is short rather than implying it is fine.

### `fn gallery_category`

**The collection's own category name**, which is Acrobat's submenu heading
and the one word the operator already associates with those stamps. On this
machine that is `Signatures`, holding `Ken` and `Savy`; a label a picker
invented would be a second name for a thing that already has one.

Not prefixed with *"Custom"*, *"Your"* or *"Imported"*. Acrobat's stamp
menu shows the category alone, and a heading that explained the stamps'
provenance would be telling the operator something about his own files that
he is the author of.

### `fn gallery_category_unnamed`

[`crate::stamps::library`] falls back to the file stem, so this is reached
only when the stem is empty too — a file called `.pdf`. Rare, but the
alternative is a section with no heading at all, which reads as a rendering
fault rather than as a nameless file.

### `fn gallery_dynamic_note`

# Why this is a disclosure and not a warning

Adobe's dynamic stamps put their date and author text in AcroForm fields
that Acrobat's JavaScript recomputes at the moment of placement. pdfcer
imports the **artwork**, not the machinery, so the words that arrive are
the ones the stamp's author typed when they drew it. That is *correct as a
picture and wrong as a promise*, in the engine's own phrasing.

An operator stamping a drawing with something that says `08/14/2019` and
somebody else's name would be entitled to call that a defect — so it is
said **before** the placement, while the choice is still reversible by
picking a different stamp. R8b rule 4's *pre-commit affordance*: this is
the cursor, not a mark on content.

⚠ It does not tell him to stop. A dynamic stamp placed as a picture is
often exactly what he wants — a `SIGN HERE` arrow is a dynamic stamp with
nothing dynamic worth recomputing.

### `fn placed_distorted`

# What the numbers mean, and why the sentence is about SHAPE not size

§12.5.5's appearance algorithm maps the artwork's box onto the annotation's
`/Rect` with **independent** horizontal and vertical factors. So a stamp
dropped into a rectangle of a different aspect ratio is squashed or
stretched by definition — that is the standard's behaviour, not pdfcer's
shortcut, and Acrobat's own drag-placement lands in the same algorithm.

The absolute factors are therefore *not* the disclosure. An operator who
drags a signature to twice its drawn size has got what he asked for. What he
did not ask for is the ratio between them differing from 1, which is the
only thing that changes the artwork's SHAPE — and on a signature stamp, a
shape change is the difference between his signature and something that
merely resembles it.

⇒ So this reports one number: how much wider-than-tall, or taller-than-wide,
the placed artwork is compared with how it was drawn. And it names the fix,
which is a property of the gesture rather than of any control this shell
offers.

# R8b rule 4

Off-canvas, in words, on the status line. The stamp itself renders exactly
as it will render when the file is saved and reopened — stretched. There is
no dashed outline, no tint and no badge, because a screenshot of the editing
canvas must not differ from a screenshot of the saved document.

### `fn placed_dynamic`

**Deliberately repeated**, and the repetition is the point. The dialog
said it while the choice was still open; this says it about a mark now in
the document, which is a different claim to a reader of the status line and
a different claim to a driven check. An operator who accepted the dialog
without reading it gets one more chance before he saves.

### `fn placed_widgets_ignored`

Only said when the stamp was **not** already declared dynamic — the widgets
are how a dynamic stamp holds its recomputed text, so on that route this
sentence and [`placed_dynamic`] would be two descriptions of one fact and
the operator would be owed an explanation of why he was told twice.

A NON-dynamic stamp whose page carries widgets is a different situation and
nobody can say in advance what it is: somebody drew a form field into their
stamp artwork. It is worth one sentence naming the count.

### `fn placed_annotations_ignored`

An annotation is not page content — it lives beside it — so a stamp whose
author drew part of its look as a comment or a shape annotation arrives
incomplete, and nothing on the page would say why. The count is the whole
disclosure; pdfcer cannot know whether the missing marks mattered.
