# `pdfcer-gui-ocrdialog` — the scan windows

File ▸ Straighten scans and File ▸ Enlarge scans (`dialogs::deskew`, one
window with a `ScanKind`), File ▸ Recognise text ([`ocr`](dialogs/ocr.md) with
`ocr_model`, `ocr_reading` and `ocr_phase`), File ▸ Remove OCR text
([`remove_ocr`](dialogs/remove_ocr.md)), the page-scope radios Recognise text
and Remove OCR text share ([`page_scope`](dialogs/page_scope.md)), and
`runlog`, the per-page log through which the application's scan interpreter
reports each turn to the window (`record`, `record_fold`, read back with
`outcomes` and `folded`; thread-local, keyed by run id).

## Placement

The crate sits beside `pdfcer-gui-ocr`, as `pdfcer-gui-signdialog` sits beside
`pdfcer-gui-sign`: the windows use base's document, action and prefs types and
its `ocrwidgets`, so putting them in the feature crate would cycle.

## What stays in the application

`pdfcer-gui` owns the dialog slots, the open guards and dispatch, and applies
what the windows queue: `Action::Deskew` (one per-page step), `Action::ApplyOcr`
and `Action::RemoveOcrLayers`, whose verbs are this crate's `deskew` and
`ocrlayers`, handed the app's funnel as `pdfcer_gui_funnel::Funnel`
(re-exported here as `funnel`). The windows are
re-exported at their `dialogs::` paths. Redact outside the region stays too,
because it draws `page_scope`; a redaction crate depending on this one would be
the wrong boundary.

## Host

`host::Host` is `{ words_answered, pick_words }`, the Recognise text word-list
picker: whether a scripted answer is waiting, and the answer or the native
picker. `pdfcer-gui` supplies it once as `dialogs::ocrhost::HOST` and passes it
to `ocr::open_for`. Deskew and Remove OCR text take no host.
