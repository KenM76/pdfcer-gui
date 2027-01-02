# `ui-verify/checks/settings_raster_choices`

`the_drawing_choices_are_saved_and_redraw_the_page` — **each question on
Settings ▸ How pages are drawn takes an answer, Save writes all four, and the
open page is drawn again.**

One launch on `fixtures/checker-image.pdf` with
`PDFCER_DIAG_INVOKE=file.settings`, through the scripted pointer so it runs off
the desktop under `--no-input`. It opens the page, picks an answer other than
the normal one for each of the four questions and presses Save.

| # | assertion | what its failure means |
|---|---|---|
| 1 | a render finished, and the sandbox's `settings.txt` holds none of the four answers | the run could prove nothing, so it is refused rather than passed |
| 2 | `settings.heading.drawing` and each `settings.raster.<key>.<value>` are declared | the page or an answer is not offered |
| 3 | a `settings-saved` line follows Save | Save did nothing |
| 4 | `settings.txt` holds all four values picked | an answer does not reach the draft, or Save does not write it |
| 5 | a render finishes after Save | the open page keeps the picture drawn without the choices |

The difference in the picture is small by nature, so it is noted and not
judged. That each value reaches the renderer is held by the unit tests of
`pdfcer_gui_base::settings`; image export, raster print and OCR each have their
own.
