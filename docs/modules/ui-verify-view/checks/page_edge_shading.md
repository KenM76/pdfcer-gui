# `ui-verify-view/checks/page_edge_shading`

`the_page_is_not_shaded_at_the_views_edges` reads white paper beside the left
and top edges of the view and requires it to be white (O491).

## The fault

egui's default `ScrollFadeStyle` paints a 20-point gradient over the edges of
any scrolled area. Over the canvas it tints the page, which breaks the rule that
the canvas shows what will be saved. `scroll_style` in `canvas::present` sets
`fade.strength` to 0.

## Method

`closed-square.pdf` zoomed onto its square's top-left corner, until the page
runs past every edge: a fade is drawn only where there is more to scroll to. The
paper is read at 2, 4, 8 and 14 points in from the left and top edges, a tenth
of the way along each, where the square does not reach.

## Oracle

Every reading is exactly 255. The check errors, rather than passes, when the
reference point well inside the view is not white.
