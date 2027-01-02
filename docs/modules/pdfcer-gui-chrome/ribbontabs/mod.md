# `pdfcer-gui-chrome/ribbontabs` — the ribbon's tabs, and what they share

One file per tab, plus the condition names, custom-item kinds and item
builders the tab files have in common. [`crate::manifest::built_in`] assembles
the tabs.

## Item notes

### `fn group`

A two-line convenience over `Group::new(..).with_items(..)`, because
this manifest writes thirty-seven of them and the builder chain is the
noisiest thing on the page when every group is one expression.

### `fn group_two_rows`

`OPERATOR_REQUESTS.md` O97 — *"our display buttons should be on two rows to
save space."* For a cluster of icon-only peers that is a **choice** rather
than a list: four square buttons in a row is a strip, and the same four as a
2 × 2 block is half the width and reads as one control. See
[`egui_shell::manifest::Group::prefer_rows`] for what the hint does and does
not promise.

A named constructor rather than a `.with_prefer_rows(2)` on the call, so that
a tab module reads as a list of groups and the one group that is shaped
differently says so in its first word.

### `const SELECTION_ANY`

One spelling, one source. It is the enable predicate of `format.delete`
and `format.properties`, and the condition
[`crate::menuhost::MenuHost::with_condition`] corrects when a right-click
selects the object under the pointer. Two surfaces reading two spellings
of one condition is a defect whose only symptom is a menu row that is
greyed while the thing it acts on is plainly selected.


It used to read `pub const SELECTION_ANY: &str = format::VISIBLE_WHEN;`,
with a doc comment naming three surfaces that shared one condition. That
was true and it stopped being true when the Format tab grew a **Font**
group: the tab now carries controls for two different kinds of selection --
a page object, addressed by paint-order index, and a swept text range,
addressed by run -- so *"is the Format tab about anything?"* is a strictly
wider question than *"is an object selected?"*. The tab's condition moved
to `selection.formattable`; this one stayed where it was and kept its two
honest readers.

The alias is what made the drift dangerous rather than merely untidy.
Changing [`format::VISIBLE_WHEN`] in place would have silently retargeted
the **canvas context menu**, which has nothing to do with the Format tab
and whose Delete would then have been enabled by a text sweep -- a
destructive control lit by a selection it cannot act on. Spelling it out
here is what makes the two independently editable.

### `const SELECTION_ACTIONABLE`

The Format **tab** still takes `SELECTION_ANY`. A field has no font, no
stroke and no fill for that tab to offer, so widening the tab's own
predicate would draw a band of controls that cannot act on what is
selected.

### `const ACROBAT_AVAILABLE`

# Why this is a `visible_when` and never an `enabled_when`

R9, exactly: *an unavailable capability renders nothing; greying is
reserved for **temporarily** unavailable and is always explained on hover.*
"This machine has no Acrobat" is not temporary and there is no hover
sentence that would help — the remedy is installing a different program,
which is not something a tooltip can walk somebody through and not
something this shell should nag about on every hover for the life of the
installation.

The command's own `enabled_when("doc.open")` is the greying, and it is the
legitimate case: *no document open* is temporary, is the operator's to fix
in one click, and IS explained on hover.

# Published by `PdfcerApp::conditions` from ONE resolved viewer

Not from a fresh registry read per frame — see `pdfcer_gui_acrobat::viewer`. The
resolution is cached on the application and recomputed when the setting
changes, so this condition and the path the button will actually launch are
the same fact rather than two reads that could disagree.

### `const DELETE_PERMITTED`

# Why it lives here rather than in [`format`], and the precedent is one
screen up

[`SELECTION_ANY`] carries the account of what an alias cost: while it read
`= format::VISIBLE_WHEN`, changing the Format tab's own condition would have
silently retargeted the **canvas context menu**, whose Delete would then have
been lit by a text sweep. This constant has exactly the two readers that one
has — `ribbontabs::format`'s Selection group and `menus`' `CANVAS_OBJECT` — so
it is spelled out in the one place both can see, and neither owns it.

