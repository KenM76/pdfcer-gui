# `pdfcer_gui_printdialog::prepress` — the prepress windows

One window per `Kind`: Fix hairlines, Flatten transparency, Convert colours, Convert to PDF/X and Ink Manager. A command id opens its kind (`Kind::of_command`); each kind has its own viewport key, so two kinds can be open together, and every trace region is suffixed `.{kind}` for the same reason.

## Contract

- **Scope.** Hairlines, Flatten and Colours offer the shared `PageScope` (as Recognise text does). PDF/X and the Ink Manager act on the whole file and show none (`Kind::scoped`).
- **Apply** pushes `Action::Prepress` with a fresh run number and the window stays open. The handler (`prepress::apply`, through the application's funnel) runs the engine verb as one undo step and parks a `PrepressNote` carrying that run on the document; the window shows the note matching its own run: what changed, what could not, every disclosure. Nothing is drawn on the canvas.
- **Document-scoped.** The window closes when the document serial it was opened on is no longer the open one.
- **Greyed Apply** states its reason in the window: `ColourForm::blocked` and `InkForm::blocked` return the sentence.
- Traces `prepress-asked verb= run= pages=` on Apply and `prepress-shown run= refused=` when the note arrives.

## Parts

- `colour.md`: destination and options for Convert colours and Convert to PDF/X.
- `inks.md`: the Ink Manager's list and per-ink choices.

Hairlines (minimum width, default 0.25 pt) and Flatten (`FlattenOptions`, resolution) draw their few options in `mod.rs` itself.
