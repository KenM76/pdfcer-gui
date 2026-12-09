# pdfcer-gui-touch

How a hand scrolls the canvas: the feature crate for O481.

    pdfcer-gui  ->  pdfcer-gui-base  ->  pdfcer-gui-touch  ->  egui

It depends on egui alone, so it carries no document, no engine and no
`diag`. `pdfcer-gui-base` depends on it for `stroke` (the scripted-pointer
channel's `drag` and `swipe`); `pdfcer-gui` depends on it directly for the
canvas.

| Module | What it owns |
|---|---|
| `hand` | Reading a pan off the pointer: middle drag, or primary drag where the tool pans, begun on and still over the canvas's own layer |
| `kinetic` | The pure one-finger model: touch slop, axis lock, the release velocity, the fling curve, `confine` |
| `pages` | The canvas adapter: one `Pages` a frame, holding a finger's pan and fling to the pages |
| `stroke` | A pressed stroke as egui events, mouse or one finger |

## How the canvas uses it

`canvas::offset::decide` builds `Pages::begin` once a frame, before any
source of the scroll offset is ranked. It hands over the pages' size, the
viewport's, the overhang and its own `viewgeometry::pasteboard`, so the range
is the canvas's arithmetic and not a second copy of it. Two arms of the
decision consult it:

- **`pan`** — the mouse result (`viewgeometry::pan_offset`, which keeps the
  pasteboard of O23) is computed as before and passed in; `Pages::pan`
  returns it unchanged unless a one-finger gesture is in progress, when it
  returns the finger's slop-and-lock motion confined to the pages.
- **`fling`** — ranked just below `pan`: while a fling is in flight it moves
  the view and requests a repaint. Its trace token is `src=fling`.

## The range

Offsets run from the pasteboard width `pb` (the pages' near edge at the
view's edge; pages narrower than the view are centred inside that by the
canvas's margin) to `pb + max(display - viewport, 0)`. On an axis where the
pages fit, both bounds are equal, so a finger can only centre them. An
offset already outside the range, left there by a mouse pan into the
pasteboard, may only move back toward it: the view never jumps under a
finger.

## Ownership of a fling

A fling lives in egui temp memory keyed by the document's serial. It stops
when a finger comes down, a wheel turns or a mouse button is pressed, when an
axis reaches the pages' edge (that axis only), and when any higher-ranked
source wins a frame: a skipped step cancels it, because resuming would jump
the view.

Pinch zoom is untouched: a second finger marks the gesture a pinch, which
launches no fling, and the zoom is `canvas::zoom`'s as before.
