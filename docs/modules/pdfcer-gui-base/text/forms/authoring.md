# `pdfcer-gui-base/text/forms/authoring`

## Item notes

### `fn a_property_change_names_what_was_touched_and_not_a_move`

Every border, caption, visibility and colour edit ended with *"The box
was moved."*, because the handler pushed that line unconditionally. The
claim asserted here rather than the wording: what the operator touched
must appear, and the word *moved* must not.

### `fn a_rename_and_a_delete_say_different_things_about_other_peoples_buttons`

They pin the *wording*, which is where both sentences could go wrong in
a way no reader would notice: that the two do not borrow each other\'s
alarm or reassurance, that both admit JavaScript was not handled, and
that the rename count is worded as *places* rather than *buttons*.

They do **not** prove the sentences are ever produced. That is
`crates/pdfcer-gui/tests/action_targets_are_disclosed.rs`, added the
same day: it drives `rename_field` and `delete_field` against
`fixtures/action-names-field.pdf` — hand-authored for this, because the
counters see only targets written as **fully-qualified name strings**
and `submit-button.pdf` names its target by object reference, which the
traversal is structurally (and correctly) blind to — and asserts the
counts are non-zero, the sentences follow from them, and a rename of a
field **nothing names** reports zero.

⇒ What is still uncovered is the **frame**: that the status bar draws
the line. `tools/ui-verify` is where that belongs.

This paragraph was corrected once already. It read *"the chain is not
driven"* for as long as it took to build the fixture, which is the right
thing for a limit to say while it is true and the wrong thing to leave
standing afterwards.
**A rename says pdfcer rewrote buttons the operator did not touch, and
a delete says it could not.**

Both counts shipped with the verbs and **neither was read for three days**.
`FieldRename::action_targets_retargeted` and
`FieldDeletion::action_targets_orphaned` land on `rename_field` and
`delete_field` — verbs this shell already called — so the capability was
present, reachable, and silent. The engine flagged both as rule-4
obligations in the reply that shipped them.

### `fn both_sentences_admit_that_javascript_was_not_handled`

⚠ A sentence claiming the rename was handled everywhere would be false on
exactly the documents most likely to carry scripts — a form with logic in
it. The operator cannot act on the detail; what they can act on is knowing
to look.

### `fn the_retarget_count_is_worded_as_places_not_buttons`

The engine states it at the field: one button naming a field three times
counts three, and one field named by three buttons also counts three —
*"pdfcer does not distinguish them"*. So the sentence says **places**, which
is true under either reading, and never **buttons**, which is true under
only one.

### `fn form_noun_choice`

"Drop-down list" rather than "choice field", which is the PDF spec's word
(`/Ch`) and means nothing to anyone who has not read it. The operator's
standing tie-breaker — *make it work the way other programs do* — applies to
vocabulary as much as to behaviour, and every program calls this a drop-down.

### `fn form_field_actions_retargeted`

# Why a rename owes a sentence at all

Renaming a field looks like a local act. It is not: `/ResetForm` and
`/SubmitForm` name their targets in `/Fields`, and `/Hide` names its in
`/T`, all as fully-qualified **name strings**. A rename that did nothing
else would leave every button naming the old name pointing at nothing — so
`rename_field` rewrites them.

**That repair is correct, invisible, and not what the operator pressed.**
Buttons elsewhere in the document now hold different bytes because of a
rename, and no view in this shell shows an action's target list. It is the
canonical rule-4 case: an inference the operator cannot see.

⚠ **The number is ACTIONS, not buttons, and the sentence must not imply
otherwise.** The engine says so at the field: one button naming a field
three times counts three, and one field named by three buttons also counts
three — *"pdfcer does not distinguish them"*. So this says *"places"*,
which is true under both readings, rather than *"buttons"*, which is true
under only one.

**JavaScript is not repaired and is not counted.** `R55` requires every
script carrier to round-trip byte-identical, so a form whose logic lives in
a script is not fixed by this — and a sentence claiming the rename was
handled everywhere would be false on exactly the documents most likely to
carry scripts. The clause is one short sentence because the operator cannot
act on the detail; what they can act on is knowing to check.

### `fn form_field_actions_orphaned`

# The asymmetry with a rename is the whole point

A rename can repair an action, because the field still exists under a new
name and that name is known. A **deletion** cannot: there is no name left to
point at. So the engine counts the broken references and repairs nothing,
and its own comment is blunt about what that leaves — *"each one is a button
that will do less than it says when pressed."*

⚠⚠ **This is the more serious of the two, and it is the one the operator
meets later, on somebody else's screen.** A form whose Reset button quietly
stopped resetting one field is not a form anybody notices until it matters,
and nothing in the saved file records that pdfcer knew.

⇒ So the sentence names a **consequence**, not a count of internals: the
buttons will do less than they say. A bare number would read as bookkeeping
about pdfcer rather than as a fact about the operator's document.

It does **not** offer to fix them, because pdfcer cannot — repairing would
mean deciding what a Reset button that named a deleted field should now
reset, and that is the operator's judgement rather than a default. Naming
the problem and stopping is the honest end of this.

### `fn field_widget_property_changed`

The line [`field_widget_moved`] was giving for every non-geometry edit,
and it said **"The box was moved."** A border style, a caption, a visibility
flag and — since O202 — a colour all reached it, because the caller pushed
that sentence unconditionally and `resized` is `false` for all of them. The
receipt named an act the operator had not performed.

`touched` is the control they actually pressed, carried from the panel for
the same reason a refusal carries it: after the fact nothing else can say
which one it was.

`regenerated` is added rather than assumed. A colour change rebuilds the
appearance stream and a visibility flag does not, and an operator who just
watched a check box redraw itself is owed the difference from one who did
not.
