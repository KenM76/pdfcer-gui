# `ui-verify/checks/print_impose_save`

`imposition_saves_a_booklet_pdf` — **operator request O478, driven.**

Opens a 5-page fixture, runs `file.imposition` (File ▸ Print ▸ Imposition…),
and presses the Print window's *Save as PDF…* (ui region `print.save-pdf`),
answering the path prompt with a file in the check's scratch folder.

## What it asserts

- The window opens with Booklet chosen, and `print.save-pdf` is declared.
- The `print-save-pdf sides= bytes=` trace reports 4 sides.
- The written file begins `%PDF` and its first page is landscape Letter,
  792 by 612 points.
- The open document is not written: its bytes and path are unchanged.

## What it does not do

It never prints. The refusal trace, `print-save-pdf-refused reason=`, is not
driven here. The launch and region helpers come from `print_impose`.
