# hand — reading a pan off the pointer

`pan_delta(ui, primary_pans)` and `pointer_on_canvas(ui)`. The canvas passes
`CanvasTool::pans_with_primary()` as `primary_pans`.

## `pan_delta`

Gated on the pointer being over the canvas so a drag that began on some
other surface does not yank the page sideways.

**`ui` is the canvas's own child `Ui`**, whose `max_rect` is the region
*inside* the ruler gutters — see [`super::rulers::Gutters::content_ui`].
That is what stops a drag begun on a ruler from also panning the page: the
gutter is outside this rect, so `over` is false there.
