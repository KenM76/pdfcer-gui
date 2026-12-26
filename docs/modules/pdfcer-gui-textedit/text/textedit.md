# `text::textedit` — textedit's share of the wording

Source: `crates/pdfcer-gui-textedit/src/text/textedit.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/textedit.md`.

## Item notes

### `fn shares_the_line_note`

Until 2026-08-19 this sentence's ancestor was a *refusal*: a click whose
visual line was made of more than one show operator placed no caret at all,
and the sentence told the operator to *"click directly on the word you want
to change"* — advice that could not work, because the refusal was about the
**line**, not about where on it they clicked.

On a SolidWorks sheet — one show operator per table cell, one per title-block
field — that refused nearly every click. The operator reported the feature as
not working twice, weeks apart, and **he was right both times**.

The refusal is gone and **the disclosure is the half that was always
useful**. It says the same true thing in the same operator's terms — *a run
is not a thing anyone can see on a page; what they can see is that the line
is made of separate pieces* — and then says what pdfcer is going to do about
it instead of stopping.

Shown when the caret **lands**, not when the edit commits: rule 4's
*"announced before it is picked, not after"*, applied to a layout
consequence rather than to a geometric inference. The commit-time half is
[`pinned_tail_disclosure`], which says the same fact in the past tense.

### `fn pinned_tail_disclosure`

Two sentences and no more, because it shares the status row with everything
else and R128 forbids that row growing. The first says what happened; the
second says what to watch for.

### `fn reflow_unchanged`

A correct outcome that reads as a failure without a sentence: the
paragraph already fitted its box, so re-wrapping it changed nothing visible.
Silence here is indistinguishable from a command that did not work, which is
the shape this project keeps finding.

### `fn point_text_became_a_block`

# Rule 4: an inference the operator cannot see owes an off-canvas report

A click has no extent, so a point text has no width to wrap against — which
is why dragging a box was the multi-line gesture in the first place. Once
Enter inserts a line break at a clicked caret, the commit needs a box
anyway, and this shell derives one: from the click across to the right edge
of the sheet, and down to the bottom.

That width is **not invented** — it is the page's own crop box, which is a
fact about the operator's document rather than a number this shell chose —
but it is still an inference, and the operator cannot see a rectangle that
is not drawn. What they *can* see is the consequence: a line long enough
will wrap at the sheet edge rather than running off it.

It is shown once, at the commit, and not while typing: the draft is still
a draft until then, and a sentence about how something will be placed is
noise until it has been placed.
