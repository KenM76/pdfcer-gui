# `text::status` — textedit's share of the wording

Source: `crates/pdfcer-gui-textedit/src/text/status.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/status/card.md`.

## Item notes

### `fn text_style_used_standard_face`

There was no sentence for this because there was no outcome for it. This
shell asked for bold with `set_synthetic`, whose gate only ever looks at
faces **already on the page**; a page carrying nothing but `Helvetica` —
which is most CAD-exported title blocks, and pdfcer's own `rotated-text.pdf`
— has no bold resource, so the gate passed and the strokes were thickened.
`Helvetica-Bold` was a standard-14 name the whole time: every conforming
reader carries it, ISO 32000-1 §9.6.2.2 says it needs no font file, and
binding it is one new `/Font` resource of about sixty bytes.

So the operator was getting a **faked** weight on the commonest page in
their working set, five days after the engine shipped the rung that binds a
real one. The sentence says which of the two happened, because after this
change "pdfcer made it bold" has two very different meanings and only one of
them survives being printed at 1:1 on a plotter.

It names the growth explicitly. An operator whose file must stay small —
a drawing going to a portal with an upload cap — is entitled to know that
this route did not embed a typeface, and the alternative reading ("pdfcer
added a font to my file") is the one they would otherwise assume.

### `fn text_style_already_that_way`

# Not a refusal, and the distinction is the whole point

Bold and Italic are buttons that APPLY, not switches that reflect — there is
no "is this run bold" bit in a PDF, so a pressed-in toggle would be claiming
to have read a fact that is not recorded. Pressing Bold on a run already set
in `Times-Bold` is therefore an ordinary, expected gesture, and the engine
answers it by taking the ladder's zeroth rung and changing nothing.

Reported rather than silent, because "I pressed it and nothing happened"
is indistinguishable from a broken button. This sentence is the difference
between a control that did nothing and a control that had nothing to do.

### `fn text_style_faked_warning`

# Why this is a separate sentence rather than louder formatting

The engine already reports a synthesis in `FormatReport::disclosures`, and
under `Auto` that quiet report is the whole obligation. `Warn` exists for
the operator for whom *"a faked weight in the output is a problem worth
noticing at the moment it is created"* — a drawing that will be printed, a
document that will be handed on — and a disclosure they have to go looking
for does not serve them.

It is prose rather than an alarm colour because the edit **happened**.
Rule 4's shape holds: the text renders exactly as it will render when
saved, and the fact about it is said off-canvas.

### `fn text_style_multi`

# Why this sentence exists at all

`EditSession` has no undo-grouping verb, so restyling N runs is N entries in
the undo log and N presses of Ctrl+Z. That is a limit of the engine that the
operator meets through this shell, and an operator who presses Ctrl+Z once,
sees two thirds of their change still there and concludes undo is broken is
the exact outcome this sentence prevents.

Filed with the engine rather than worked around here — a shell-side coalesce
would work and would leave every other consumer with the same defect.
