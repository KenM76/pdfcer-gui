# `text::images` — pdfcer-gui-objectverbs's part

Source: `crates/pdfcer-gui-objectverbs/src/text/images.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/images.md`.

## Item notes

### `fn the_preview_and_the_outcome_state_the_resolution_alike`

They are two functions, and the engine went to the trouble of making the
two *sources* one — deleting its own copy of the formula so
`add_image` calls the pure sibling. This asserts the shell did not undo
that on the wording side: an operator who reads "150 dpi" in the window
and "150 dpi" in the status bar has been told one thing twice, which is
what makes the preview trustworthy.

The soft case is asserted in both, because that is the one where a
difference in phrasing would read as a difference in verdict.

### `fn source_size`

The **displayed** size, which for an EXIF-rotated photograph is not the
stored one — the engine transposes it and this reads the transposed value,
because the stored shape is not on screen anywhere.

### `fn natural_size`

**The provenance is half the fact.** `ImportNotes::dpi_source`
distinguishes *"the file said 300 dpi"* from *"pdfcer assumed 72"*, and the
engine keeps them apart deliberately. A natural size derived from an assumed
72 dpi is not a claim about the picture — it is one pixel per point, which
is the PDF default and nothing the file asked for.

### `fn placement_page_hint`

The image goes on the page the operator is looking at, which is the answer
every other page-scoped verb in this application gives, and stating it is
what makes that checkable — the window is centred over a document they may
have scrolled. The same reasoning the Insert-from-file dialog gives for
naming its destination by number.

### `fn placement_y`

**From the BOTTOM**, because PDF user space has its origin at the
bottom-left and y increases upward (§8.3.2.3). Measuring from the top here
would be friendlier for one field and would disagree with every coordinate
the Properties panel, the object tree and the rulers report — and an
operator comparing two numbers that mean different things is worse off than
one learning a convention their drawing package already uses.

### `fn fit_name`

Named by **what happens to the picture**, not by the engine's identifier.
"Contain" and "Stretch" are precise and are words about a box; an operator
deciding this is thinking about their photograph.

### `fn dpi_preview`

The number `pdfcer-core` insists is *"not a warning — a number"*, shown
beside the spinners that decide it rather than after the commit that fixes
it. Both mistakes it can report look perfect on screen at editing zoom: a
4000-pixel photo in a 2-inch box wastes megabytes, and a 100-pixel logo
across a page plots soft.

### `fn placed_note`

`NewImage::placed_rect()` is public *for this*, and its doc says why:
*"a front end drawing a preview must draw the same rectangle the edit will
produce, and re-deriving the arithmetic in the GUI is how a preview and a
result drift apart."* Nothing here computes a rectangle.

Shown only when it differs from what was asked for — under `Stretch` it
never does, and a line restating the two numbers above it would be noise.

### `fn off_the_page`

Refused rather than clamped. A picture silently moved back onto the sheet
is a placement the operator did not make, and they would find it by looking
at the drawing rather than at this window. The same posture
`Tolerance::validate` takes: *"a corrected value the operator never saw is
exactly the sneaky case."*
