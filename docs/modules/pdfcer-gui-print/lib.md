# pdfcer-gui-print

Printing's GUI logic and wording, paired with the engine's `pdfcer-print`:

    pdfcer-gui  ->  pdfcer-gui-base  ->  pdfcer-gui-print  ->  pdfcer-gui-foundation

It holds the spooler adapter (`printspooler`), n-up and booklet sheets
(`imposition`), posters (`poster`, `sheettext`), the preview's arithmetic and
bookkeeping (`printink`, `printgeometry`, `printpreviewkey`, `printverdicts`,
`printregions`), the sheet and placement choices (`printautopaper`,
`printposition`), the preset-name rule (`presetname`), and the wording
`text::print` and `text::printmarks`.

**Paths are unchanged for callers.** `pdfcer-gui-base` re-exports every module
at its root under its old name, the wording under `text`, and the name rule
from `prefs::printpresets`.

**`dialog`** holds the print dialog's parts that reach neither `PrintDialog`
nor `OpenDoc`: the finishing pickers, the document's print permission and a
page's separation plates. `pdfcer-gui` depends on this crate directly for
them and imports each at its old `pdfcer_gui_printdialog::print` path.

**What stays out.** The print preferences (`prefs::print_*`, `printpresets`)
stay in base's `prefs`, beside the file they are written to. The dialog
itself stays in `pdfcer-gui`: it reaches `app`, the document and the
renderer.

Inside the crate, `crate::diag` and `crate::units` are the foundation's,
re-exported at the root so moved code kept its paths. The staged plan is
`DESIGNS.md`, "Stage 4 — feature crates, paired with the engine's own cuts".
