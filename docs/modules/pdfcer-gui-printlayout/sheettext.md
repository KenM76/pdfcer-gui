# `pdfcer-gui-printlayout/sheettext`

Text and lines on a composed sheet's pixmap, in device pixels, top-left
origin. `poster` draws its tile labels and cut marks through it, and
`imposition::mark` draws a booklet's cut lines and assembly steps.

## Why one module

The engine places a label or an instruction and leaves the glyphs to its
caller. Both callers need the same black anti-aliased ink, the same line
floor of one pixel (a thinner stroke would be a hairline that the preview
could drop), and the same faces. Keeping them here means a sheet drawn for
the printer and a sheet drawn for the preview use one set of glyphs.

## Item notes

### `enum Face`

`Fixed` is Courier, every glyph one width; `Sans` is Helvetica, the face the
engine uses for printed instructions. Advances are the Adobe Core-14 widths.

### `fn draw`

A character outside `WinAnsiEncoding` prints as `?`: the faces are addressed
by glyph name, and WinAnsi is the name table the engine exposes.
