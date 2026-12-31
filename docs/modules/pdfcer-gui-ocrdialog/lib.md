# `pdfcer-gui-ocrdialog` — the OCR windows

File ▸ Recognise text ([`ocr`](dialogs/ocr.md) with
`ocr_model`, `ocr_reading` and `ocr_phase`), File ▸ Remove OCR text
([`remove_ocr`](dialogs/remove_ocr.md)) and Manage OCR models
([`ocr_models`](dialogs/ocr_models.md)). Straighten and Enlarge scans are
`pdfcer-gui-deskew`.

## Placement

The crate sits beside `pdfcer-gui-ocr`, as `pdfcer-gui-signdialog` sits beside
`pdfcer-gui-sign`: the windows use base's document, action and prefs types and
its `ocrwidgets`, so putting them in the feature crate would cycle.

## What stays in the application

`pdfcer-gui` owns the dialog slots, the open guards and dispatch, and applies
what the windows queue: `Action::ApplyOcr` and `Action::RemoveOcrLayers`, whose
verbs are this crate's `ocrlayers`, handed the app's funnel as `pdfcer_gui_funnel::Funnel`
(re-exported here as `funnel`). The windows are
re-exported at their `dialogs::` paths.

## Host

`host::Host` is `{ words_answered, pick_words }`, the Recognise text word-list
picker: whether a scripted answer is waiting, and the answer or the native
picker. `pdfcer-gui` supplies it once as `dialogs::ocrhost::HOST` and passes it
to `ocr::open_for`. Remove OCR text takes no host.
