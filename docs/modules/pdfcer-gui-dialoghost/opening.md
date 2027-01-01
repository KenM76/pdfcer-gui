# `pdfcer-gui-dialoghost/opening`: opening a dialog's window

## The keyboard

An OS window has focus of its own, and the platform does not reliably grant it
on creation: Windows refuses the foreground to a process that does not hold
it, silently. Without a request, an operator who drags out a note box and types
without clicking sends the characters to the page.

The request is repeated for `FOCUS_FRAMES` passes, because one `Focus` on the
opening frame was measured as granted and then lost a few frames later while
the new window settled with the window manager. It is bounded, because a
`Focus` sent every frame would seize the foreground back from anything the
operator switched to, another application included.

Ownership (`owning`) is what keeps the keyboard afterwards; see the crate page.

### `const ENGAGED`

**The real terminator of the focus request**, with [`FOCUS_FRAMES`] as
its backstop rather than the other way round. *"Keep asking for the keyboard
until the operator has used this window"* is the rule that matches intent;
a pass count is only there so a dialog nobody touches stops asking.

Once set it is never cleared for the life of that opening, so a dialog the
operator clicked into and then left never re-seizes the foreground.

### `const FOCUS_FRAMES`

Forty and a hundred and twenty passes were tried while hunting a driven check
that reported a dialog not taking the keyboard. The check was clicking Accept
through the application window's coordinates; converting that call made it pass
at eight. Two rules follow:

- A knob must not sit at a value chosen to fix something it does not fix.
- A measurement that moves with the knob does not prove the knob is the cause:
  focus did follow the requests, and the requests were irrelevant to the
  failure.

The worst case at this value is a dialog coming back to the front once, when
the operator clicks away from it within half a second without touching it.

### `fn opening`

The pass number of the last frame the dialog drew tells an opening from a
continuation. An opening clears the engaged marker and the fit's two memories
(`fit_key`, `budget_key`). Those guards stop a measurement feeding the size it
measures within ONE opening; kept across a close, the second opening computes
the same size, finds it already asked for, never resizes, and leaves the
buttons clipped off the bottom.

### `fn placed`

`show_viewport_immediate` diffs the builder against the previous frame's and
turns each change into a `ViewportCommand`. A position stated every frame comes
from the window's own `outer_rect` one frame behind, so it drags the window
back while the operator moves it, and each `SetWindowPos` takes part in window
activation. The program chooses where a dialog opens; after that the window is
the operator's. The remembered position is still written every frame, for the
next opening.
