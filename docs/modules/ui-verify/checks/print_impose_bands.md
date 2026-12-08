# `ui-verify/checks/print_impose_bands`

`print_booklets_several_per_sheet` — **operator request O477, driven.**

Opens the Print window on a multi-page file in a dry run, off-screen, chooses
Sizing = Booklet, and works each band control in turn: *Booklets per sheet*,
*Bands*, *Printed*, *Assembly steps*, *Cut marks*.

## What it asserts

- After each control the `print-plan` trace carries the matching fields:
  `booklet_per_sheet=`, `booklet_fed=`, `band_sides=` (`double`, `pasted` or
  `folded`), `cut_lines=` and `instruction_lines=`.
- The preview's pixels: a cut line is inked only while *Cut marks* is ticked,
  and the steps page is inked when steps are printed on an extra page. It
  waits for the new picture to be drawn (the `print.preview.sheet` region
  stays declared while a re-render is pending), not just for the region.

## What it does not do

It never presses Print. The launch, choose and expect helpers come from
`print_impose`.
