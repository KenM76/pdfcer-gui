# `text::status::diagnostics` — **the narrator's whole vocabulary**


## The seam is a consumer, not an alphabet

A catalog area in this crate is keyed by **the surface it serves**, and
every function here is read by exactly one: `pdfcer_gui_statusbar::notes`, whose
`findings` table pairs a renderer counter with one of these sentences and
whose `notes_line` joins the results. Nothing else in the shell calls any
of them, and the Render-diagnostics dialog reaches them only *through*
`findings`, deliberately — two tables would agree on the day they were
written and disagree the first time an eleventh counter was added to one.

⇒ So the split cost no call site a character: every name is re-exported
from [`super`], and `t::diagnostics_images_skipped` still resolves exactly
where it always did. That is the difference between a structural fix and a
churn commit, and it is the same argument [`super::selection`] carries.

## What a sentence in here has to do

**Name the consequence on the page, never the mechanism in pdfcer.** The
catalog's own worked example is [`diagnostics_fonts_skipped`], which says
*"text from 2 fonts not drawn"* rather than *"2 unsupported fonts"*: a
count of unsupported fonts is a fact about pdfcer, and missing text is a
fact about the picture in front of the operator. He can act on the second.

**Singular and plural are written out.** *"1 images not drawn"* is the sort
of thing an operator screenshots, and every entry here pays six lines to
avoid it.

**And it must not accuse the document.** These are things pdfcer had to
substitute or leave out; [`diagnostics_tooltip`] says so in as many words,
because the difference between *"pdfcer approximated something"* and
*"your document is damaged"* is the single most valuable thing this
surface can teach.

## Item notes

### `fn diagnostics_toggle`

**Closed is the default, and the caption is still shown.** `DEFECTS.md`
records the old shell opening with a substitute-glyph census: *"The first
thing a user reads is the app talking about itself. Excellent
information, wrong prominence."* The fix is prominence, not deletion — so
the report is one click away and named, rather than hidden behind a bare
triangle nobody would think to press.

"Render notes" rather than "Diagnostics": the operator's question is
*"did pdfcer draw my page faithfully?"*, and "diagnostics" is the word an
application uses about itself.

**The triangles are `⏵` (U+23F5) and `⏷` (U+23F7), and the choice was
forced by measurement rather than taste.** The obvious glyphs for a
disclosure — `▸` U+25B8 and `▾` U+25BE — are **absent from egui's
bundled font set** (Ubuntu-Light + NotoEmoji + emoji-icon-font), as are
`▶`/`◀`. They were in this file first and
[`pdfcer_gui_statusbar::tests::every_glyph_the_status_bar_draws_has_a_glyph`]
caught them: on screen they would have been tofu boxes, which on a
disclosure means an operator cannot tell open from closed.

`⏵` is therefore also [`next_page`]'s glyph, which is a real (small)
collision and is accepted rather than worked around: the two controls sit
at **opposite ends** of the bar, this one always carries the word "Render
notes" beside it, and this one alternates while the page arrows never do.
Substituting a non-triangle here — `›`, `»` — would trade a resolvable
ambiguity for a control that no longer looks like a disclosure at all.

### `fn diagnostics_clean`

Stated positively rather than left blank. An empty disclosure is
indistinguishable from a disclosure that failed to fill itself, and the
operator who opened it wanted an answer either way.

### `fn diagnostics_join`

The separator lives here rather than at the call site because it is
operator-visible punctuation, and because putting it in the widget would
be the first crack in "every string a human can read is defined here".

`·` (U+00B7) rather than a comma: the parts are independent facts, not a
list in a sentence, and a middle dot survives being read at a glance in a
small weak font better than a comma does.
