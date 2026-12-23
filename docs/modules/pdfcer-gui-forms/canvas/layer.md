# `pdfcer-gui-forms/canvas/layer` — the per-frame form layer

## Contract

`overlay(ui, doc, frame, gates, host, actions)` runs once per frame, after the
page rasters and before the gesture layer, in the same egui layer as the page
widgets, so the focused field's editor is topmost.

| Input | From | Meaning |
|---|---|---|
| `Frame` | `canvas::forms::overlay` (app) | Each laid-out page's index and `PageMapping`, and each drawn page's sensing `Response`. Built from `canvas::strip`'s per-frame views; the crate never sees the raster fields. |
| `Gates` | app, from the armed tool and mode | `authoring` (Edit), `fields` (pick filter row), `typing` (a text tool), `offered` (the tool fills, annotations shown, no fill refusal). The crate never names a canvas tool. |
| `Host` | `canvas::forms::HOST` (app) | `draw_grips`, the three field painters (`shade`, `target`, `spotlight`) and the selection-outline trace region. All live in the app's `canvas::overlay` with the other canvas painters. |

Output: `Action`s only. The layer reads `OpenDoc`; it never edits it.

## Order within a frame

1. `fields` off: settle the focus, drop a field selection, return.
2. `authoring && !typing`: Edit-mode selection (`selecting`): the seeded pick
   (`DIAG_SELECT_FIELD`), the click, the cursor, every field's box
   (`marks::authoring_boxes`), the selection outline and grips.
3. `!offered`: settle (commit, never discard) and return.
4. Filling: button looks (`looks`), Tab (`advance`), the wash and the
   spotlight (`marks`), the signature tags and hand-signature grips
   (`sigtags`, `sigadjust`), the focused editor, then the click and cursor.

The selection outline's grip set is `widgetturn::offer`, the same set
`canvas::pressing::grabbable` hit-tests, so painted and hit-tested grips agree.

## Why two hosts

`actions::Host` is the edit funnel a field verb reaches through `FieldDoc`.
This `Host` only paints. They are named at different sites (the action
dispatch and the canvas) and neither needs the other's fields.
