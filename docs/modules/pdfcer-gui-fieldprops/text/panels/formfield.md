# `text::panels::formfield` — pdfcer-gui-fieldprops's part

Source: `crates/pdfcer-gui-fieldprops/src/text/panels/formfield.rs`. The words
in the form-field properties section, drawn by `pdfcer_gui_fieldprops::formfield`.
The strings other surfaces share are in
`docs/modules/pdfcer-gui-base/text/panels/formfield.md`.

- **Vocabulary** is that of the operator's other programs, not the spec's: a
  `/Ch` is a drop-down, a `/Btn` a check box or a button, `/TU` a tooltip. A
  widget is a **box**.
- **A hover says what the control does to the document**, never what it is
  called: an operator who does not know what `/Ff` bit 2 is can decide from it.

The rows for one box are `docs/modules/pdfcer-gui-fieldprops/text/panels/fieldbox.md`.

## Item notes

### `fn the_limitation_note_never_advises_deleting_the_field`

The remedy it must not offer destroys the field's name, value and tab position
for nothing. The test is negative because a test can pin a sentence and cannot
know whether the sentence is true.

### `fn a_typeless_field_is_described_as_unfillable`

A `/FT`-less field is what a bare kid that lost its `/Parent` becomes,
and no viewer can fill it. "Unknown" would read as pdfcer failing to
look; this says what is true of the document.

### `fn page_number`

1-based, because that is what the page strip shows and what the operator
would say out loud. Every 0-based index in this shell stops at the boundary
with the person using it.

### `fn box_count`

Shown only when there is more than one, and it is a **disclosure** rather
than a statistic: a field drawn in three places can be changed from three
pages, and the two the operator is not looking at change with it. Nothing on
the page says so.

### `fn field_type`

A `/Btn` is three different controls and the spec tells them apart by
flag bits, not by type. Reporting all three as "button" would be accurate
about the format and useless to a person: a check box and a push button have
nothing in common from where they sit.

### `fn field_flags`

Only the ones that are **set**. A list of every flag with yes/no beside it
would be six rows of "No" on a typical field, and the reader has to search
it to learn anything. Naming the exceptions is what a person would do.

### `fn rename_label`

It asks for the **short** name and says so, because `rename_field` takes a
partial name and rebuilds the qualified one from the parent chain. An
operator who copied `Address.Line1` out of the row above and pasted it here
would author a `/T` containing a dot, which nothing can address again.

### `fn rename_refused`

# Drawn INSTEAD of the control, not under it

This is the sentence R9 asks for when a capability is refused *permanently
for this document*: the box and the button are not drawn, and this line
takes their place. A greyed box would say the state is temporary — a
certification signature is not — and would hide its own explanation behind a
hover.

It names **renaming**, not "editing", and that is deliberate. The pane
around it still offers seven editable properties, because a certified form
at `/P 2` permits filling and forbids restructuring (§12.8.2.2 Table 257). A
sentence saying "this document cannot be changed" would be false about the
controls directly below it, and an operator who believed it would stop
trying things that work.

It does not name the *cause* by name. `rename_refusal` answers for
encryption as well as certification, and this shell has already shipped one
structural-refusal string that names certification unconditionally — which
is silently wrong on an encrypted file and sends the operator looking for a
signature that is not there. Here the sentence says what is true of both:
the document forbids it.

### `fn delete_refused`

One sentence for both buttons, because both are refused by one gate:
deleting a field and deleting one of its boxes are both *structural* changes
to the form, which is precisely what a certification signature exists to
freeze. Two sentences saying the same thing twice, one above the other,
would read as two separate problems.

It says what the operator can do **instead**, and the answer is not
"delete it anyway" — it is that the form's structure is fixed and its
contents are not. Without that clause the sentence is a dead end, and a dead
end in a properties pane reads as a broken program rather than as a
protected document.

### `fn rename_disabled`

# Why this takes the engine's refusal rather than a boolean


That sentence was **wrong for the commonest case**. A freshly selected
field opens this panel with an empty box; hovering the greyed button then
named a rule about periods the operator had not broken, which reads as the
program having misunderstood what he typed rather than as a blank field.

