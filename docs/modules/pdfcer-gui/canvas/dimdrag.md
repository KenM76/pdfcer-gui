# `canvas::dimdrag` — ce dimension grips, as the canvas reaches them

The drag arithmetic lives in `pdfcer_gui_measure::dimdrag` (see `docs/modules/pdfcer-gui-measure/dimdrag.md`), re-exported here whole. `intent` is the one app-side function: from the armed canvas tool and the live modifiers it answers `VertexIntent`; only the Points tool lets Ctrl add and Ctrl+Shift remove a corner, every other tool moves it. The crate's vertex frame takes that answer as a value.
