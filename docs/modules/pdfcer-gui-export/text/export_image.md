# `text::export_image` — export's share of the wording

Source: `crates/pdfcer-gui-export/src/text/export_image.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/export_image.md`.

## Item notes

### `fn format_hint`

Not decoration. The operator's own examples were *"copy and paste vector
graphics into word or a drawing program"*, and the choice between these three is
exactly the choice that decides whether that works — so the line says what
the receiving program will be able to do with the file, which is the
question being asked, rather than restating the acronym.

### `fn dpi_hint`

For PNG and JPEG it decides the size of the picture and is written **into**
the file, which is the whole of why Word places the result correctly. For
SVG the geometry is exact at any value and the number only governs anything
that had to be embedded as a picture — a shading with no gradient form, a
soft mask, an image the PDF already carried.

Saying the same thing for both would be wrong in one of the two cases, and
the case it would be wrong in is the one where an operator wonders why
raising the number did nothing to the sharpness of their lines.

### `fn dpi_pixels`

A resolution is an abstraction; a number of pixels is the thing that
actually lands on disk and the thing that can be refused. Shown live so the
operator who types 1200 finds out here rather than from a failure.

### `fn dpi_too_large`

`pdfcer_render::MAX_PIXMAP_EDGE` is 16,384 pixels and a render past it is
refused by the engine. Said here, in the window, with the number that would
have to come down — because the alternative is a save dialog followed by a
failure the operator cannot act on.

### `fn jpeg_has_no_alpha`

The operator asked for *"full support (including transparency where
supported!)"*, and the engine's note is imperative about the other half:
*"refuse a 'transparent' JPEG by name in your UI, never flatten silently."*

So the checkbox is drawn for JPEG and drawn **disabled**, with this under
it. Three separable claims, and each is there for a reason:

1. **It is the format, not pdfcer.** *"has no way to store one"* — no
   future version of pdfcer changes that, and a sentence that read like a
   gap somebody might fix would be a promise.
2. **What would happen instead**, said before it happens: a solid
   background. This is the fact an operator otherwise discovers in print.
3. **What to do about it** — the two formats that can, by name.

### `fn quality_hint`

A CAD drawing is line art, and line art is the content JPEG treats worst.
The sentence names that rather than talking about compression ratios,
because the decision being made is *"can I send this to somebody"* rather
than *"how does the codec work"*.

### `fn multi_page_naming`

One file per page, and the operator names one of them. Every reference
application does this — Acrobat's *Export ▸ Image* asks for a base name and
writes `Base_Page_1.png` — but "the name you type is a stem" is not
something a save dialog can say, so the window says it here, while the
operator can still change their mind about the range.

### `fn wrote_raster`

Names the file, the page, the pixels and the resolution **that is written
into the file**. The last of those is the one the engine's note singles
out: *"without `pHYs` Word places a 300 DPI page four times too large"*, so
the receipt states that the number went in rather than leaving the operator
to discover on paste whether it did.

### `fn wrote_emf`

Its own line rather than [`wrote_svg`]'s, and the difference is the
second number. An SVG's `ops` count is the whole file; a metafile's is
only the part that stayed geometry, and the balance became bitmaps. A
receipt that reported `ops` alone would describe a file that is half
pictures in exactly the same words as one that is all lines.

⇒ So both are named, side by side, and the reader can see the ratio
without doing arithmetic. `emf_fidelity` then says *what* the pictures
were.
