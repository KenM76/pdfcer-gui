# `canvas::fit` — **where the view goes when the viewport changes, or a fit
is pressed**

**The subject widened on 2026-08-31** (`OPERATOR_REQUESTS.md` O78) and
the old title — *"spending a fit command's request to place the view"* — is
kept above the new one because the widening is the finding.

The operator:

> *"when I change the size of the canvas window, whatever area was centered
> in the current canvas should stay centered, and unless I have manually
> changed the zoom after clicking one of the preset options, the pdf should
> maintain whichever option was selected."*

## Preserving the centre SUBSUMES a fit's re-placement


On an axis a fit **pins**, the page is by construction no larger than the
viewport, so `margin = (v − d) / 2`, and holding the page's own centre at
the viewport centre gives
`(v − d)/2 + 0.5·d − v/2 = 0` — **exactly** what
[`pdfcer_gui_canvas::geometry::fit_placement_offset`] returns for a pinned
axis. So a fit-page document nobody has panned is re-centred by the general
rule for free, and `centring_agrees_with_the_pinned_fit_answer` pins that
equality so deleting the old path cannot silently change what Fit page
does.


## The original subject, unchanged below this line

# `canvas::fit` — spending a fit command's request to place the view

## The request


> *"If I press the Fit width or fit page button the view should center to
> the width as well or center the page."*

## Why a fit is now a position as well as a scale

Before O23's pasteboard a page no larger than the viewport had nowhere to
be except the middle, so *fit* and *centred* were the same act and the
button never had to choose between them. The pasteboard added a whole
viewport of slack on every side — deliberately, so any corner of the page
can be brought to any point of the screen — and with it the state the
operator is reporting: **the scale is right and the page is not on
screen.**

## The two-frame handshake, and why it is the same one the zoom anchor uses

`Action::Fit` cannot place the view itself: the re-fitted zoom is computed
by `ViewState::apply_fit` from a viewport the action funnel cannot see, so
the page's new drawn size is not known until the canvas next runs. So the
action records the request on [`crate::app::state::OpenDoc::fit_placement`]
and this module spends it on the following frame, by which time
`apply_fit` has run near the top of `show_in` and `current_display` is the
page's **new** size.

That is exactly the shape [`pdfcer_gui_canvas::zoom`]'s anchor uses, for
exactly the same reason, and the resemblance is not a coincidence worth
collapsing: an anchor says *"hold this page point where it is"* and a fit
says *"decide where the page goes"*, which on a pinned axis is the
statement that there is no previous position worth holding.

## Where the rules live, and why not here

* *Which axes does this mode pin?* — [`crate::viewer::FitMode::pinned_axes`],
  beside `fit_scale`, because the two are one decision: an axis is pinned
  exactly when the fit has just decided its extent.
* *What offset does a pinned or unpinned axis get?* —
  [`pdfcer_gui_canvas::geometry::fit_placement_offset`], beside the other
  offset solves and the `margin` term whose definition makes the pinned
  answer a single constant.

This file is the **frame plumbing** between them: read where the view is
now, ask the two rules, hand back an offset. Keeping it separate is what
stops either rule being restated in `canvas::show`.

## Item notes

### `const RESIZE_FLOOR_PT`

# Why half a point, and why the comparison is STRICTLY greater

The worst jitter measured is exactly 0.5 pt (`444.0` → `444.5` in the
driven trace), so `>=` would have let that one frame through — the first
test below was written with that value in its series and went red on `>=`
before the operator ever could. Smaller than any resize an operator can
make: a dock splitter moves in whole
points, a window edge in whole physical pixels, and a panel collapse by
its whole width. Nothing an operator does lands in the gap. It is a
**floor**, not a tolerance on the placement arithmetic — once the gate
opens the placement is exact.

### `fn settled`

