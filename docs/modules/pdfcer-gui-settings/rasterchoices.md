# `pdfcer_gui_settings::rasterchoices`

**Settings ▸ How pages are drawn: four choices the PDF format leaves to the
program.** None changes the file.

| Question | Settings-file key | Values |
|---|---|---|
| Edges of pictures | `image_edges` | `snapped` (normal), `antialiased` |
| Thin outlines on letters | `text_stroke_width` | `true_width` (normal), `one_pixel_floor` |
| Shapes smaller than a pixel | `sub_pixel_fill` | `touched` (normal), `coverage` |
| How letters are drawn | `glyph_raster` | unset (normal), `exact`, `area`, `fast` |

- The keys are the engine's, stored in `Settings::raster_choices`, so the
  command line and the program share one value.
- The normal answer stores nothing. For the first three it is also selected
  when its value is written out in the file, and the written value is kept
  until another answer is picked.
- Letters have a separate normal answer because nothing stored means two
  things: reused letter shapes on screen, exact outlines in image export and
  raster print. Any stored value applies to all of them.
- Recognition (OCR) does not follow these choices: see
  `pdfcer_gui_ocr::ocr::raster`.

Saving hands the choices to every render through
`pdfcer_gui_base::settings`; the open pages are redrawn, each keeping its old
picture until the new one is ready.

Regions: `settings.raster.<key>.<value>`, with `default` for the normal answer
of `glyph_raster`.
