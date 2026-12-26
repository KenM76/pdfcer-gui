# `text::anomalies` — docprops's share of the wording

Source: `crates/pdfcer-gui-docprops/src/text/anomalies.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/anomalies.md`.

## Item notes

### `fn reread_first_button`

# The third of the operator's three obligations

> *"...and if the user can intervene in a decision that should always be an
> option along with them not having to intervene."*


# Why it names the VALUE and not the policy

The engine's term is `DuplicateKeyPolicy::KeepFirst`, and *"keep first"* is
meaningless to an operator looking at a titleblock. The rows above have just
said *"pdfcer kept /UseOutlines and left /UseOC"*, so the button says the
thing that follows from those rows: take the one it left. The word *"first"*
appears because the rows are ordered and the operator can see which is which.

⚠ **Whole file, not this row.** `LoadOptions::with_duplicate_keys` sets one
policy for the entire load — there is no per-key form — so the label must not
promise one. *"every"* is doing that work and is not decoration.

### `fn reread_last_button`

**R9, and the reason there are two strings rather than one greyed
control.** A re-read is not a toggle whose off state is unavailable: after
re-reading, the *other* choice is exactly as available as this one was, so
the honest control is one button whose label names whichever reading the
operator does not currently have. A disabled *"use the first value"* button
on a document already read that way would be a placeholder describing a
state the operator is standing in.

It says *usual* rather than *default*, and *last* rather than *KeepLast*,
for [`reread_first_button`]'s reason: the operator is choosing between two
values they can see, not between two settings.

### `fn reread_tooltip`

# It states the cost, because the button cannot show it

Pressing this closes the document and parses the bytes on disk again. The
tab does not go away, the path does not change and the pages look identical
— and every edit made since the file was opened is gone, because the
intervention is a re-load rather than a patch. That is the single most
surprising fact about this control and it is the first clause here.

⚠ It is not the whole guard. `crate::app::actions::document`'s
`apply_reread_with_duplicate_keys` asks about unsaved edits before anything
is discarded, exactly as a close does. A tooltip is a warning; the prompt is
the protection, and an operator who never hovers still keeps their work.
