# `canvas::measure` — the measure tools, as the canvas reaches them

The tools live in `pdfcer_gui_measure::measure` (see `docs/modules/pdfcer-gui-measure/measure/`), re-exported here whole so `pdfcer_gui_canvas::measure::*` paths still resolve. This file adds three app-side wrappers that read the armed canvas tool and pass its `MeasureKind` into the crate: `finishable`, `finish` and `escape`. `scale_armed` reports whether the Set-scale pick is armed, the Set-scale dialog's `out_on_page`.
