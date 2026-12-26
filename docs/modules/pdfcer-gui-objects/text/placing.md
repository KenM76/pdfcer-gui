# `text::placing` — pdfcer-gui-objects's part

Source: `crates/pdfcer-gui-objects/src/text/placing.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/placing.md`.

## Item notes

### `fn the_window_coming_back_is_promised_before_and_after`

Before they press, in the tooltip; and after they press — when the
tooltip is off screen with the window — on the Tool panel. A version
that promised it only once would be correct in the source and useless in
whichever of the two moments it was missing from.

### `fn both_gestures_are_offered_wherever_the_gesture_is_described`

A click and a drag do different things — a corner versus a box — and an
operator who is told only about the click concludes the drag is not
offered, which is the exact failure `panels::tool::armed` records for
the form-field instruction.

### `fn place_tooltip`

The last clause is the one that matters. An operator about to press a
button that makes their window vanish needs to know it is coming back
*before* they press it, not afterwards — and afterwards the tooltip is off
screen with the window.

### `fn place_note`

It ends by saying the numbers are still editable, because the button
otherwise reads as a mode you commit to. Both routes stay live and neither
is the real one.