Since `pdfcer-core` `7a0a9c2` the rule is askable —
[`pdfcer_forms::forms_author::validate_partial_name`] — so the panel asks it
and hands the answer here. The wording is then chosen by the variant the
engine raised, which means this function cannot describe a refusal
different from the one about to happen.

And the rule may grow a clause without this going stale in the dangerous
direction. A new variant lands in the catch-all, which says the name cannot
be used and does not guess why — unhelpful, but true. The deleted model
would have kept greying the old set and let the new refusal arrive on the
status bar after the commit instead of on hover before it.

# The wordings

Each names the rule and the remedy, and none cites a clause number: the
operator is a draughtsman, and §12.7.3.2 is for this comment. The dotted
case is the short form of [`crate::text::fieldclip::name_is_a_path`], which
is the sentence shown after a commit that got through — both exist because
they are read at different moments, one while typing and one after.

### `fn delete_field_hover`

Names the count in the hover rather than after the fact, because that is
where it can still change the operator's mind. A confirmation that said
"deleted from 3 pages" afterwards is a report; this is a warning.

### `fn not_editable_note`

What stays out of reach is the *widget*-scoped rest: the box, the border, where
it is visible. An operator who has just found the editable flags will wonder
where the next one is, and an absence with no explanation reads as an
oversight. It names no remedy, because there is no honest one.

### `fn editable_heading`

*"Properties"*, not *"Editable properties"*. The section directly above it
is headed with the facts that are genuinely read-only, and a heading that
advertised editability would invite the question of why the other section is
not editable — which is a fact about the file (a name, a type, a page) and
not a limitation.

### `fn label_tooltip`

*"Tooltip"* is the word the standard's own name (`/TU`, "alternate field
name") does not use and every application does. It is also what a screen
reader announces, which is the fact the hover carries.

### `fn label_default_value`

*"Default value"* is the term Acrobat's field properties uses and the one
the standard uses (§12.7.3.1, *default value*), so there is nothing to
invent here. The label says what it is; the hover says what it is **for**,
because the connection between this box and the Reset button is the part
an operator has no way to guess.

### `fn label_default_value_hover`

The hover carries the fact the label cannot: **this is what Reset
restores**, and a field with no default is emptied by it.


⚠ It does **not** promise the field is currently filled in with this value.
`/V` and `/DV` are separate: a field can show one thing and reset to
another, which is the whole point of having both.

### `fn label_alignment`

*"Alignment"* is what Acrobat's field properties calls it and what every
word processor calls it. The standard's own term is *quadding*, which is a
typesetter's word and appears nowhere an operator would look.

### `fn quadding_name`

# Why these words and not the enum's

`Quadding::Center` is spelled the American way because the standard is; this
shell writes British English everywhere else an operator reads. Naming the
variant would leak a spelling decision made by ISO into a form-properties
pane, so the operator-facing word is chosen here and the enum keeps its own.

*"Left"* rather than *"Left (default)"*. Table 222 does fix `0` as the
default, but a chooser that annotates one option is making a claim about the
document — and a field whose `/Q` is explicitly `0` and one with no `/Q` at
all are both *left*, which is the only thing this control can honestly say.

### `fn label_text_colour`

**"Text colour", not "Colour"** — it sits directly under Background and
Border and mark, and a bare "Colour" beside those two is the one label an
operator could reasonably read as a third property of the box.

### `fn text_font_embedded`

Shown verbatim rather than prettified: it is not one of the fourteen, so
this shell has no operator-facing name for it and the file's own key is the
only honest thing to write. A friendly name invented here would be a guess
presented as a fact about the document.

### `fn text_colour_unshowable`

R9 applied to a colour: the control is **absent**, not greyed, and this
sentence stands where it would have been. Converting the separation to
something showable would put a colour on screen the file does not contain,
and the operator's first nudge of the picker would commit pdfcer's guess as
though it were their own — O202 decision 4, which this row inherits from the
`/MK` rows above it.
