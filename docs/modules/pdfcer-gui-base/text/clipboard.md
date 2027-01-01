# `text::clipboard` — why the active mode refused a clipboard verb

The stance's answer, *this mode does not do that*. Nothing is wrong with the
operand, so it is not one of `pdfcer_gui_clipboard::text::clipboard`'s refusals,
which are about the operand. The remedy is the mode selector, and the sentence
says so.

It reaches the operator through `pdfcer_gui_decline`, whose mark means *nothing
happened*, never through `record_note`, which reports an edit.

[`ModeRefusal`] is in base, and not with the rest of the clipboard's wording,
because `declined::Declined` carries it. `text::ospaste::OsPasteRefusal` is here
for the same reason.

## Item notes

### `fn every_mode_refusal_names_a_mode_the_selector_actually_offers`

`ModeRefusal::line` returns `&'static str`, so *"Edit"* and *"Review"*
are written out rather than built from `crate::text::ribbon`. This is
what stops that being a quiet duplication: rename a mode and this fails
and names the sentence, instead of leaving the operator directed at a
control that no longer exists.

### `fn the_mode_refusals_are_distinct_sentences_and_the_gestures_reassure`

`DuplicateMarkup` says *"Nothing has been added"* rather than
*"removed"*, which is why it is asserted separately below rather than
folded into the cut loop: the doubt it answers is the opposite one — a
second comment landed somewhere I cannot see.

### `enum ModeRefusal`

# Why the operand is in the variant and not only the verb

Because the remedy differs by operand, and the remedy is the whole point of
saying anything. In **Review** a paste of a comment is permitted and a paste
of page content is not, so *"this mode cannot paste"* would be false half
the time and useless the other half. The six sentences below name the mode
that CAN do it, which is a fact only the operand determines.

# The mode names are literals here, and a test pins them

`line` returns `&'static str` because [`pdfcer_gui_decline`]'s own
`line` does, and threading a `String` through that enum for one family would
change nineteen arms. So *"Edit"* and *"Review"* are written out rather than
built from [`crate::text::ribbon::mode_edit`] — and
[`tests::every_mode_refusal_names_a_mode_the_selector_actually_offers`]
asserts they are the selector's own words, so a rename of a mode fails here
instead of leaving the operator directed at a control that no longer exists.

### `fn line`

Each one does three things, in this order, and the order is the design:
it names **what was on the clipboard or under the pointer**, so the
operator knows pdfcer understood the gesture; it states **the stance**
rather than an error, because nothing went wrong; and it names **the
mode that can do it**, because that is the operator's next move and it
is one control away.

The three cut sentences add *"Nothing has been removed"*. A cut that
is refused after the operator has watched a selection sit there is the
one case in this family where they might reasonably fear the document
changed, and rule 4 says the disclosure goes where the doubt is.
