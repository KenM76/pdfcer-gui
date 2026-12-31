# `ui-verify/checks/settings_render_limits`

`a_low_page_limit_empties_the_page` — **a page-work limit typed into
Settings ▸ Slow or incomplete pages is saved and redraws the open page under
it.**

## What it drives

One launch on `fixtures/checker-image.pdf` with
`PDFCER_DIAG_INVOKE=file.settings`, through the scripted pointer so it runs
off the desktop under `--no-input`. It opens the page, presses *my own value*
for the drawing instructions read for one page, types `0` and presses Save.
Zero allows no content at all, so the change cannot be mistaken for a small
difference in drawing.

## What it asserts, in order

| # | assertion | what its failure means |
|---|---|---|
| 1 | the first render has more than one tone | the run has nothing to lose, so it is refused rather than passed |
| 2 | `settings.heading.limits` and `settings.limits.max_page_content.own` are declared | the page or the limit is not offered |
| 3 | a `settings-saved` line follows Save | Save did nothing |
| 4 | `settings.txt` holds `max_page_content = 0` (or `0b`) | the field does not reach the draft, or Save does not write it |
| 5 | a render finishes after Save | the open page keeps the picture drawn without the limit |
| 6 | that render has one tone | the limit did not reach the renderer |

Renders are read from `render-async-done` and `render-inline`, whichever the
page took; both carry `ink`, the number of tones sampled from the raster.

The other eight limits are not driven. The unit tests in
`pdfcer_gui_base::settings` hold that each one reaches the renderer under its
own name.