# It is a `visible_when`, and [`SELECTION_ACTIONABLE`] is still the
`enabled_when`. Two predicates on one control

| predicate | asks | when false |
|---|---|---|
| [`SELECTION_ACTIONABLE`] | *is there anything to delete?* | **greyed** — a selection is one click away, which is exactly the temporary, operator-fixable condition R9 reserves greying for |
| this | *would the engine refuse?* | **absent**, with a sentence in the Properties panel — a certification signature is neither temporary nor arguable |

Collapsing them either way is a defect. Greying on this one would promise an
operator that selecting differently might help; hiding on the other would
make Delete flicker in and out of the ribbon on every click.

# What clears it, and what deliberately does not

Cleared **only** for a selected annotation that `annotation_deletion_refusal`
or §12.5.3 Table 165's `Locked` bit forbids — so its default is *true*, and
it stays true with nothing selected, with a content object selected, and with
a form field selected. `app::conditions` argues at length why that direction
is the safe one: a control drawn where it refuses is the defect being fixed,
and a control withheld where it would have worked is a worse one, because the
operator has no gesture left that reports it.

### `const FONT_FACE`

Three, and each is a control a **button cannot be** -- which is
[`crate::manifest::CUSTOM_BACKED`]'s bar and the only reason any of them is drawn this way:
a face chooser has to ask *which* of the page's fonts, a size field has to
accept a number, and a colour needs a swatch that shows the current one.

Same one-spelling-one-source rule as [`RECENT_FILES`], and the same reason
it is a rule: [`COLOUR_SWATCH`]'s own note records the manifest writing a
literal kind that **no renderer ever matched**, so a captioned group drew
an empty band for the whole of v0.1.0 with nothing anywhere reporting the
mismatch. The shell reserves the space, the application declines to draw,
and the symptom is a gap.

### `const RECENT_FILES`

One spelling, one source: the manifest writes it in File ▸ File and
`pdfcer_gui::app::PdfcerApp::ribbon_band`'s custom-item renderer matches on
it. A mismatch between those two is invisible — the shell reserves the
item's space, the application declines to draw it, and the band shows a
gap — so the string is a constant rather than a literal in two files.

### `const COLOUR_SWATCH`

Same one-spelling-one-source rule as [`RECENT_FILES`], and this constant
arrived late for a reason worth recording: the manifest wrote the literal
`"colour_swatch"` from S2 and **no renderer ever matched it**, so the Style
group drew a caption over an empty band for the whole of v0.1.0. That is
precisely the invisible failure the constant's existence is meant to
prevent — the shell reserves the item's space, the application declines to
draw it, and nothing anywhere reports a mismatch.

It is deliberately **not** in [`crate::manifest::CUSTOM_BACKED`]. That register is for
commands whose only ribbon control is a custom item, and this item backs no
command at all: it edits `PdfcerApp::pen`, raises no `Action`, has no undo,
and returns no handler token. Listing it there would claim a command id
that does not exist.

### `const OCR_BLEND`

`OPERATOR_REQUESTS.md` O226 asks for a slider, in those words, and a slider
is the one control on this tab that a button provably cannot be: its
operand is a position on a continuum, and the whole point of it is that the
operator watches the page change while dragging.

It is deliberately **not** in [`crate::manifest::CUSTOM_BACKED`], for [`COLOUR_SWATCH`]'s
reason exactly: it edits `ViewState::ocr_overlay` — what is drawn on
screen, no document, no undo entry — and raises no `Action`. Listing it
there would claim a command id that does not exist.

