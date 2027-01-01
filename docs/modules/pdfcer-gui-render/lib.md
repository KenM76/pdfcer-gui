# `pdfcer-gui-render` — turning a page into pixels, and pixels into a texture

The seam the crate is built on:

| module | runs on | knows about |
|---|---|---|
| `renderworker` | a background thread | `pdfcer-render`, never egui |
| `raster` | the UI thread | egui textures, never rasterization |

**Rasterization can happen on any thread; texture upload cannot**: it needs an
`egui::Context`, which belongs to the UI thread. That is why
`renderworker::RenderWorker` returns a `Pixmap` rather than a `TextureHandle`,
and why `raster::texture_from_pixels` exists as the other half.

The measurements that decide the design: 28.9 ms to cancel a render against
10,367 ms to let one finish; a CAD sheet at about 10 s at 1x and 58 s at 2x.

## What sits below and above

The crate depends on the foundation crate and the engine only. The open
document, the canvas and every dialog that shows a page sit above it, so three
things they own are passed in or kept there:

- the settings funnel, as `RenderRequest::render_options`;
- the screen mapping: `region_on_screen` is in
  `pdfcer_gui_base::canvasmapping::region`;
- the order strip pages are drawn in, `pdfcer_gui_base::stripschedule`.

## Module notes

### `rasterceiling`

Its header carries why this one ceiling cannot be derived the way the two in
`pdfcer_gui_base::viewer::ceiling` are: the wall is inside `tiny-skia` and is
content-dependent, measured 28x apart on two pages of the same document, so
the only honest source of the number is a refusal that has already happened.

### `renderworker::ink`

Its header is the record of an afternoon spent proving the shell innocent by
hand: a near-uniform canvas has two causes, and until this module existed
the harness could see only one of them.

### `pressure`

A texture upload that fails for want of graphics memory raises
`GL_OUT_OF_MEMORY` on a flag that `egui_glow` reads only under
`debug_assertions`, so in a release build it is completely silent and
presents as an empty rectangle drawn at full frame rate. Its header carries
the frame boundary the whole module is built around — an upload ordered in
one frame is performed at the end of it and its error is first readable at
the top of the next — and why attribution refuses to guess.

### `mod raster`

Its header carries the y flip, which is the half that goes wrong: a missed
flip shows the opposite end of the page, which at deep zoom looks like a
blank raster rather than a coordinate error.

### `rasterregion`

Its header carries O174: this module handed `render_page_region` a
canvas-space rectangle, which is right for an upright page at the origin and
wrong for a turned one, so the operator's `/Rotate 270` sheet jumped and
distorted above the whole-page → region crossover and nowhere below it.

### `rasterstrategy`

Its header carries the constraint that shaped it: panning at full detail is
a property of rasterizing the WHOLE PAGE, and region rendering would cost
it. So the region path engages only above the pixmap ceiling, where the
whole-page path cannot work at all — nothing is taken away to pay for it.
