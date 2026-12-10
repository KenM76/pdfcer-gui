# Align and Distribute

Lines objects up, spaces them out, swaps and untangles them, and lays them in
a grid or a ring. `OPERATOR_REQUESTS.md` O263, O264 and O484.

The geometry, the panel and the icons are a clean-room implementation: written
from `docs/cleanroom/align/SPEC.md`, with no access to any other program's
source. `docs/cleanroom/align/NOTES-*.md` are the implementers' own notes.

## Where the code is

| Part | Place |
|---|---|
| Geometry: pure arithmetic on boxes and points | `crates/pdfcer-align` |
| The panel, its icons and wording, the on-canvas handles | `crates/pdfcer-gui-align` |
| Wiring: measuring the selection, committing through the engine | `crates/pdfcer-gui/src/panels/align.rs` and `panels/align/` |
| Commands and chords | `crates/pdfcer-gui/src/app/dispatch/aligning.rs` |

## Opening it

Edit ▸ Arrange ▸ *Align and Distribute*, or Ctrl+Shift+A. Ctrl+Alt+keypad
4/6/8/2/7/1/5 run left, right, top, bottom, centre across, centre down and
both, and the same seven are one-click buttons in Edit ▸ Arrange. They use the
panel's *match to* choice.

## The panel

One scrolling column of sections; the first two start open.

- **Line up** — thirteen buttons: edges, centres, beyond each edge, text
  starts and baselines. *Match to* the selection, the first or last picked,
  the biggest or smallest object, the page or the drawing; *as group* moves
  the selection as one piece. One object alone can match only the page or the
  drawing.
- **Space out** — equal spacing by edges, centres or gaps, and by text starts
  or baselines; a set gap may replace the even one.
- **Untangle** — separate overlapping objects, keeping given gaps; even out
  the spacing of neighbours.
- **Swap** — exchange places in the order picked, the stacking order or
  clockwise; scatter at random.
- **Grid** — rows and columns, order, cell position, matched sizes, set gaps
  or fitted.
- **Ring** — round an ellipse given by numbers or by a selected elliptical
  path; *turn to follow* rotates each object about its grip point.
- **Points** — in place of the object sections' first row while anchors are
  selected at the Node rung: level, plumb, and even spacing either way.
- **The handles switch** — nine handles on the selection box; one press lines
  the objects up that way. They draw over the resize grips while on.

## Rules

- One press is one engine command and one undo step.
- Directions are the operator's: boxes are measured in canvas space (y down,
  after page rotation) and the shifts are carried back to page space.
- A press that moves nothing, or cannot be done, writes no undo step and the
  panel says why. Objects it leaves out (other pages, a part whose drawing is
  also selected) are named in the panel.
- A button that cannot act is greyed, with the reason in its tooltip.

Driven by `align_left_moves_every_box_in_one_undo`.
