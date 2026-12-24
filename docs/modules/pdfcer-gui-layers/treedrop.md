# `pdfcer_gui_layers::treedrop` — where a drag over a drawn tree would land, and its caret

The three-band split of a row, the bottom of a row's subtree and the
insertion line every reorderable tree paints. The Layers panel's drag and the
app's `panels::bookmarks::reorder` both read it; what a landing *means* is
each tree's own. The gesture's rationale (the conventional three bands, why
the middle band nests, why the lower caret sits at the subtree's end) is in
`docs/modules/pdfcer-gui/panels/bookmarks/reorder.md`.

## Item notes

### `const CARET_PTS`

`pdfcer_gui_pages`' `CARET_PTS` verbatim, and deliberately the same
number: the two are the same mark meaning the same thing on two surfaces of
one application, and a reorder caret that was thinner in one panel than the
other would read as a rendering artefact rather than as a deliberate mark.

### `const CARET_DIMMED`

`pdfcer_gui_pages`' `CARET_DIMMED`, for its stated reason: **dimmed,
not hidden.** Drawing no caret over a landing that would not move anything
cannot be told apart from the panel having stopped tracking the pointer —
and the no-op landing is where *every* drag begins, because a row starts out
hovering over itself.

### `const CARET_REFUSED`

Fainter than [`CARET_DIMMED`], and a third state rather than a reuse of
the second, because the two facts have different remedies. *"This changes
nothing"* is answered by letting go somewhere else at leisure; *"pdfcer will
not do this"* is answered by aiming outside the branch, and an operator who
reads the two marks as one will keep trying the same drop.

It is a ratio of the same theme colour rather than a second colour, which is
the rule `paint_caret` inherits from the pages grid: one colour with a
stated relationship beats two colours that have to be kept in step.

### `const EDGE_BAND`

A quarter each, leaving the middle **half** to `Into`. The asymmetry is
deliberate and is the conventional weighting: re-parenting is the gesture an
operator aims at a row, and reordering is the one they aim at a *boundary*,
which they do by moving toward the edge they can see. Equal thirds make the
nesting band harder to hit than the two it sits between, which is backwards.

### `fn the_row_splits_into_before_into_and_after`

The one piece of arithmetic the whole gesture rests on. Both plausible
errors are pinned: bands that are equal thirds — which makes the nesting
band, the one an operator aims *at a row*, harder to hit than the two
beside it — and an off-by-one at the boundary that would make a drop on
the exact midpoint mean something different from a drop a pixel away.

### `fn the_three_landings_are_distinguishable`

Each one paints a different caret and produces a different act on
release — a move, a silence, and a sentence — and two that compared
equal would make the release arm choose the wrong one of the three.

### `fn a_refused_landing_is_fainter_than_one_that_merely_does_nothing`

A build that dimmed a refusal and a no-op equally would give the
operator one mark for two facts with two different remedies — and they
would keep repeating the drop that pdfcer will never accept.

### `fn band_at`

Pure, and separated from everything that needs a `Ui` so the boundary
arithmetic — the part with something to get wrong — is testable. A zero- or
negative-height rect answers [`Band::Into`]: a row with no height cannot
have an edge, and answering *"the middle"* keeps the caret on the row the
pointer is over rather than inventing a boundary.

### `enum Landing`

# Why "changes nothing" and "would be refused" are separate

They have different remedies and, on release, they do different things.

A no-op is the operator asking for the state they are already in. The honest
response is to raise nothing and say nothing: the dimmed caret already said
so **before** the press, which is this panel's whole posture, and
`pdfcer_gui_pages`' release makes the identical call for its own
no-op. Raising it anyway would put *"nothing changed"* in the status bar for
a gesture the panel had already declined to promise anything about, evicting
a real disclosure to do it.

A refusal is the operator asking for something pdfcer will not do, and **a
refusal must be a sentence, never a silence** — they will otherwise read it
as *"the drag did not register"* or, worse, as the move having succeeded
somewhere they cannot see, which is a real state this feature can produce.
So it **is** raised, the engine refuses it by name
(`EditError::OutlineMoveIntoOwnSubtree`), and
`pdfcer_gui::app::actions::bookmarks` words it (for a layer, the layer verbs
do). The reorder module's `settle` note says why the sentence comes from
there and not from here.
