# `pdfcer-gui-colourpick` — the controls that choose a document colour

- `colourpick` — the shared picker: a swatch, and a popup with one tab per
  device space the target accepts.
- `swatch` — the control over one form-box `/MK` colour key, which has states
  that are not a colour.
- `mkcolour` — the labelled row that reads such a key, used before placement
  and after it.
- `text` — their wording.

The colour type is `pdfcer_gui_base::ink::Ink`. A crate that only reads or
draws a colour uses that and does not depend on this one.
