# `insert_image` — putting a picture on the page

`InsertImageDialog` places a raster picture, an SVG or an EMF on the current
page through `Action::InsertImage`, which calls the engine's
`EditSession::add_image`: an image XObject, an optional `/SMask`, a
`q…cm…Do…Q` overlay stream and the page patches, as one undo entry, additive,
with the original bytes left verbatim. `open_for` builds the window from a
document status and an already-imported picture; it declines when no page is
open. The window takes a `Host` (`image_placement_pending`) the application
supplies; see `placing.md`.

## Placement is numeric, with a pointer route beside it

The box is typed in millimetres: x, y, width and height from the sheet's
lower-left corner. The operator's sheets are CAD drawings, and a logo in a
title block or a photograph in a detail box has a position somebody decided.
A placed image is page content, not an annotation: it carries no `/Rect` and
cannot be moved afterwards, so a typed box beats a freehand drag with no
correction but undo. *Place with the mouse…* (`REGION_PLACE`, O66) hides the
window while the operator points at the page; `place` writes the corner back
and leaves the size alone for a click.

The box is seeded at the picture's natural size (its pixels at the declared
resolution, or one pixel per point), centred, and scaled down to 90 % of the
sheet when larger, keeping its shape.

## What the window previews

- **Where the picture lands**, from `NewImage::placed_rect()`. Under
  `ImageFit::Contain` that is the letterboxed sub-rectangle, not the typed
  box. Nothing here computes a rectangle.
- **The resolution**, from `NewImage::effective_dpi()` and
  `below_screen_resolution()`, which `add_image` also calls, so the preview
  and the outcome cannot disagree. Raster only.
- **The picture's facts**: format, pixel dimensions as displayed (an
  EXIF-rotated photograph is transposed by the importer) and whether the
  resolution was declared by the file or assumed.

The import happens before the window opens, so a file that cannot be placed
is refused at choosing, naming its own problem.

## Item notes

### `fn rect_pt`

Free rather than a method: `ImportedImage` is `#[non_exhaustive]`, so a test
cannot build a dialog without a decoded picture. The validity check, the
landing preview and the action all read this one millimetre-to-point
conversion, through `pdfcer_gui_base::units`, so the window cannot promise one
rectangle and produce another.

### `fn refusal`

A box is refused, never clamped: a corrected value the operator never saw is
a placement they did not make. A box wholly off the sheet is refused; an
overhang past the crop box is allowed, since bleeding a picture is a
deliberate act. A box under `MIN_MM` (one millimetre) in either size gets its
own sentence, `no_area`, because *give it a size* and *move it back* are
different instructions.

### `fn spec`

The one builder of `NewImage` (it is `#[non_exhaustive]`), read by the landing
preview, the resolution preview and the trace the harness cross-checks.

### `fn spinner`

A tenth of a millimetre per drag step; a typed unit or arithmetic is read.

### `fn take_place_request` and `fn place`

`take_place_request` drains the operator's request to point at the page;
`place` writes the pointed rectangle back through the inverse of `rect_pt`. A
degenerate rectangle (a click) sets the corner and keeps the size.

### `const REGION_PLACE`

Published on every frame the window draws, so its absence from a trace means
the window has stepped aside.

## Drawings

An SVG or EMF opens the same window. It shows the drawing's kind, natural size
and the import's notes (what it did not carry) before Insert, and offers no
fit choice: the engine stretches a drawing to the box, which the window says.
The resolution preview is raster-only. See
`docs/modules/pdfcer-gui-base/picture.md`.
