# `text::rotating` — pdfcer-gui-annots's part

Source: `crates/pdfcer-gui-annots/src/text/rotating.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/rotating.md`.

## Item notes

### `fn axis_lock_relaxed`

The engine commissioned this sentence by name, and its argument is the
whole reason the disclosure exists rather than the relaxation being silent:

> A `Linear` dimension locked to horizontal or vertical cannot stay locked
> through a rotation. We relax it to *aligned* and report
> `constraint_relaxed: true`. **Say so: an operator whose dimension silently
> stopped being axis-locked will find out later and blame something else.**

There were three options and two are wrong, which is worth carrying here
because the sentence has to sound like a *choice* rather than a failure:
**refusing** makes rotation impossible for the most common constrained
dimensions, which is most of a CAD drawing; **keeping** the constraint
leaves the drawn line and its own stated constraint disagreeing, which is
worse than either alone and invisible until something regenerates from the
constraint. Relaxing preserves exactly what is on the page.

**It says the measurement did not change**, in the same breath, and that
clause is doing real work. An operator told *"the constraint was relaxed"*
and nothing else will reasonably wonder whether the number moved too. It
cannot: a rotation preserves every distance, so the value is identical by
construction. Saying so here is the one place that fact belongs — a separate
disclosure asserting the number is unchanged would fire on every rotation
and invite a reader to look for a change that cannot exist.

# Vocabulary

"Straight across or straight up" rather than *horizontal/vertical
constraint*, and "follows the two points you picked" rather than *aligned*.
The operator set that lock by clicking a control; they did not name an
`AxisConstraint`.
