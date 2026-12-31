# pdfcer-gui-print

The GUI's spooler adapter, paired with the engine's `pdfcer-print`:

    pdfcer-gui-base  ->  pdfcer-gui-prefs  ->  pdfcer-gui-print  ->  pdfcer-gui-foundation

It holds `printspooler` (devices, job plans, routes, the network printer),
`postertile` (one poster sheet as a page plan carries it), the preset-name
rule (`presetname`) and `text::print::network`, whose sentences the network
printer returns as its errors.

**What stays out, and why.** `pdfcer-gui-prefs` stores this crate's types, so
an edit here rebuilds prefs, base and everything on them. Geometry, imposition
drawing, the preview's bookkeeping and the rest of printing's wording are in
`pdfcer-gui-printlayout`, which sits on this crate and which only the print
and page windows use. The print preferences stay in prefs, beside the file
they are written to.
