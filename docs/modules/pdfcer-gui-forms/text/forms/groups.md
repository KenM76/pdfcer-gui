# `text::forms::groups` — pdfcer-gui-forms's part

Source: `crates/pdfcer-gui-forms/src/text/forms/groups.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/forms/groups.md`.

## Item notes

### `fn is_certification`

A helper rather than a second match arm, because the certification refusal
is not one variant. `check_certification` reports the document as certified
by name, and which variant carries that has changed once already on the
engine's side; matching on the *family* through the error's own rendering
keeps this sentence correct across that. The rendering is never shown to the
operator — see [`crate::text::status::save_copy_failed`] for why a `Display`
impl's prose is not operator copy — it is only asked a yes/no question here.

### `const MAX_LISTED_NAMES`

A cap rather than a scroll area, because this block sits *inside* the
Forms panel's own layout and above the fill list. An uncapped list on a
form with two hundred fields under one node would push every control below
it out of a container that does not scroll — the defect
`crate::panels::forms::tab_order` records at length and caps its own list
against.

Eight rather than three: the number has to be large enough that the common
case (a two- or three-field group, which is what `pdfcer`'s own dotted-path
authoring produces) is listed **completely**, because a truncated list of
three is a worse disclosure than an honest count.

### `fn field_groups_heading`

"Field groups", not "Field hierarchy" or "Field tree": the operator's word
for a name that other names hang under is *group*, and the section's own
explainer defines it in the next line rather than relying on the heading to.

### `fn field_groups_explainer`

Two clauses, and the second is the load-bearing one. The first defines
the noun; the second says the deletion **cascades**, which is the whole
reason this section carries a preview rather than a plain button. An
operator who reads "delete group" and expects one row to disappear has been
told, by the control's own name, something false.

It also says the groups are **not drawn**, because the panel is beside a
canvas and everything else in the shell that can be deleted is visible on
it. Without that clause an operator looks at the page for the thing they are
about to remove, does not find it, and concludes the list is stale.

### `fn field_groups_refusal`

# R83, and why this returns a sentence rather than a `bool`

`EditSession::deletion_refusal` is a *pure query* that answers **before**
anything is drawn, so this surface knows the answer while it still has the
choice of what to render. R9 then decides what to do with it: a capability
that is **permanently** refused for this document renders **nothing** — no
greyed button, no disabled row — and says why in prose.

A greyed button would be wrong twice over. It would imply the state is
temporary and could be argued out of, which a certification signature
cannot; and R9 requires a greyed control to explain itself on hover, which
means the sentence has to exist anyway and is then hidden behind a gesture
the operator has no reason to make.

# Three arms, because `deletion_refusal` really can answer three ways

The shell's existing structural-refusal string names *certification* and
nothing else, which is correct for the case it was written for and silently
wrong for an encrypted document — a real shape, and the first of the two
guards `structural_form_refusal` runs. Naming the wrong cause is worse than
naming none: the operator goes looking for a signature that is not there.

The wildcard exists because `EditError` is `#[non_exhaustive]`. It says the
document refuses and does not guess at a reason, which is the honest answer
for a variant this build has never seen — and the engine's own words reach
the trace regardless.

### `fn field_group_row`

# The count comes from `AcroForm::descendants_of`, which is CORE'S walk

Not a prefix match written here. `FieldGroupDeletion::nodes`' doc comment
forbids a shell re-deriving core's notion of descendant, and it is right —
but `descendants_of` *is* core's notion, exposed for exactly this. Calling
it is the opposite of re-deriving it.

It is nonetheless only an **indication**, and the wording keeps it to one:
the row says how many fields are under the group, and says nothing about
boxes or about the other grouping nodes the removal would empty. Those two
numbers are the preview's to give, because they are the ones a walk of the
field list cannot answer.

### `fn field_group_delete_button`

The ellipsis is load-bearing and follows the oldest convention in desktop
software: a verb that ends in `\u{2026}` **asks before it acts**. Pressing
this changes no document — it asks the engine what would go and draws the
answer. The confirm control below it has no ellipsis, for the same reason.

### `fn field_group_delete_hover`

It promises the *preview*, not the deletion, because that is what the
press does. A hover that described the deletion would make the first press
feel like the destructive one, and an operator who then pressed it
tentatively and read nothing would have learned that the control is broken.

### `fn field_group_preview_summary`

# Three numbers, and every one of them is invisible

This is the sentence the whole preview exists to produce, and the engine's
own words for why it must exist are worth keeping at the call site:
*"an operator looking at a collapsed tree row cannot see how many that is or
what they are called."*

- **fields** — the terminals. What the operator means by "the form".
- **boxes** — widget annotations. Not `fields`, because one field can draw
  on three pages, and those three pages are the ones the operator is *not*
  looking at.
- **groups** — grouping nodes, *including the one that was named*. Greater
  than one means the removal also empties an ancestor or an intermediate,
  which is a node the operator did not choose and cannot see.

The `groups` clause is omitted when the count is 1, because "1 group" is
the ordinary case and carrying it every time trains the eye to skip the
clause that matters on the day it says 3.

### `fn field_group_preview_names`

Named rather than counted, and the argument is core's: a count answers
*how much*, a list answers *which* — and *which* is what decides whether the
operator presses. A form whose group holds `Personal.Name` and
`Personal.Address.Zip` is a different decision from one holding
`Personal.Signature`, and the count is identical.

Capped at [`MAX_LISTED_NAMES`]; the overflow is counted rather than dropped,
because a list that silently stops is a list the operator believes is
complete.

Returns `None` when there is nothing to list. That is not reachable from a
resolvable group — core rules that a node with no terminals beneath it *is
not a grouping node* — and is handled rather than asserted, because an
empty list under a sentence promising names is a worse failure than a
missing line.

### `fn field_group_preview_confirm`

It states the **count**, not just the verb. A confirm button reading
"Delete" beside a sentence reading "4 fields" makes the operator carry the
number across; one reading "Delete 4 fields" is the same decision with
nothing to remember. No ellipsis: this one acts.

### `fn field_group_preview_refused`

Close to unreachable from this surface, because the section asks
`deletion_refusal` before it draws a single control and renders
[`field_groups_refusal`] instead when the answer is `Some`. It is worded
anyway, for the case the two disagree — which would mean the query and the
preview have come apart, and is a fault to see rather than a silence to
wonder about.

The engine's own reason is **not** printed. `EditError`'s `Display` is
written for a log; it reaches the trace, and the operator gets a sentence
that says what happened and what state the document is in.

### `fn field_group_delete_refused`

The one sentence on this surface that must never be a silence. The
operator has read a preview, decided, and pressed a button whose label named
a number of fields. If the call then refuses and nothing is said, the
program has just shown them a list of what it was about to destroy and then
behaved exactly as if it had destroyed it.

### `fn field_group_deleted`

# The engine's numbers, not the preview's

`delete_field_group` deliberately overwrites `nodes_removed` with *"what the
cascade ACTUALLY emptied, not the preview's prediction"*, and carries a
`debug_assert` for the day the two disagree. This sentence is built from the
returned report for the same reason: reporting the prediction would make the
two agree even on the day they stop.

# Why it repeats numbers the operator already read

Because they read them about a *hypothetical*. The preview said what would
happen; this says what did. On a form field — invisible on the page,
invisible in the canvas, invisible in any raster — there is no other
evidence that the press did anything at all, and "the row disappeared from a
list" is evidence only for an operator who was looking at the list.
