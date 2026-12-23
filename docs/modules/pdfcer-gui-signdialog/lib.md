# `pdfcer-gui-signdialog` — the signature windows

The windows that put a signature on a document or report on one: Sign
([`sign`](sign.md), with create-ID, picture and sections), *Sign here*
([`handsign`](handsign.md)), the warning before a save that invalidates a
signature ([`signature`](signature.md)), Add validation evidence (`evidence`)
and Add archive time-stamp (`archive`). The decisions behind them (the
identity, the standing of a field, the wording) are in `pdfcer-gui-sign`; this
crate is the egui half.

## Placement

The crate sits beside `pdfcer-gui-sign`, not inside it: `pdfcer-gui-base`
depends on the sign crate, and these windows use base's document, action,
prefs and dialog-host types, so the sign crate would cycle. The same shape is
`pdfcer-gui-printdialog` beside `pdfcer-gui-print`.

## What stays in the application

`pdfcer-gui` owns the dialog slots, the open guards and the dispatch of the
actions the windows queue, and re-exports each window at its `dialogs::` path.
The Trust-site and model-trust dialogs stay there too.

## `Host`

`host::Host` is `{ answered, pick, draw_grips }`, three function pointers the
application supplies once (`dialogs::signhost`) and hands to the Sign and
*Sign here* windows when they open:

- `answered(Seam)` is true when a scripted answer waits for that picker; a
  window takes it as a press of its Browse control. `Seam` is `Certificate`
  (with `signing`) or `Image`.
- `pick(Pick)` asks for a path: the digital ID, a picture, the signed copy,
  a new digital ID, or the shareable certificate. `None` means dismissed or
  unavailable in this build.
- `draw_grips` paints the canvas's grips around a screen-space box.

`host::INERT` answers nothing and paints nothing, for headless tests.

## Features

`sign` and `evidence` need `signing`; `archive` needs `timestamp`.
