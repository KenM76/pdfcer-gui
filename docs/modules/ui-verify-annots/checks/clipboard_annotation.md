# `ui-verify/checks/clipboard_annotation`

`copying_a_sticky_note_carries_the_whole_comment` — **the annotation
clipboard, driven end to end.**


Said here, in its own header, rather than left for an absent result to
imply. The session that wrote it was told the operator might be at his
keyboard, and this harness drives the real cursor and the real keyboard and
takes the whole desktop while it does. **No line below has been observed
against a running binary**, and nothing in the report that ships with it
claims otherwise. It is registered so the next sweep picks it up.

That is the honest state and it is worth naming what it costs: every
failure message here is a *prediction* of what a wrong build would print,
and this project has three recorded cases of an articulate, plausible
failure message being about nothing at all. Treat the first run as
calibration, not as a verdict.

## What this is for


The repair routes the copy through `EditSession::copy_selection`, which
carries an annotation pdfcer does **not** model as its own dictionary plus
the object closure it reaches — including its baked `/AP`.

## Why this cannot be a unit test

The unit tests in `objectclip::clipboard::tests` already assert the clip's
contents and the round trip through `ObjectClip::to_bytes`. What they cannot
reach is the **chord**, and the chord is where this family's defects have
actually lived:


The second row is the one this check exists for. `RESUME.md` records the
form-field copy shipping **without** the marker, one function away from the
comment explaining why it was needed, and the symptom was `Ctrl+V` working
or not depending on what the operator had last copied in another program.
The annotation copy is a new copy site and inherits exactly that hazard.

## It pins its own fixture and IGNORES `--pdf`

Same posture as `ocr` and as `three_clicks_round_a_hole_measure_the_hole`,
and for a stronger reason than either: this check's subject is *"a
`/Text` annotation, which pdfcer does not model, copies whole"*, and on a
document whose only annotations are squares and clouds **the defect cannot
occur** — every one of those took the shell's spec route (deleted 2026-09-08
once the engine's own carrier matched it), which worked before this
change and works after it. An arbitrary drawing would make this check unable
to fail, which is this suite's own stated worst outcome.

`fixtures/annots-with-everything.pdf` is built by
`tools/gen-annots-with-everything-fixture.py`, whose header argues for every
key on every annotation in it. The two facts this check depends on:

* `/Annots` position **1** is a `/Text` sticky note at `/Rect [360 660 380
  680]`, carrying `/CA 0.4`, `/T`, `/M`, `/Contents` and an `/AP`;
* `/Annots` position **0** is a `/Square`, which is what a *wrong* build
  would copy if the click missed — and it would look like a pass, which is
  why the copy's own trace line is read for `annots=` rather than for mere
  presence.

## What it does NOT assert, said rather than implied

**The pixels.** A pasted sticky note is a 20 × 20 pt icon; at fit-page zoom
on a 595 × 842 pt sheet that is a handful of screen pixels, below the noise
floor of a window capture. What is asserted instead is the engine's own
count of what it planted — `paste-objects-applied … annots=1` — which is a
number a wrong build gets wrong and a capture cannot resolve.

**That the author, date, note text and opacity survived.** They do, on this
route, because the raw carrier copies the dictionary — and that is asserted
key by key in `objectclip::clipboard::tests`, where the dictionary is readable.
From out here the trace carries no dictionary and inventing an oracle for
one would be a proxy.

# In brief

The failure it guards (O18) is not in any function's return value: it is
in WHICH OF TWO HANDLERS reaches the OS last. A trace cannot see that either — `text-copy source=selection` can be
emitted truthfully by a frame whose clipboard is then overwritten.
**The annotation clipboard** — a sticky note, a stamp, a text box, a
link or a file attachment carried to another drawing with its baked
appearance intact. ⬜ **NOT RUN**; its module header says so in its own
words rather than leaving an absent result to imply it.

## Item notes

### `const MODE`

**Review, not Edit**, and the choice is an assertion in itself. A comment
is markup, so pasting one needs `author_markup` — which Review grants —
rather than `edit_content`, which only Edit does. A build that demanded the
content capability for an annotation clip would leave the mode whose entire
purpose is marking up somebody else's drawing unable to paste a comment,
and driving in Edit would never notice.

### `const NOTE_POINT`

Hard-coded rather than taken from `--doc-point`, which this check ignores
along with `--pdf`: the point and the fixture are one fact, and a suite-wide
coordinate aimed at a different document would put the click on blank paper
and report a defect about the hit test.

### `const ANNOT_SELECT`

**The annotation selection's own line**, and the only one that reports one:
`canvas-selection` is silent for an annotation. See the precondition in
[`drive`] for the incident that put it here.
