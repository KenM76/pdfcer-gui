# `pdfcer-gui-base/text/scale`

## Item notes

### `fn the_intro_says_the_numbers_currently_measure_the_paper`

The sentence this whole window exists to deliver. An operator who has
placed dimensions and read numbers has been given plausible answers to
a question they did not ask, and this is where they find out. A test
rather than a convention, because the natural edit when an intro reads
long is to cut its first clause.

### `fn every_unit_is_named_distinctly`

A picker with two identically-labelled rows is a picker whose choice is
a coin toss.


⇒ **A completeness test that carries its own copy of the set is
testing the copy.** It reads `Unit::all()` now, which is the same list
the three unit dropdowns read, so the test and the product cannot
disagree about what the set is.

### `fn the_commit_button_names_what_it_does`

It re-propagates every member's appearance, so dimensions already on the
page change. "OK" would be a button whose blast radius the operator has
to have read the intro to know.

### `fn intro`

**The most important sentence in this window**, and it is a disclosure
rather than an instruction: it says what the numbers mean *right now*.

A fresh group's scale is the tri-state's *never-set* value, so every label
a dimension tool has placed reads in PDF points — a measurement of the
**paper**, not of the thing drawn on it. An operator who has placed
dimensions and read numbers has been given plausible answers to a question
they did not ask, which is worse than no answer, and this is where they find
that out.

### `fn ratio_separator`

A catalog entry rather than a literal for the reason the settings window's
degree sign is one: the ui-strings gate looks for exactly this, and a
translator must be able to see that a separator exists — several languages
write a scale with something other than a colon.

### `fn group_label`

# Why the window needs one at all

The operator's report was *"there is no group dropdown"*, and the reason it
is a defect rather than a missing convenience is that this window changes
**one** group's scale and never said which. It was opened either from the
ribbon (the group being drawn into) or from the Manage-groups panel's *Set
scale...* button (the row that was selected), and those are frequently
different groups -- inspecting a detail group's settings while still
drawing into the plan group is an ordinary thing to want, and the panel
keeps the two deliberately separate for that reason. So a window with no
name on it could be, and sometimes was, aimed somewhere the operator was
not looking.

"Set the scale of" rather than "Group", because the row then reads as a
sentence with the picker as its object, and the one thing the operator must
not have to infer is which drawing this number lands on.

### `fn unit_name`

Full names rather than `Unit::abbrev`'s two letters. The abbreviation is
right on a *dimension label*, where space is scarce and the reader already
knows what they are looking at; it is wrong in a picker, where the reader is
choosing and `in` versus `ft` is two characters apart in a list they are
scanning once.

# Exhaustive, deliberately — and this is the one place that is safe

`pdfcer_dimension::Unit` is **not** `#[non_exhaustive]`, unlike most
of the engine's public enums, so a variant added there is a compile error
here rather than a silently unnamed row in a picker.


Contrast `crate::text::settings::theme_preset_label`, which *does* carry a
catch-all, because `egui_shell::theme::Preset` IS `#[non_exhaustive]` — the
whole point of the shell crate is that another application may ship presets
pdfcer has never heard of. The two are opposite situations and get opposite
treatment; neither is a style preference.

### `fn preview`

Takes the engine's own `ratio_label` rather than formatting the scale
here. `ScalePreview::ratio_label` is documented as the `/R`-style label —
`1:100`, or `25 ft = 42.3 pt` — and it is DISPLAY-ONLY, which is exactly
what this line is. Formatting a scale in the GUI would be a second
implementation of a string the engine already produces, and the two would
eventually disagree about rounding on a number the operator is checking.

### `fn degenerate`

Reachable by typing a zero into either side of the ratio. Worded as what is
wrong rather than as "invalid", because the operator can see the fields and
the useful half is which one pdfcer could not use.

### `fn accept`

**"Set scale", not "OK".** The button says what it does, because what it
does is larger than it looks: it re-propagates every member's appearance,
so dimensions already on the page change. An "OK" would be a button whose
blast radius the operator has to have read the intro to know.