R8 is satisfied by the item's `shown_when`, not by a registration. The
condition is the *toggle's* own selected-condition, so the slider is drawn
exactly while `view.ocr_layer` is pressed. A build whose registry has no
`view.ocr_layer` cannot press it, cannot turn the mode on, and therefore
never draws this — the capability's absence removes both controls, which is
what R8 is protecting. Spelling the condition as the toggle's own id rather
than as a second, hand-written condition name is what makes that true
rather than merely intended.

### `const MARKUP_STROKE`

`RIBBON_IA.md` §5.8's *Markup annotation* row, drawn by
[`pdfcer_gui_bands::markupband`]. Each clears [`crate::manifest::CUSTOM_BACKED`]'s bar in the same
shape the Font group's three do: the command needs an **operand a button
cannot ask for** — two colours that must also *show* the current one, a
number the operator drags, a percentage, and two multi-way choices.

They are **registered commands**, unlike [`COLOUR_SWATCH`] one screen up,
and the difference is the same one that separates the Font group from the
pen: `COLOUR_SWATCH` edits `PdfcerApp::pen` — application state, no
document, no undo entry — while these five raise an
`Action::SetMarkupStyle` that rewrites an annotation's appearance stream and
lands in the engine's command log. R8: a capability that edits the document
is a registered command, because registering one is the only way this shell
may learn a capability exists, and because a build compiled without it must
lose the control rather than draw a dead one.

⚠ Do not confuse `MARKUP_STROKE` with `COLOUR_SWATCH`. One restyles the mark
you have selected; the other chooses the colour of the mark you are about to
draw. They sit on different tabs and mean opposite things about *when*.

### `fn icon_only`

For a tight cluster of peers where the icon is distinctive and the
operator's eye is already in the right group: the four page displays, the
four pointer tools, the two page rotations, cut/copy/paste, the four text
markups. Word's own icon-only clusters are the same shape — bold, italic,
underline; the alignment buttons — and the reason they work is that
**position in a labelled group teaches the meaning**, not the label on each
control.

Safe to ask for even when it cannot be honoured. `sizing::resolved` falls
back to the labelled form unless the command names an icon, carries a
tooltip **and** a painter is installed, so a command that gains or loses an
icon does not need this list audited.

### `fn large`

It used to read *"used only for a group whose single item it is"*, on the
grounds that `sizing`'s layout rule hoists Large items to the front of
their group, so promoting one item of a multi-item group would silently
re-order what `RIBBON_IA.md` settled — and the ribbon IA is not this
file's to amend.

That reasoning is intact. What changed is that `mockups/pdfcer-shell.html`
is now a specification of this band rather than a sketch of it, the
operator having said *"I want everything to look exactly like that
including sizing"*, and it draws a great many controls large. So the rule
is now the **consequence** rather than the proxy for it:

> **A `large` may be added only where hoisting is a no-op** — i.e. the
> promoted items are already the leading run of their group, or the whole
> group is promoted together. Anywhere else, the promotion is an IA change
> and belongs in `RIBBON_IA.md` first.

`pdfcer_gui::shell::manifest_tests::large_items_already_lead_their_group` asserts it, so the
rule is checked rather than remembered. Two places where the mockup
disagrees with the shipped manifest were therefore **left alone**, and are
recorded here rather than silently skipped:

| mockup | shipped | why not promoted |
|---|---|---|
| Edit ▸ Content draws `Edit text` and `Add text` large, *after* a column of `Select all` / `Reflow paragraph` | all four Medium | promoting the two would hoist them **in front of** the column, which is the reordering this rule forbids. The mock authors its own column order; the band derives one. |
| View ▸ Navigate and Pages ▸ Transform draw their tools large | [`icon_only`] | these are the `RIBBON_SCALING.md` §5.1 icon-only clusters, whose whole argument is that *position in a labelled group teaches the meaning*. Reversing that is a decision about the tool strip, not about a glyph size. |

It is also where it reads best: a lone control in a captioned group looks
stranded at Medium, and Word gives exactly this treatment to its own
one-command groups — Dictate, Editor, Add-ins.
