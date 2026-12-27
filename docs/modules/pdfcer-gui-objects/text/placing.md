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

# `pdfcer-gui-base/text/placing`

## Item notes

### `fn the_armed_instruction_names_escape`

`canvas::placing`'s header records that the precedent this arm
generalises — the Set-scale calibration — strands an operator on Escape
today, with no window and no route back. The mechanism here makes that
unrepresentable; this assertion makes sure he is also TOLD.

### `fn place_button`

The **ellipsis** means *this window steps aside*, which is the same
promise `Save a copy…` and `Open…` make about a picker. Without it the
button reads as one that does something immediately, and what it actually
does is make the window disappear — the most alarming thing on this surface
if it is unannounced.

His verb, not ours: he wrote *"place it with the mouse"*.

### `fn armed_instruction`

Every other armed-tool sentence in this shell is a convenience: the ribbon
control is still pressed and the tooltip is still hoverable, so the panel is
repeating something findable elsewhere.

This one is the **only** statement of the gesture and of the way out,
because `crate::dialogs::placing` hides the requesting window for exactly as
long as the placement is pending. The button's tooltip went with it.

⇒ So it carries three things and cannot lose any of them: what a click does,
what a drag does, and that Escape brings the window back.
