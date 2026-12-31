# `text::arrange` — pdfcer-gui-formdialogs's part

Source: `crates/pdfcer-gui-formdialogs/src/text/arrange.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/arrange.md`.

## Item notes

### `fn no_sentence_speaks_in_the_file_formats_vocabulary`

The rule the header sets, asserted rather than trusted. The probe list is
the vocabulary of the file format, which is what leaks: every one of
these words is in the doc comments above — correctly, because those are
for a reader of the code — and the test is what keeps the two registers
apart.

### `fn the_counted_sentences_agree_in_number`

One of each pair is a singular written out and the other a plural built
from a format string; a build that used the plural for one would read
*"1 annotations"*, which is the sort of thing an operator screenshots.

### `fn tab_order_changed`

The exact inverse of
[`crate::text::forms::reorder_moved_non_widgets`], and writing both down is
the point.

`/Annots` order is two things at once: **paint order** for every annotation,
and the **tab sequence** for the form fields among them. So the surprise runs
in whichever direction the operator was not looking:

| the operator did | the engine reports | the surprise |
|---|---|---|
| dragged a **tab order** | `non_widgets_moved` | the drawing order changed |
| pressed **Bring to front** | `moved - non_widgets_moved` | the tab order changed |

The second number is not a field of `AnnotsReorder`; it is that subtraction,
and it is computed at the one call site rather than added to the engine's
type, because it is a fact about *this* caller's intent rather than about the
reorder.

Only said when the count is non-zero, which on a page with no form fields
is every time. A drawing sheet gets no sentence about tab order.

### `fn copied_shared_list`

`AnnotsReorder::array_copied`. Nothing is wrong and nothing was lost — the
copy is what stops the *other* page's drawing order changing behind its back
— but it is a structural change to the file nobody asked for, and rule 4's
surviving half is that a consequence the operator cannot see still owes a
report.

Deliberately not [`crate::text::forms::reorder_copied_shared_array`]'s
wording re-used. That one is written for somebody who was arranging a tab
order; this one is written for somebody who was arranging marks, and the
noun it has to use is different. Two sentences about one engine flag, in two
vocabularies, is the case this file's header admits.

### `fn trap_net_stays_last`

ISO 32000-1 §12.5.6.21, restated §14.11.6.2 with the reason: the trap
network prints after everything else, so it is the last entry of `/Annots`
and no permutation may move it. `EditSession::reorder_annotations` refuses
`TrapNetMustStayLast` for a list that tries; this shell never builds such a
list, and holds the entry last itself.

So *Bring to front* on such a page puts the mark in front of everything the
operator can see, and behind one thing they cannot. That is a true statement
about where their mark now is, and saying nothing would leave a Bring to
front that visibly worked and technically did not.

Says **"prepress"**, because that is the word a drawing office uses for
the thing a trap network is part of, and the sentence has to explain why an
invisible annotation outranks the operator's own.
