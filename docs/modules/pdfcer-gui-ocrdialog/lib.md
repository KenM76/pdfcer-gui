# `pdfcer-gui-ocrdialog` — the scan-repair windows

File ▸ Straighten scans and File ▸ Enlarge scans (`dialogs::deskew`, one
window with a `ScanKind`), the page-scope radios the Recognise text window
shares ([`page_scope`](dialogs/page_scope.md)), and `runlog`, the per-page log
through which the application's scan interpreter reports each turn to the
window (`record`, `record_fold`, read back with `outcomes` and `folded`;
thread-local, keyed by run id).

## Placement

The crate sits beside `pdfcer-gui-ocr`, as `pdfcer-gui-signdialog` sits beside
`pdfcer-gui-sign`: the windows use base's document, action and prefs types and
its `ocrwidgets` (the scan-enlarging widget), so putting them in the feature
crate would cycle.

## What stays in the application

`pdfcer-gui` owns the dialog slots, opens the window, and applies the per-page
steps the window queues (`app::actions::deskew`: it edits the open document).
Recognise text and Remove OCR text are still there. The windows are
re-exported at their `dialogs::` paths. The crate has no `Host`.
