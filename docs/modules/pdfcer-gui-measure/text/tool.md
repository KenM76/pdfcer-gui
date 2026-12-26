# `text::tool` — pdfcer-gui-measure's part

Source: `crates/pdfcer-gui-measure/src/text/tool.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/tool.md`.

## Item notes

### `fn draw_into_label`

**Read-only here, and the button beside it is a route rather than a
picker.** A second group picker would be two copies of the one control that
decides where every ce dimension goes, which is precisely the duplication
this project has already been bitten by. The panel that owns it is one click
away and is the only place it can be changed.
