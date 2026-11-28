# `a_line_end_takes_any_of_the_standards_shapes`

**Detects:** a Properties *Line end* chooser that offers only the arrows the
engine once drew, a list that offers *Circle* but whose choice does not reach
the annotation, or a saved line whose `/LE` lacks it.

## Drive

1. Open a copy of `fixtures/square-no-appearance.pdf` in Review, with
   `PDFCER_DIAG_SAVE_PATH` set by `run_saving`.
2. Draw a freehand polyline ending in an open arrow, as
   `a_freehand_line_can_end_in_an_arrowhead` does, and click its apex to
   select it.
3. Reveal `properties.markup.line-end` on the Properties tab, press it, and
   require the list to publish `properties.markup.line-end.Circle`; press it.
4. Save a copy.

## Oracle

The saved file lists a `/PolyLine` whose whitespace-stripped body contains
`/LE[/None/Circle]`: the start keeps its *No end*, and the end is the circle.
The saved bytes judge, because the chooser can redraw the panel without the
engine ever writing the key.

The start is `/None` and not the drawn arrow because the stroke was drawn with
"At the end", so only the end carries a shape before the pick.