Every resize test below is about a document that has been on screen for
a while and is *then* resized — a dock drag, a window edge, a panel
collapsing. That world has a canvas-frame count well past
[`pdfcer_gui_canvas::offset::SEED_FRAME`], and the resize arm declines
outright below it (see the guard).

Spelled as its own call in each test rather than folded into
[`place_at`], deliberately. Folding it in would make every test in this
module unable to observe the guard at all, and
[`the_resize_arm_declines_until_the_seed_has_placed_the_view`] — the
test that exists *because* the guard was missing — would be testing a
world the helper had already made impossible.

### `fn the_resize_arm_declines_until_the_seed_has_placed_the_view`

A freshly opened document reaches its second canvas frame with a
`before` frame available — `zoom::remember_frame` ran on frame 0 the
moment O186's narrower pasteboard let a sliver of sheet be drawn — and
with a viewport that differs from frame 0's, because the canvas's
scroll bars have just become solid. Both of the resize arm's original
preconditions are therefore met on the one frame the open-seed arm owns.

The arm must decline anyway. The "centre" it would preserve is
`before.offset`, which on an unplaced frame is the `ScrollArea`'s own
default `(0, 0)` — the top-left corner of the pasteboard, a whole
viewport above and left of the page. Preserving it parks the document
off the bottom-right corner of the canvas, and because the seed is a
one-shot keyed on a single frame index, nothing ever places it again.

⚠ The two asserts are deliberately a pair. The first is the guard; the
second is what makes the guard non-vacuous, by showing that the very
same call with the document one frame further on *does* place. Without
it a future change that made this arm decline for an unrelated reason
would leave a green test asserting nothing.

### `enum Placed`

The operator:

> *"fit page when in 2 pages side by side views should fit the two side by
> side pages onto the canvas - right now it snaps to fitting one."*

## Why a returned offset now has to say what it is measured against

The fit's **scale** has been row-aware since facing modes shipped —
[`crate::viewer::strip::Strip::row_extent`] says so in its own doc,
*"fitting one page of a spread would leave the other half off screen"*. The
fit's **placement** was not: the offset came back as a *page*-local number
and `canvas::offset` converted it through the acting page's rect. So a
spread was scaled to fit two pages and then positioned as though it were
one, and half of it sat off the canvas.

The general lesson, which is the part worth carrying to the next feature:
**when a rule about SCALE learns about a new layout unit and the matching
rule about PLACEMENT does not, the symptom presents as the scale being
wrong.** The operator reported a fit that "snaps to fitting one page"; the
scale was already correct.

## Why an enum rather than always returning row-local

Because the two arms below genuinely want different units, and collapsing
them would be a silent behaviour change on the arm that is not about O177:

* [`Self::Row`] — a **pressed fit** and a **page-display recentre**. Both
  are the operator saying *"put the thing I am looking at in the middle"*,
  and under a facing mode the thing they are looking at is the spread.
* [`Self::Page`] — the **resize** arm, which preserves whatever was in the
  middle across a viewport change. It must stay page-based, and that is a
  theorem rather than a preference: when the unit fits the viewport at both
  ends, `margin = (v - d)/2`, so [`geometry::centred_frac`] reduces to
  `u = off/d + 0.5` and [`geometry::offset_holding_anchor_at`] to
  `off' = off*d'/d`. The gap between the row's centre and the page's centre
  scales with the zoom by exactly the same factor, so row-centring is
  preserved **exactly** by the page-based rule. Teaching this arm about rows
  would buy nothing and would cost `CanvasFrame` a row field it has no other
  use for — its reason to exist is the zoom anchor, which genuinely wants
  the page.

### `fn placement`

The request is **taken** whatever happens — including on a frame at the
deep-zoom tier, and on one where something else wins the scroll offset. A
request left pending would fire on whatever frame the caller's chain next
reached it, which the operator experiences as the view jumping for a button
they pressed some seconds ago. That is the failure mode `zoom::consume_anchor`'s
own `Drop` step exists to prevent, and it is prevented here the same way.

# Arguments
