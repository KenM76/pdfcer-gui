# `pdfcer_gui_textedit::props` — the Properties panel's text sections

The sections of the Properties panel that read the text editor: the selected
text's style (`text`, with `text::style`'s bold and italic forecasts), the
clicked text object's ink (`textobject`), and the offers that follow a refused
text edit (`refusedchar`, `installedletter`, `workaround`).

## Contract

- Each section draws into the `Ui` it is handed and pushes `Action`s; none
  edits the document. Every edit goes through the application's funnel when
  `pdfcer-gui` drains the actions.
- `text::section` takes a `text::Host`. Its one pointer, `restyle_or_runs`, is
  the application's Format verb, so a change made here and one made on the
  ribbon's Font group act on the same runs.
- `pdfcer-gui`'s `panels::properties` re-exports each module at its old path
  and orders the sections in the panel body.

The crate sits above `pdfcer-gui-properties` (the face chooser, the opacity
and spacing rows) and `pdfcer-gui-objects` (the object kind `operand` reads),
which is why these sections live here and not there: `pdfcer-gui-properties`
is beneath this crate.

`text`, `textobject` and `refusedchar` are `pub` because
`pdfcer-gui`'s `crate::panels::PanelsState` holds their drafts and state: each
read-back costs a provenance extraction, so it is stamped and kept rather than
re-taken every frame.
