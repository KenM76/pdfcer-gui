# `ui-verify-view/checks/deep_zoom_alignment`

`the_picture_stays_under_its_marks_at_deep_zoom` measures, in window pixels,
how far the page picture sits from where the canvas mapping puts the same
points, over six zooms from 4,500 % up, past the zoom where the whole page fits one picture.

## The fault

At deep zoom only a region of the page is rendered. The engine grows that region
outward to whole pixels, so its picture covers slightly more than was asked for.
Placed in the asked rectangle it is shrunk and shifted by up to a pixel, by a
different amount at each zoom and pan, and lines drift from the handles over
them. `rasterregion::rasterised_region` answers the rectangle to place it in.

## Method

`closed-square.pdf`: a 2-point black square on white. The view is zoomed onto
its top-left corner. At each rung one strip of pixels crosses the vertical
stroke and one the horizontal stroke; the darkness-weighted centre of each is
compared with the mapped position of the path. One wheel notch leads to the
next rung, so each leaves the region a different fraction of a pixel.

## Oracle

Neither stroke may be more than 0.7 device pixels from its mapped place: half a
pixel for the picture's snap to the pixel grid, the rest for measuring. That
distance may not change by more than 0.5 between zooms, on either axis. The
check errors, rather than passes, when `canvas-pos` reports no region picture,
when the strip runs off the window, or when the ink in the strip is not one
stroke's width.
