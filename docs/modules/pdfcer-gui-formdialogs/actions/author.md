# `pdfcer-gui-formdialogs/actions/author`

## Item notes

### `fn author`

The single narrowing point between this shell's one `Draft` and
`pdfcer-core`'s five spec types — see `pdfcer_gui_base::formdraft`'s
header for why the shell holds one struct and the engine five. Every field
a kind does not have is simply not read here, which is what makes that
asymmetry cost one `match` instead of five dialogs.

## The tooltip is the whole reason this verb was thought impossible

`TooltipChoice` has three states and the default is `Undecided`, which every
one of these five verbs **refuses**: an interactive control owes a screen
reader a name, and the engine will not invent one silently. That refusal
reads like a structural gate blocking the feature; it is not one. It is a
required field of the dialog above.

So an empty tooltip becomes `TooltipChoice::Declined` rather than being left
`Undecided`. The two are not the same and the difference is the point:
`Declined` is the operator saying *"this control needs no name"*, which is a
decision and is sometimes correct — a decorative button beside a labelled
one. `Undecided` is nobody having been asked.

## Rule 4 — the outcome is disclosed, off-canvas, in full

`FieldAuthorOutcome` carries four things the operator **cannot see on the
page**, and the one that matters most is `merged`: a name that matches an
existing field makes this widget a second *view* of that field, so typing in
one changes the other. Nothing about the rendered page says so, and a
screenshot of it would be identical either way. That is precisely the half
of rule 4 that survives decision 059 — *render normally; report separately* —
so every flag the engine raises becomes a status line and none of them
becomes a mark on the canvas.

## Authoring's refusals (`Host::decline` in `author`)

Called from `pdfcer_gui_formdialogs::actions::author`, inside the funnel's
closure, exactly as `adopt` records and for the same reason: the
arm holding the session is the one that can tell which refusal happened.

### Why a decline and not a `record_note`

`pdfcer_gui_base::editdisclosure::record_note` is the channel for a sentence the shell
produces on its own before any verb runs. A note reports something that
**happened**; this reports that nothing did. The funnel's floor
(`decline::floor`) exists precisely to word a refusal no verb claimed, and
its contract is that a verb recording from inside the closure **speaks
first** and the floor yields to it — so using the note channel here would
put a specific sentence in one slot while the floor put a generic one in
the other, for a single gesture.


## Inside `author`

### The draft, as the engine takes it

- **No pre-check of the dotted-name rule.** The engine's refusal is read
  after the verb instead. A duplicate model of somebody else's rule drifts
  away from it silently.
- **An empty tooltip is `TooltipChoice::Declined`, not undecided.** That one
  line is the difference between the feature and the blocker the header
  describes.
- **A zero border width is how PDF spells "no border"**, so the choice
  travels as a number rather than as a second boolean that could disagree
  with it.
- **The two `/MK` colours (`WidgetChrome`) go to every kind identically.**
  One value reaches both the widget's dictionary and its appearance stream,
  which is why the engine models them as one struct: a push button whose
  `/MK` said DeviceRGB while its artwork drew DeviceGray was harmless for
  months and expensive the moment something derived one from the other.
  `None` in either component writes no key, so an untouched draft authors
  the bytes it always did.
- **Comb is gated on `Draft::comb_ok`**, so the dialog's rule and the
  authored field cannot disagree: comb divides the width into `max_len`
  cells, and without a maximum there is nothing to divide by.
- **Radio `no_toggle_to_off` and `radios_in_unison` stay at the engine's
  defaults.** They are properties of a group, not of the widget being
  placed; offering them per widget would let two members of one group carry
  contradictory answers. They belong to a group editor.
- **A choice option's export value and display text are the same**
  (`ChoiceOption::plain`). They differ only when a form is submitted to a
  system that wants a code rather than a label, a second column this dialog
  does not offer and must not guess at.
- **`fqn` is the trimmed name.** `add_*` places a top-level field, so there
  is no parent to prefix; a nested field cannot arise from this dialog.

### The push button's second verb

Creation authors an **inert** button, deliberately: `pdfcer-core`'s decision
009 posture A says a button must not gain behaviour as a side effect of
being drawn, and no field of `NewPushButton` carries one. Giving it an
action is the separate verb `set_button_action`, which `button` calls.

- **Written only when an action was chosen.** The default is `Nothing`,
  whose `to_core` is `None`; calling `set_button_action(name, None)` on a
  button that never had one would be an undo entry for an act that did not
  happen.
- **Two commands, one undo entry.** `coalesce_last(2, AddFormField)` runs
  immediately after the second verb, the only safe moment because nothing
  says which commands are ours. Its return is checked: `false` means every
  change applied and only the grouping failed (a short stack), which is
  disclosed with `buttonaction::two_undo_entries`, never retried or ignored.
  `count` is exactly the two commands just pushed; miscounting would fold an
  unrelated earlier edit in with nothing to detect it. The label names the
  gesture (the operator drew a field), not the last verb, which is why there
  is no `AddPushButton` kind.
- **`button-action-applied` is the driven check's only oracle.** The button
  is drawn identically whether or not `/A` was written (rule 4 working
  correctly), so a screenshot cannot tell. `replaced` is carried because it
  names what was destroyed, including a script pdfcer will not write back.
- **A refused action is said, not swallowed.** The button is placed and the
  action is not; silence would be the defect this feature removes (a button
  that looks right and does nothing) by another door. The engine's words
  are carried because they name the condition. The closure's own `Result`
  reports the first verb, so this travels out in `After::refused` and is
  recorded as a note after the funnel committed, keyed on the epoch it just
  bumped. Rule 4: nothing on the canvas marks the button as behaviourless.

### The engine's refusal, worded with the name the engine found

`correctable` maps an `EditError` to the decline that says what the operator
can do; the one an `add_*` verb raises today is `FieldPathCrossesTerminal`,
which carries the fully qualified name of the field in the way. It is
recorded from inside the closure because the funnel's floor yields to a
recorder that fired there; recording afterwards would be a second sentence
for one gesture, in the wrong order. Not a `record_note`: a note reports
something that happened, and the engine refuses before it stages a byte.
The wildcard inside `correctable` keeps this safe as the engine grows: an
unclaimed refusal reaches the trace in the engine's words and the bar in
the floor's.

### Select what was just placed (O53)

Every program in this class leaves a newly drawn object selected (Acrobat,
Word, PowerPoint, Visio, Illustrator); they disagree only about whether the
tool stays armed, which `dialogs::formfield` settles. With the field
selected the grips are already there, which answers the report *"I can't
select it on the canvas to move or resize"*. The selection is set only when
the epoch moved, which the funnel does on success alone. Widget 0, because a
field authored here has exactly one.
