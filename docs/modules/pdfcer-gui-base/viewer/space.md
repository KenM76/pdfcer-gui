# `viewer::space` — the coordinate spaces a canvas gesture crosses

One rule: **every conversion between the page raster and an authoring API goes
through here**, in `f64`. Screen and canvas space are crossed by
`canvasmapping::PageMapping`. A second
formula anywhere else is a second thing to keep in sync with the renderer.

## The three spaces, named because they are easy to conflate

- **Screen space** — egui points in the window, what a pointer event
  carries.
- **Canvas space** — page-device points at zoom 1.0: Y-**down**, origin
  top-left, `/Rotate` already resolved into a possibly-swapped
  width/height. This is the space [`super::page_extent_pts`] measures and
  the space the on-screen raster is drawn in. `PageMapping` crosses
  between screen and canvas space and carries **no rotation logic** —
  rotation is already baked into canvas space.
- **PDF user space** — Y-**up**, origin at the *un-rotated*
  MediaBox/CropBox lower-left: exactly what an annotation `/Rect`, a
  content-stream operand or the object model expresses.
  [`canvas_to_pdf_space`] and [`pdf_space_to_canvas`] cross between canvas
  and user space.

## Why the second bridge inverts the renderer instead of deriving

The canvas⟷user pair reuses — and inverts — the **same** device transform
`pdfcer_render::page_device_geometry` computes to rasterize the page, so
the interaction geometry and the render agree by construction. Two
hand-derived rotation formulas would agree on the day they were written
and drift the first time either side learned about a new `/Rotate` case.

## The failure contract

Both functions answer `None` for a page whose transform cannot be inverted:
their callers are **authoring**, and a declined commit is right where a commit
of garbage geometry is not.

## Item notes

### `fn canvas_to_pdf_space`

Implemented by inverting the SAME transform
[`pdfcer_render::page_device_geometry`] computes to rasterize this page
at scale 1.0 (its third tuple element, a
[`pdfcer_render::tiny_skia::Transform`]). Canvas space *is* that
transform's output space at scale 1.0, so its inverse is exactly the
canvas→user map, rotation and Y-flip included, with no second formula to
keep in sync (the geometry analogue of "reuse the renderer's own walk so
they agree by construction").

Returns `None` only for a genuinely non-invertible page transform (a
degenerate page). Callers decline the commit rather than author garbage
geometry.

### `fn pdf_space_to_canvas`

Needed by any consumer that receives geometry already in PDF space — the
primary case being the object-model provider handing back a hit-tested
object's bounds in PDF space, which the selection overlay must project to
the screen via `PageMapping`.
Returns `None` under the same non-invertible-page condition as
[`canvas_to_pdf_space`], so the two bridges decline together.
