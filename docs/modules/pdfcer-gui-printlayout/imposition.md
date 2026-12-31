# `pdfcer-gui-printlayout/imposition`

## Why sheets, not plans

The print dialog's job is a list of sheets. Imposition replaces it with one
entry per printed side, so the stepper, the sheet count, the commit and the
spool keep walking sheets and need no second path.

## Why copies come after imposition

The engine's job sequence already repeats pages for copies. Imposing that
sequence would put two copies of a page on one sheet, so imposition takes the
sequence once (`sequence_once`) and repeats whole sheets (`with_copies`). A
booklet is always collated: uncollated copies would pair each front with the
wrong back.

## Why blank booklet sides are kept

On a duplex printer, sides alternate front, back. A side the fold leaves
empty still consumes its face of the paper; dropping it would shift every
later page onto the wrong sheet.

## Booklet bands

A booklet sheet can carry several booklets side by side (`BookletBands`, up to
`MAX_BOOKLETS_PER_SHEET`), each band printed two-sided, one-sided and pasted,
or one-sided and folded (`BandSides`), with the pages dealt out in one of three
`BandOrder`s. A one-sided job is always simplex, so it never carries a sides
subset. `Imposition::note` holds the engine's one-sentence account of the
layout; the dialog appends it to its caption. `Summary::Booklet` carries
`printed_sheets`, the count of sheets that reach the printer.

## Marks and steps

An `ImposedSheet` carries `cut_marks` (the engine's `band_cut_marks` segments)
and `instructions` (the assembly-steps text, on an extra page or in the
margin). `mark` draws both onto a composed sheet's pixmap, once, for the print
path and the preview alike, so the two cannot disagree. Cut lines are
`BORDER_WIDTH_PT` wide at the sheet's scale and never under one pixel; the
text goes through `sheettext`.
