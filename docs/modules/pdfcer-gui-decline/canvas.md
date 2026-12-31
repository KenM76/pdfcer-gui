# `pdfcer-gui-decline/canvas`

## Item notes

### `enum CanvasDecline`

Two arms, and the arity is the point rather than an accident of how many
have been written so far.

# Why this type exists when [`super::Declined`] is right there

The canvas holds `&OpenDoc` and not `&mut`, so a gesture with something to
declare cannot write the store; it raises an action and the apply phase
writes. That much is this crate's standing shape, and it is not the
interesting part.

The interesting part is what the action may **carry**, and the answer is not
a [`super::Declined`]. That enum holds a variant for very nearly every
surface in the application, and nearly every one of them is
a sentence some other surface owns — a save that failed, a bookmark that
would not move, a reflow the engine refused. An action able to carry any of
them would let the canvas assert facts it has no way to establish, and would
turn one choke point into a general *print any sentence* channel.

`Action::DeclineInsideForm` named that failure mode in its own docs and set
the condition for widening itself: *“Adding an `InsideFormRefusal` payload
would be milder and is still wrong today” — “Add it the day the canvas can
raise the second one, not before.”* O188 is the day the canvas can raise the
second one. This enum is the *milder* widening that block described, made
one degree milder still: not the engine's refusal taxonomy, but a list of
sentences written here.

⇒ **A new arm is a deliberate act with a visible cost.** It means naming a
sentence the canvas is allowed to say, in a type whose whole documented
purpose is to stay short, and then answering [`super::Declined::still_true`]
for it. That friction is what this type is for.
# Who may write

A decline is written by the application's dispatch and apply arms and read by
the one bar. The crate split makes the recorders `pub`, so nothing enforces
that rule but review: a canvas handler raises an `Action` instead of calling a
recorder.

### `fn token`

# Why a token and not `{self:?}`

Because [`record_canvas`]'s trace line is read by a machine, and a
`Debug` rendering is a property of how the variant is **spelled**. Rename
an arm and every driven check keyed on it stops matching — silently, with
no compiler anywhere in the chain, and the check then reports *the sentence
never reached the operator* about a build in which it did. That is the
worst shape a diagnostic can have: a confident false negative that quotes
the truth in its own failure message.

⇒ These two strings are part of the harness contract, like
`status-group:decline` itself. Changing one is changing an interface;
`tools/ui-verify-text/src/checks/move_line_of_text.rs` matches them literally.

Twin of `canvas::moving::Refusal::token`, written the same day and
for the same reason. The pair is deliberate: the canvas names the cause,
this names the sentence, and a driven check that reads both can tell a
refusal that reached the store from one that was raised and dropped.
