# `pdfcer-gui-deskew` — Straighten scans and Enlarge scans

One window (`dialog`) runs either `ScanKind`; the verb behind it is `run`, and
`runlog` is the per-page log through which `run` reports each turn to the
window (`record`, `record_fold`, read back with `outcomes` and `folded`;
thread-local, keyed by run id).

`pdfcer-gui` owns the window's slot, the open guard and dispatch. It applies
`Action::Deskew`, one per-page step, by calling `run::apply` with its funnel as
`pdfcer_gui_funnel::Funnel`. The window takes no host.

The crate draws Recognise text's factor and kernel controls
(`pdfcer_gui_ocr::widgets::upscale`) and page picker (`pdfcer-gui-pagescope`),
and never depends on the OCR windows.
