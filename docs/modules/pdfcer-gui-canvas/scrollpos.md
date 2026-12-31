# `canvas::scrollpos` — where the strip is, to the pixel, at any scroll

`egui` holds a scroll offset in `f32`, which can no longer name every pixel once
a long document is zoomed in: page 100 at 4,000 % sits about nine million
points down the strip, where `f32` steps by a whole point.

- The canvas keeps the offset in `f64`. Each frame it hands the scroll area a
  rounded copy and takes back only the *change* the scroll area made (a wheel
  step, a bar drag), so rounding never enters the position and never adds up.
- Pages are placed from the `f64` number. The scroll position is subtracted in
  `f64` and only the result, which is small, narrows to `f32`.
- Above `viewer::ceiling::SUB_PIXEL_CONTENT_EXTENT` the deep anchor holds the
  view (`deep.md`) and pages are placed from it by the same code.
- `egui` rounds the content's corner to a whole pixel, so a held point can sit
  up to half a pixel from the pointer. The picture and everything drawn over it
  share that rounding, so they stay aligned with each other.
