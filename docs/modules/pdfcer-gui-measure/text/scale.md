# `text::scale` — pdfcer-gui-measure's part

Source: `crates/pdfcer-gui-measure/src/text/scale.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/scale.md`.

## Item notes

### `fn the_default_number_style_is_worded_as_a_choice`

"Whatever suits the unit" is a thing an operator can decide they want.
An empty string, or "Default", is a row that looks like a missing value
— and this one is the row most operators will leave selected.

### `fn the_fraction_styles_show_the_fraction`

The operator's ask was to be able to read `55 5/8"` rather than
`55.63"`. A picker offering "eighths" without showing `1/8` makes them
translate in their head at the moment they are trying to match a
drawing.

### `fn ratio_only_note`

**This string used to say the other path could not be armed at all**, and
it was accurate until 2026-08-17: *"needs a reference line drawn on the
page, which this build cannot arm yet."* That was exactly the gap the
operator reported — *"still missing the feature where we set the scale by
selecting two lines or points and defining what that distance
represents"* — and the gesture exists now.

Kept as a sentence rather than deleted, because a cold dialog really does
have only one path that can produce a scale: no line is drawn yet. What
changed is that it points at the button instead of apologising for an
absence.

### `fn current_scale`

The operator's report was that the window *"does not show me the scale that
is already set"*. This is the half of the answer he can read; the other
half is that the entry controls are now seeded from it, so the live preview
under them reads the same number back (see
`pdfcer_gui_canvas::measure::scale::ScaleEntryFields::for_group`).

Deliberately phrased as a statement of fact about the document and not as
a warning. The scale that is set is not a problem, it is the context; a
window that greeted an operator with a caution every time they opened it
would be the nagging the ribbon spec forbids, and he has said as much about
the old GUI by name.

The `phrase` argument comes from
[`crate::text::dimension_groups::scale_phrase`] rather than being formatted
here, so this window and the Manage-groups panel cannot come to describe
the same group's scale in two different ways -- including the `NeverSet`
arm, which that function renders as the engine's own
`NO_SCALE_DISCLOSURE` verbatim because a shell is not permitted to
paraphrase it.

### `fn fraction_name`

The `None` entry is a **real choice**, not an absence, and its wording
says so. It is what an operator who never opens this control gets, and the
field stores `Option<FractionMode>` rather than re-deriving from the unit
precisely so that an explicit choice survives a unit change — somebody who
asked for eighths does not want them silently reverted by switching from
inches to feet.

The fraction entries say `1/8` rather than "eighths" because that is how a
drawing writes it, and matching the drawing's own notation is the whole
reason this control exists — the operator's ask was *"also want to be able
to choose the units and display type - rounding, fraction, etc."*, made
after a drawing dimensioned in inches always read `55.63"` and could never
read `55 5/8"`.

### `fn calibrate_button`

Not "Calibrate". That is a word from our side of the fence — it names
the operation rather than the action — and an operator scanning this
window is looking for a way to avoid computing a ratio. This says what the
click does.

### `fn calibrate_note`

Names the case it saves the operator from — working the ratio out by hand —
because a button whose advantage is unstated reads as a longer route to the
same place.

### `fn calibrated_note`

The number is shown, and that is a disclosure rather than decoration.
It is the half of the equation pdfcer contributed, and an operator checking
their work needs to see that pdfcer measured the line they meant to pick —
a snap that landed on the wrong endpoint is visible here and nowhere else
once the dialog is up.

Points, because that is the unit the measurement is in and inventing a
friendlier one would mean picking a scale, which is the thing not yet
known.

### `fn real_length_hint_long`

The grammar lives in `pdfcer_dimension::parse_length` and is shared
with the CLI, so this describes it rather than defining it — two
descriptions of one grammar is how the GUI and the CLI come to disagree
about what `55 5/8"` means.
