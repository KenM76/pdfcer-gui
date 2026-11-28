# `ui-verify/checks/cross_window_comment`

`a_comment_copied_in_one_window_pastes_as_a_comment_in_another` — two
pdfcer-gui processes, off the desktop and driven through `ScriptedPointer`,
sharing one `PDFCER_DIAG_CLIPBOARD_DIR`, as `cross_window_paste` runs.

## Steps

1. The source opens a copy of `fixtures/annots-with-everything.pdf`, the target
   a copy of `fixtures/four-pages.pdf`.
2. Source, in Edit: click the `/Text` note at (370, 670), which must trace
   `annot-select`, then Edit ▸ Copy. Its `clipboard-copy` line must carry an
   `annots=` above 0.
3. Target, in Edit: Paste. It must trace `clip-adopted` and
   `paste-objects-applied`, and the adoption's `annots=` must equal the copy's.

## Oracle

The adoption decodes the bytes the source placed under the private format, so
its `annots=` counts what crossed between the windows, not what the source
meant to send.

## Scope

Copy, not Copy as vector. Copy as vector serves other applications and
renders through `ObjectClip::to_pdf`, which leaves annotations out; and the
canvas never holds page content and comments in one selection, so a comment
selection reaches Copy as vector only as its whole-page fallback.
