# `text::compact` — optimize's share of the wording

Source: `crates/pdfcer-gui-optimize/src/text/compact.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/compact.md`.

## Item notes

### `fn size_change`

A **measurement of this document**, taken by writing it — not an
estimate. The window computes the compacted bytes before it opens, because a
prediction that turned out wrong on the operator's own file would be worse
than saying nothing: they would have accepted the losses below for a saving
that did not arrive.

The **no-saving** case is a real outcome and gets its own sentence. A file
that has never been edited, or one whose deletions were all in the current
revision anyway, has nothing to reclaim — and *"this will save 0 KB"* reads
as a failure when it is an accurate answer about a tidy file.

### `fn revisions_line`

Said to everybody, because everybody loses it and almost nobody knows it
was there. An incremental save leaves the file's earlier state recoverable
from inside the file itself; a rewrite is the moment that stops being true,
and it is the only moment at which saying so is any use.

### `fn fonts_tooltip`, `fn resubset`

The tooltip names the one cost a glyph-zeroing cut carries: the pages draw the
same, but a character the document never drew has no outline left, so text
added later in another program may draw blank. `resubset` keeps the engine's
refusal and unmerged reasons verbatim after the font's name: they are already
sentences about the file ("the font is in the form's default resources, so a
field can type with it"), and rewording them would lose the specific cause.

A cut that wrote the character list PDF/A-1 asks for (`ResubsetTarget::listed`
non-empty) says so after the font's counts, because it is a byte the operator's
conformance checker will look for.

### `fn content_toggle`, `fn content_tooltip`, `fn content`, `fn content_left_because`

`content` sums every `ContentChange` into one sentence: a per-stream list would
run to hundreds of lines on a CAD drawing and say nothing more. Sizes are the
decoded streams', before compression, because that is what tidying changes;
the size line above Save already quotes the compressed file.
`content_left_because` rewords `ContentSkip::Mismatch` to say the stream was
kept as stored, since the engine's own text names the check, not the outcome.
When any stream was rounded the sentence adds the count rounded and the
farthest move, the largest `max_displacement` across streams, because the
operator chose a bound and wants to see it held.

### `fn round_label`, `fn round_tooltip`, `fn round_needs_content`, `fn round_choice`, `fn unrounded`

`round_choice` names a list entry: "Off" for `None`, otherwise the bound in
points with trailing zeros trimmed. `unrounded` groups streams the engine left
unrounded by reason, one line per reason with its count; an `Unrounded`
variant this build does not know falls back to the engine's `Display`, since
the enum is non-exhaustive.
