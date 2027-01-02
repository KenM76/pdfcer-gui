# `text::formfield` — pdfcer-gui-formdialogs's part

Source: `crates/pdfcer-gui-formdialogs/src/text/formfield.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/formfield.md`.

## Item notes

### `fn the_password_hover_does_not_imply_security`

A masked box reads as secure to anyone not told otherwise, and the value
really is plain text in the file. This is a false-claim guard, not a
style test.

### `fn no_string_here_claims_a_button_cannot_be_given_an_action`

It said pdfcer *"cannot yet give it something to do"*.
`set_button_action` shipped on 2026-08-30 and that sentence stayed on
screen for two days, because **nothing in this repository fails when a
capability lands**. The engine's own reply had warned in as many words:
*"if your surface tells the operator that pdfcer never authors an action,
it is now saying something untrue in the direction that matters."*

The replacement is `text::buttonaction`, which says what the button WILL
do. What is asserted here is the guard that would have caught the
staleness: **no string a push button's rows draw may claim a button
cannot be given an action.** A sentence that reintroduces the claim
fails here rather than shipping.

### `fn tooltip_note`

Not a warning and not conditional on the box being empty: it is a fact about
what a tooltip *does*, which is entirely invisible on screen. Rule 4's
surviving half asks for exactly this — report what cannot be seen, and do
not nag about it.

### `fn password_hover`

Salvaged in substance from the old shell's `form_field_password_tooltip`,
which exists because a masked box reads as "secure" to anyone not told
otherwise. It is not: the value is stored as plain text in the file, and
anybody with the file can read it. Getting this wrong is the difference
between a UI convention and a false security claim.

### `fn radio_group_note`

The single sentence that stops the most common form-authoring mistake:
placing three radio buttons with three different names and getting three
independent tick boxes that happen to be round.

### `fn sort_hover`

Worth a hover because the answer is surprising: the flag asks the *viewer*
to sort, so what the operator typed and what a reader sees can differ, and
pdfcer is not the one doing it.

### `fn required_hover`

Not in pdfcer. The flag is a request to whatever software submits the form,
and nothing stops a document being saved with the field empty — which is
worth saying, because "required" reads as a guarantee.

### `fn widget_rotation_stale`

Not a failure: the file is correct and carries the new angle. The baked
appearance could not be regenerated, so the box keeps drawing at its old
orientation until something regenerates it — and an operator watching a box
refuse to turn is owed the reason rather than a mystery.
