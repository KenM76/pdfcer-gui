# `ui-verify/checks/shift_constrains`

`shift_constrains_a_resize` — **a corner keeps its proportions and Shift
frees it**, driven end to end, and proved by the *difference* between two
drags in one process.

# What this is for

A corner drag keeps the shape's proportions unless Shift is held, which
stretches it freely (O469, the operator's rule; `pdfcer-gui-base/constrain.md`
argues it). An edge drag is the reverse and is not driven here.

# Why this is a PAIR of drags and not one

The only trustworthy oracle for a constraint is a **comparison**: a single
corner drag reporting `sx == sy` could be a lucky diagonal. The check drags
**deliberately lopsided** — far on x, barely on y, as fractions of the
selection box's own extents — twice from the south-east grip, with an undo
between them, and asserts:

| | assertion | what a wrong build does |
|---|---|---|
| 1 | with Shift: `sx` and `sy` differ materially | if they do not, Shift did not free the corner or the drag missed the grip, and the check SKIPS — a square control cannot discriminate |
| 2 | unmodified: `sx == sy` | a build with the old free-corner default reproduces run 1's unequal pair |
| 3 | unmodified: the kept factor is the **dominant** one | a build that averaged, or kept `sy`, passes 2 and fails here |
| 4 | a `constrain lock=Free` line was traced | Shift freed the corner and the operator was told |

## "Dominant" means RELATIVE travel

`aspect` keeps the factor further from unity, and
`canvas::constrain`'s header derives why that metric *is* relative
travel: `factors` computes `s = 1 + d/extent`, so `|s − 1|` is the travel
expressed as a fraction of the box's own extent on that axis. **Dominance is
therefore a property of the drag AND the shape together, never of the drag
alone.**

So the travel is a fraction of the shape, and the premise assertion 3 rests
on is true by construction on any fixture.

# Why the trace and not the pixels

This project's standing rule is that *a trace can say the verb ran and
cannot say the screen changed*, and that every layout, repaint or clipping
defect has exactly one oracle: a rendered screenshot.

This is not a layout defect. What is being asserted is **arithmetic that
reaches the engine** — `resize-commit` carries the two factors and
`move-nodes` proves they became an edit — and a screenshot could not
distinguish `sx=1.42, sy=1.42` from `sx=1.42, sy=1.39` on any shape an
operator would draw. A capture is nonetheless attached on the failure
branch, because the one thing this check cannot see is whether the *caption*
rendered, and a human reading a failure will want to look.

# What it does NOT cover, said rather than implied

The three axis-locked drags — a move, a perimeter vertex and a Bézier
handle — are not driven here. They share `constrain::axis` with this one and
it is unit-tested, but *sharing a function is not the same as reaching it*,
and this project has shipped three features whose parts were all correct and
whose join was unobserved. Named as a gap in `OPERATOR_REQUESTS.md` O14
rather than left to be discovered.

## Item notes

### `const DRAG_X_OF_SHAPE`

Deliberately far more than [`DRAG_Y_OF_SHAPE`]. See the module header: a
lopsided travel is what makes assertions 1 and 3 able to fail.


To make `sx` dominate by construction, on any shape, the x travel must be a
larger fraction of the box's **width** than the y travel is of its
**height**: `0.25` against `0.04` is a 6.25 : 1 margin in the space that
decides. A uniform zoom inflation scales both factors by one constant, which
cannot change which is further from unity.

### `const DRAG_Y_OF_SHAPE`

Small on purpose, and allowed to round to zero screen pixels on a short
box: `factors` answers `sy = 1.0` for a zero-travel axis, `aspect` can never
keep a factor at unity, and assertion 1's discrimination guard compares the
pair rather than requiring both to move. A y travel that vanishes therefore
makes this check *sharper*, not blind — which is why there is no pixel floor
underneath it to drag the constant back into the screen's space.

### `const MIN_DISCRIMINATION`

Below this the Shift drag is effectively square, assertion 2 could pass by luck,
and the honest outcome is SKIP. Chosen as five per cent because the intended
travel is 6.25:1 **in the operand's space**, so anything close to square
means the drag did not reach the grip at all — a fact about the fixture and
the harness, not about the build.

### `fn one_drag`

The grip is re-located from the selection outline **on every call**, not
cached: the first drag changes the object's extent, so a cached corner would
aim the second drag at the interior — which is a MOVE, and would produce no
`resize-commit` at all.

`Ok(Err(String))` is a check failure with its sentence already written;
`Err` is a skip.
