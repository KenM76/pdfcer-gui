# `text::buttonaction` — pdfcer-gui-forms's part

Source: `crates/pdfcer-gui-forms/src/text/buttonaction.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/buttonaction.md`.

## Item notes

### `fn current_none`

# The four states, and why there are four

`EditSession::button_action` answers with `ButtonActionState`, and this
shell asked for **three** — `None`, `Known`, `Foreign`. `pdfcer-core` shipped
four and explained why, and the explanation is worth carrying because the
distinction is entirely about what a control may OFFER:

| state | what it means | what this row offers |
|---|---|---|
| `None` | no `/A` at all | "Nothing" — set one |
| `Known` | modelled; writable back unchanged | show it, change it |
| `Unmodelled` | pdfcer **authors** this subtype and did not decode this instance | name it, offer to **replace**, never claim to show it |
| `Foreign` | pdfcer recognises it and **will not author** it | name it, offer nothing |

`Unmodelled` and `Foreign` differ in exactly one thing — whether
replacing is offered — and that is the decision the operator is actually
being asked to make. A three-state enum would have forced a wrong answer in
one direction or the other: `Foreign("SubmitForm")` on a submit pdfcer writes
happily would grey a row that should have been live.

Today `GoTo` and `SubmitForm` answer `Unmodelled` — authored, not yet
decoded. That will widen, and widening is additive: a state that becomes
`Known` gains a value to show and loses nothing.

### `fn current_unmodelled`

The sentence must do two things at once and neither may be dropped: say the
button **does** something, and refuse to say what. Claiming to show it would
be the sneaky half of rule 4; claiming it does nothing would be worse.

### `fn current_foreign`

The variant the request argued for by name. `None` and `Known` could both be
synthesised by a shell that guessed; this one cannot, and it is what lets
the row say *"this button runs a script"* instead of silently offering to
replace one with "Nothing".

### `fn placed_with_action`

Names the action in the operator's words, not the `/S` subtype, and is
the off-canvas half of rule 4: the button on the page is drawn exactly as
the saved file will draw it, and what it now *does* is said here.

### `fn two_undo_entries`

`EditSession::coalesce_last` answers `false` when the undo stack was shorter
than the count asked for — every change is applied and only the **grouping**
failed. So the button exists and does what it was asked to do; the only
thing wrong is that taking it back needs two presses.

Worth a sentence rather than a shrug: an operator who presses Ctrl+Z once,
sees a button still sitting there, and is told nothing will conclude that
undo is broken — which is a far worse belief than the truth.

### `fn action_refused`

**Two commands, and the second one can fail on its own.** `pdfcer-core`
authors the button and sets the action as separate verbs, so a refusal on
the second leaves a correctly placed button with no behaviour. Silence there
would be the exact defect this whole feature exists to remove — a button
that looks right and does nothing — arriving by a different door.

The engine's own words are appended, because they name the specific
condition: a page past the end, a field that is not there, a target that is
a group.
