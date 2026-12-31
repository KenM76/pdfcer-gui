# pdfcer-gui-foundation

The bottom of the GUI's crate stack:

    pdfcer-gui  ->  pdfcer-gui-base  ->  feature crates (pdfcer-gui-sign, pdfcer-gui-ocr, pdfcer-gui-print)  ->  pdfcer-gui-foundation

A feature crate holds one engine capability's GUI logic and its wording,
paired with the engine crate that owns the capability. It needs the trace
(`diag`), the redacted string (`secret`), the command-wording type
(`CommandText`) and the length-conversion table (`units`).

`text::opacitynote` words why an opacity that was saved does not show. The
markup restyle (`pdfcer-gui-annots`) and the form field opacity row
(`pdfcer-gui-formdialogs`) get the same reasons from the engine and neither
crate names the other, so the sentences and their trace tokens live here once.

**The rule for what belongs here:** a module that names no other GUI module and
that a feature crate needs. Nothing goes here just because it is a leaf. A leaf
no feature crate needs stays in `pdfcer-gui-base`.

**Paths are unchanged for callers.** `pdfcer-gui-base` re-exports `diag`,
`secret` and `units` at its root and `CommandText` from `pdfcer_gui_commandtext::text`. So
`crate::diag::trace` inside base and `pdfcer_gui_base::diag` in the top crate
both resolve as before.

The staged plan this belongs to is in `DESIGNS.md`, under "Stage 4 — feature
crates, paired with the engine's own cuts".
