# pdfcer-gui-printlayout

What a print job looks like and what printing says, without a window:

    pdfcer-gui-printdialog  ->  pdfcer-gui-printlayout  ->  pdfcer-gui-print

It holds n-up and booklet sheets (`imposition`), posters (`poster`,
`sheettext`), the preview's arithmetic and bookkeeping (`printink`,
`printgeometry`, `printpreviewkey`, `printverdicts`, `printregions`), the sheet
and placement choices (`printautopaper`, `printposition`), the wording
`text::{print, printmarks, running}`, and `dialog`: the Print window's parts
that reach neither the window nor the document (finishing pickers, print
permission, separation plates).

**The dependency never points the other way.** Prefs and base sit on
`pdfcer-gui-print`; a layout or wording edit here must not rebuild them. An
item the spooler needs (`postertile::Tile`, the network printer's sentences)
belongs in `pdfcer-gui-print`.
