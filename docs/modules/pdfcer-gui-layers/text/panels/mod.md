# `text::panels` — the Layers panel's wording

Source: `crates/pdfcer-gui-layers/src/text/panels/mod.rs`. The posture these strings share, and the
shared panel strings, are in `docs/modules/pdfcer-gui-base/text/panels/mod.md`.

## Item notes

### `fn the_reset_control_names_what_it_returns_to`

`Action::ResetLayers` restores *the document's own default*, which on
a file that declares a "Confidential" watermark off by default is
emphatically not "show everything". Those are two different acts and
only one of them is a disclosure event, so the control that performs
the safe one must not be readable as the other.

The label alone cannot carry that — "Reset" in a layers panel is
genuinely ambiguous — so the tooltip is where the distinction lives
and this is what keeps it there.

### `fn the_overridden_count_agrees_with_itself_about_number`

Same reasoning as [`layers_count`]: cheap to get wrong, immediately
visible, and it sits directly beside the Reset control where an
operator is deciding whether to click.

### `fn an_overridden_layer_says_which_way_the_document_asked`

The point of [`layer_overridden_tooltip`] is that an operator can see
what they are diverging from without resetting to find out. If both
arms read alike, the row that says "you are showing content this
document hides" — the one with a disclosure consequence — is
indistinguishable from its harmless twin.

### `fn layers_overridden`

Salvaged verbatim from the old shell. Shown beside the Reset control, and
only when the number is non-zero, so the pair reads as one statement:
*this many things differ, and here is the way back*.

**"Differ from the document", not "you changed"**, because the panel
computes it by comparing the effective hidden set against
`pdfcer_annot::annot::optional_content_default_off` rather than by counting
clicks. A layer switched off and on again is back to agreeing with the
document and is not counted — which is the answer the operator would give
if asked, and the one a click-counter gets wrong.

### `fn layers_reset_tooltip`

Says what it returns **to**, because "reset" in a layers panel could
equally be read as "turn everything on" — and those are different acts on
a document that declares a "Confidential" watermark off by default.
Revealing such a layer is a disclosure event; returning to the document's
own configuration is the opposite of one.

The second sentence exists to make the difference concrete rather than
leaving it in the word "specifies".

### `fn layer_toggle_tooltip`

Salvaged verbatim. Repeats the boundary that
[`layers_session_only_note`] states above the list, deliberately: the note
is read once when the panel opens and the tooltip is read at the moment of
the click, which is when the question *"am I editing this file?"* is
actually being asked.

### `fn layer_overridden_tooltip`

Names the document's own state, so the operator can always see what they
are diverging FROM without resetting to find out. Salvaged verbatim.

Both arms are needed and they are not symmetric in consequence: *"You have
shown this layer. The document hides it."* is the one that matters, since
a layer the document hides may be hidden for a reason.

### `fn layers_auto_managed`

Says what the list IS rather than apologising for what it is not: the
states shown are the document's opening states, and for these layers the
page may legitimately disagree at the current zoom.

### `fn layer_design_intent_tooltip`

Explains why a layer the document lists as off is shown anyway —
otherwise the only available reading is "pdfcer got it wrong".

## A second sentence was added at S4, and it is not a stylistic one

The first sentence alone became **actively misleading** the moment the
visibility control returned, because it invites the reading *"so there is
no point switching this row"*. The opposite is true, and it is a property
of the engine rather than of this panel:

`pdfcer_render`'s interpreter resolves a group's state from
`oc_off_set()`, and when an operator override is in force that function
returns **the override verbatim** — no `/Intent` filtering, no `/AS`
usage application (`interpret.rs`, and `annot.rs` for annotation `/OC`).
Intent filtering happens only inside
`pdfcer_annot::annot::optional_content_default_off`, which is what builds
the *document's* answer. So:

| state | is a design-intent group's `/OFF` membership honoured? |
|---|---|
| no override (the document's own configuration) | **no** — §8.11.2.3 filters it out, and the group draws |
| any override in force | **yes, for every group in the set**, this one included |

That asymmetry is the engine's documented replace-not-merge contract
(core API trap T-12.9) doing exactly what it says. It is disclosed rather
than papered over, per rule 4: pdfcer inferred something and the inference
changes the page.

### `fn layer_locked_tooltip`

States what the lock actually is: the specification's own table blesses
JavaScript and `/AS` bypass, so calling it "cannot be changed" would
overstate it.

At S4 this became the tooltip on a **disabled** control rather than on a
bare row, which is why `pdfcer_gui_layers` attaches it with
`on_disabled_hover_text` as well as `on_hover_text` — egui does not show
the ordinary hover text of a disabled widget, and this is the one row
whose explanation is the whole reason it looks broken.

### `fn layer_radio_tooltip`

Table 101's `/RBGroups` are "radio button" groups: at most one member
visible at a time.

**The wording did not change at S4, and that is worth recording**: it was
already written as a plain statement of what a switch does, so restoring
the control turned a description of the document into a description of the
panel without a word moving. The fact was worth knowing either way — a CAD
drawing with two mutually exclusive title blocks is a different document
from one with two independent ones.

Note what it does **not** say: that switching this layer *off* switches a
sibling on. "At most one" permits none, and choosing a replacement would
be pdfcer deciding which alternate the operator meant.

### `fn layer_radio_locked_sibling_tooltip`

## This is pdfcer's answer to a question the standard leaves open

`pdfcer_core::layers`' own module docs name it `DA-A8` and hand it here
verbatim: *"a locked group's state 'cannot be changed through the user
interface', while a sibling being turned ON means 'all others **shall** be
turned OFF'. Reported, not resolved — resolving it is the toggling
surface's decision to make and to disclose."*

**pdfcer lets the lock win.** Turning on a radio member leaves a locked
sibling exactly as it was, so the panel can end up showing two members of
a mutually exclusive group at once.

The reasoning, since the choice is not obvious and the losing option is
respectable: both rules are addressed to the *user interface*, so the
tie-break has to be about which failure an operator can see and act on.
Turning off a locked layer as a side effect of clicking a **different**
row is a lock bypass through a side door — invisible at the moment it
happens, and it is exactly the "Confidential watermark quietly switched
off" shape that `/Locked` exists to prevent. Two title blocks painted over
each other is wrong too, but it is wrong *on the screen*, where the
operator is already looking. Between an invisible violation and a visible
one, take the visible one — and then say so, which is what this string is.
