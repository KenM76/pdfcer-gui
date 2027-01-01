# `canvasmapping::region` — where a region's picture belongs on screen

`region_on_screen` is the exact inverse of
`pdfcer_gui_render::rasterregion::page_region`. It sits here because it needs
[`super::PageMapping`]; the renderer knows nothing of the screen. The tests
compose both halves, because a round trip is the property that matters.

## Item notes

### `fn the_region_and_its_screen_rect_are_inverses_on_every_rotation`

Kept alongside the calibration above rather than replaced by it: they
answer different questions, and the pair of them is what says both that
the right pixels are made and that they are put in the right place.

### `fn the_sharp_raster_covers_the_window_on_every_side`

> *"the canvas does a fading around the edges on stuff shown at the
> edges of the view. I don't want this. it should render true."*

## What this asserts, and why it is the composed chain rather than one
function

[`pdfcer_gui_render::rasterstrategy::region_for`] has its own test of this property in
page points, and it is the tighter one. This is the same claim made
**where the operator makes it — in screen pixels, about the rectangle
the texture is actually painted at** — and it therefore has to go
through every conversion `canvas::present` goes through:

| step | what it produces |
|---|---|
| the viewport, in the page's own points | what `present` derives from `visible_rect ∩ place` |
| [`pdfcer_gui_render::rasterregion::page_region`] (which calls `region_for`) | the PDF-space rect that will be rasterized |
| [`region_on_screen`] | `paint_rect` — where that raster lands |

The y flip lives in the middle of that chain and is the reason this
test is worth writing separately. `region_for` snaps in canvas space,
y-**down**; `page_region` then flips to PDF space, y-**up**; and
`region_on_screen` flips back. A margin that is generous on the snapped
low side and starved on the high side comes out of that pair of flips
attached to a *different screen edge* than the page-space test names, and
only a test that composes all three can say which edge of the operator's
window is the starved one.

Since O174 the chain also crosses a rotation, so this runs on **every**
frame rather than on an upright Letter page alone: a starved edge that
depended on the axis swap would otherwise be invisible here.

## What a failure looks like on his screen

`paint_rect` is where `canvas::present` draws the sharp texture;
`canvas::backdrop` has already painted the low-resolution whole-page
texture underneath, across the page's *whole* rect. So every screen pixel
inside the window but outside `paint_rect` is showing **the blurry
stand-in instead of the page**. A margin of zero on a side means that
band opens along that edge of the window on the first pixel of a pan and
stays open for the ~1.6 s a region raster takes on a CAD sheet.

### `fn the_deep_placement_is_exact_at_zooms_where_f32_is_not`

At four billion percent the page's own screen rect has a magnitude of
~10^12 px, where `f32`'s spacing is 131,072 px — coarser than the whole
window. The anchor-based path never forms that number, so the rect it
returns is correct to a fraction of a pixel.

Asserted by placing the anchor ON the region's own canvas-space corner:
the answer must then be the viewport origin exactly, at any zoom. The
anchor is seeded through [`pdfcer_gui_render::rasterregion::PageFrame::canvas_box_of`] rather than by
hand, because after O174 "the region's corner in canvas space" is a
rotation away from its `llx`/`ury` and a hand-written seed would only be
right for the upright case — which is the whole class of mistake this
module was just corrected for.

### `fn region_on_screen`

`page_screen` is the rect the page occupies on screen — what the whole-page
texture would have filled. The returned rect is the sub-rectangle of it that
`region` covers, and it is routinely **larger than the screen and partly
negative**, because the region carries overscan beyond the viewport. That is
correct and must not be clamped: the texture covers that area, and clamping
the destination without cropping the source would stretch the image.

`page_pts` is the page's **canvas** extent as
[`crate::viewer::page_extent_pts`] reports it — rotation already applied,
and rounded the way the engine rounds its pixmap. It is what `page_screen`
was laid out from, so the two scales are derived from it and not from
`frame`'s crop box; a page whose extent rounded is then still placed exactly
on itself.
