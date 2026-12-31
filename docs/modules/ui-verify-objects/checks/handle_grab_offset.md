# `ui-verify-objects/checks/handle_grab_offset`

`a_handle_grabbed_off_centre_does_not_jump` presses a Bézier handle beside its
centre, drags it, and requires the handle to move by the pointer's travel.

## Why it is driven

The unit tests in `pdfcer-gui-canvas`'s `handledrag` prove the arithmetic. This
proves the press position reaches it: egui reports a drag only after the pointer
has already travelled, so a handler that reads the pointer instead of the press
is wrong only in a running window.

## Method

`polyline-nodes.pdf`, Edit mode. The path is selected and entered, then each
published anchor is double-clicked until one draws a handle. The press is
(3, -3) points from the handle's centre, inside its 7-point mark; the travel is
(40, 40).

## Oracle

`handle-commit` must follow, or the press never took the handle. The
`canvas.handle.0` region's centre must then have moved by the travel, within
1 point per axis. A grab offset thrown away reads as an extra (3, -3).
`bezier_handle` presses the exact centre and cannot see this fault.
