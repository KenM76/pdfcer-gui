# `text::measure` — what the measure tools say about what they inferred

## Rule 15

What these tools author is a **ce dimension** — one pdfcer writes. A **pdf
dimension** is CAD-exported page content pdfcer reads and must not alter.
This catalog avoids the bare word, exactly as [`crate::text::scale`] and
[`crate::text::dimension_groups`] do.

## Why this module exists at all

Because the two-line tool's output is an **inference**, and the shell was
swallowing every statement about it.


| fact | what it means | what happened without it |
|---|---|---|
| `TwoLineRefusal` | collinear or zero-length lines — refused **by name** | the second click did nothing, silently, and the operator clicked again |
| `measured_angle_degrees` | the true angle, reported **even when forced parallel** | a checkbox that hides the number it is overriding |
| `apex_is_real() == Some(false)` | the lines meet only if extended | ordinary in CAD, and a fact the operator may not have noticed |

`docs/core-api/03-capabilities.md` §1.5 obligation 4 states the second of
those and quotes the engine's own reason: *"a checkbox that hides the number
it is overriding is withholding the fact that makes the decision a
decision."*

## Why the refusal is worded HERE and not taken from the error's `Display`

`TwoLineRefusal`'s `thiserror` messages are written for an operator, and the
capabilities doc says to surface them. It is still not right to print them:
`check-ui-strings.sh`'s exclusion 3 says in as many words that an error
type's `Display` output being exempt *"is not permission to route UI text
through an error type"*.

So the variant is matched and the sentence lives in this catalog — which is
the same resolution [`crate::text::markup::deleted_collateral`] reached for
`DeletionReport`. The **refusal is still surfaced by name**, which is what
the obligation actually asks for; what changes is which crate owns the
English, and that is decision 002 R1.

## Item notes

### `fn vertex_inserted`

Same obligation as [`vertex_remeasured`] and one fact more. Adding a corner
re-measures the shape, so the two labels are owed for that function's
reason: the operator can see the new number and cannot see the old one,
because the geometry it was measured from no longer exists.

# Why the COUNT is in the sentence and the move's is not

Because the count is what the operator asked to change, and it is the one
thing a mis-aimed gesture gets wrong *invisibly*. A corner dropped on the
wrong segment still looks like a corner; a shape that now has seven corners
when the operator meant to add one to six is a fact only a number can
carry. A drag that MOVES a corner cannot change the count at all, which is
why its sentence does not carry one — a constant in a status line is noise
that trains the operator to stop reading it.

# Why it is off-canvas

Rule 4 as narrowed by decision 059, verbatim from [`vertex_remeasured`]:
the reshaped ce dimension renders exactly as it will render after Save — no
tint, no badge, no "recently changed" marking — and the change is stated on
the status row, where it does not become a second rendering path for the
same content.

### `fn vertex_removed`

> *"I also can't edit or delete nodes of a markup shape once it is drawn."*

Worded as its own sentence rather than sharing one with the insert, because
the two are the acts an operator most needs to tell apart after the fact:
both change the shape, both change the number, and a single sentence
reading "the corners changed" would leave them checking the drawing to see
which happened.

### `fn line`

Each names what is true rather than what the engine called it, and the
first names a remedy — which is `resize_not_rebuildable`'s rule and the
one `node_tool_needs_edit_mode` states: at the moment it is read the
operator has just released a drag and seen nothing happen, and what
they need is the next act, not a diagnosis.
