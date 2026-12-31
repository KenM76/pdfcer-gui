# `text::formfield` — every string the form-field placement dialog shows

One area of the catalog described in [`crate::text`]'s header, covering
[`pdfcer_gui_formdialogs::dialogs::formfield`] — the pop-up that collects a control's details
after it has been placed on the page.

It sits beside [`crate::text::forms`] rather than inside it because the two
answer opposite questions. That file is about **filling** a form somebody
else authored, and its copy is dominated by disclosures about what a document
does or does not support. This one is about **authoring**, and its copy is
dominated by labels for choices the operator is making right now.

## The vocabulary rule this file follows

Every label here is the word the operator's other programs use, not the word
the PDF specification uses. The standing tie-breaker — *make it work the way
other programs do* — applies to vocabulary as much as to behaviour, and the
spec's names for these things are unusually bad for a UI:

| spec | here | why |
|---|---|---|
| choice field (`/Ch`) | drop-down list | nobody outside the spec says "choice field" |
| `/TU` | tooltip | "alternate field name" describes the mechanism |
| `/AS` on state | value when ticked | "on state" is a name in a dictionary |
| comb | equal cells | the word means nothing; the picture is obvious |

## What is deliberately NOT here

The field-name stems (`Text`, `Check Box`, `Group`, …) that auto-generated
names are built from. Those are `/T` strings written into the file and keyed
on by form-filling scripts and FDF imports; translating them would rename
every field for an operator running a different language, invisibly, until an
import failed. They are literals on `FormFieldKind::name_prefix`.

## Item notes

### `fn only_the_radio_asks_for_a_group_name`

The wording that prevents the most common form-authoring mistake. Tested
rather than left to review because "Name" is the obvious label, it is
correct for four of the five kinds, and unifying them would look like a
tidy-up rather than a regression.

### `fn name_label`

It reads differently for a radio button, and that is the most important
wording decision in this file. For every other kind the name identifies
**this control**; for a radio it identifies **the group**, and two radios
sharing it is what makes them exclusive. An operator who reads the same
label on both will place three radios that are all separately tickable and
wonder why.

### `fn background_remove_entry`

Worded as what the box will look like rather than as undoing a choice,
because before placement there is no file yet for a key to be removed from
— what the operator is picking is how the box will arrive.

### `fn border_colour_note`

Black, not *nothing*. `WidgetChrome::stroke` resolves an unstated `/BC`
AND an empty one to the same black, so the honest sentence is that the
outline will be drawn — and the way to have none is a border width of 0,
which is the control directly above this one. Because those two states are
indistinguishable before placement, one sentence covers both rather than
two that would have to claim a difference the engine does not make.
