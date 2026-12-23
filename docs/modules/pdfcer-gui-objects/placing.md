# `placing` — **how a window offers to step aside**

`OPERATOR_REQUESTS.md` **O66**:

> *"anything we are inserting like this should have an option in its
> dialogue box to place it with the mouse instead of by positional
> co-ordinates."*

The dialog half of [`crate::canvas::placing`]. That module owns the gesture
and the pending record; this owns the button, the note, and the one derived
predicate that makes the whole arm safe.

## Opting in is three edits and no new state

```ignore
pub struct MyDialog {
    place: PlaceHandoff,          // 1. a field
    // …
}

// 2. in the body, beside the numeric controls
self.place.button(ui, REGION_PLACE);

// 3. the FIRST line of `show`, before the window is built; the answer is
//    the window's host's, which the application derives from the canvas
if (self.host.my_thing_placement_pending)(ctx) { return true; }
```

Note what the third line does: it returns *"still open"* while drawing
nothing. The dialog is not closed — its drafts, its half-typed numbers and
its position are all exactly where they were — it simply is not built this
frame. That is the difference between stepping aside and being dismissed,
and it is the whole reason the operator's numbers survive the trip.

## `hidden` is DERIVED, and that is the safety property

[`PlaceHandoff`] has **one** field, and it is not the hidden flag. Whether
the window is on screen is computed from `canvas::placing::pending` every
time it is asked, by the application's half of the window's host
(`pdfcer-gui`'s `dialogs::objectshost`), because this crate cannot name the
canvas.

The alternative — a stored `hidden: bool` — is what the precedent this arm
generalises actually does, and it is broken. See `canvas::placing`'s header
for the Set-scale stranding case in full; the short version is that every
route out of a placement (Escape, a mode change, another tool, the document
closing) becomes a place somebody has to remember to clear a flag, and one
of them was forgotten.

With it derived there is nothing to forget. Whatever clears the pending
record — including a route written next year by somebody who has never read
this file — the window is back on the next frame.

## Item notes

The test of that property, `hidden_follows_the_pending_record_and_nothing_else`,
lives beside the derivation in `dialogs::objectshost`: it cancels through
`canvas::placing`, and the window's un-hiding is not something
`PlaceHandoff` participates in.

### `struct PlaceHandoff`

One field, and it is the **request** rather than the hiding. The request
is a genuine edge — the operator pressed a button on this frame and
`app::frame` has not seen it yet — so it has to be stored somewhere and
read-and-cleared. Being hidden is not an edge; it is a standing
consequence of a record that lives elsewhere, so it is asked rather than
kept.

### `fn button`

A plain button, never a greyed one. R9 reserves greying for the
*temporarily* unavailable, and this is not unavailable at all — it is
the second of two live routes to the same answer, which is the argument
`dialogs::scale`'s own "Measure it on the drawing…" button already
makes.

`region` is the dialog's own published rect name, passed in rather than
derived, because a region name is part of the application's published
vocabulary and belongs with the surface that owns it.

### `fn take_request`

Read-and-clear. A request left set would re-arm the placement on the
frame after the window came back, which the operator would experience as
a dialog that will not stay open.
