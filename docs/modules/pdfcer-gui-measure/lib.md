# `pdfcer-gui-measure` — the measure tools and ce dimensions

What the operator does with the Measure tab: arm a measure tool, pick points
or lines, see the preview, commit a ce dimension; then drag, regroup and
restyle the ce dimensions already on the page. pdf dimensions (CAD page
content) are never authored or altered here; the measure tools only snap to
their geometry.

## What lives here

| Module | Owns |
|---|---|
| `measure` | Every measure tool's pick, its state between frames, the snap resolution and the preview |
| `dimpreview`, `dimlabel` | The engine's bake of a ce dimension mid-drag, and its text as a grab target |
| `dimdrag`, `dimext` | The placement, corner and extension-line drags on a selected ce dimension |
| `dimension_groups` | The Dimension groups panel |
| `tooldim` | The measure tools' group and direction rows in Properties ▸ Tool options |
| `scale_dialog` | The Set-scale window |

The dimension override, part-row, tolerance and line-type editors are
`pdfcer-gui-properties`'s; this crate calls them and never copies them.

## The seams to the application

`pdfcer-gui` re-exports every module at its old path (`canvas::measure`,
`canvas::dimdrag`, `canvas::dimext`, `canvas::dimlabel`,
`canvas::dimpreview`, `panels::dimension_groups`,
`panels::properties::tooldim`, `dialogs::scale`) and keeps everything that
names the armed canvas tool, the gesture machine, the panel host or the
action dispatch. What would have reached back into the application arrives
as a value instead:

- **The armed measure kind** is an `Option<MeasureKind>` argument to
  `measure::finishable`, `measure::finish`, `measure::escape` and their
  circular twins. The application's `canvas::measure` wrappers of the same
  names read it from the canvas tool.
- **A drag's release** is `complete: bool` on `dimdrag::Frame`,
  `dimdrag::VertexFrame` and `dimext::Frame`, where the application has its
  gesture `Phase`.
- **A placement drag's travel** arrives already in page space
  (`dimdrag::Frame::delta`, points, y up); the application converts the
  canvas delta against the current page.
- **A corner drag's meaning** is `VertexFrame::intent`. Only the Points tool
  gives Ctrl and Ctrl+Shift their add and remove meanings, and the tool is
  the application's, so `canvas::dimdrag::intent` stays there.
- **Whether the Set-scale window is showing** depends on the Scale tool being
  armed; `scale_dialog::ScaleDialog::show` takes that as `out_on_page`.
- **The Dimension groups panel** is shown by the panel host with the
  document and the action queue; it holds no host type.

Test-only state planters (`measure::plant_linear_first_for_test`,
`measure::circular::plant_pick_for_test`) are public under the
`test-hooks` feature, which only `pdfcer-gui`'s dev-dependency turns on.
