# `text::markup` — pdfcer-gui-markuptools's part

Source: `crates/pdfcer-gui-markuptools/src/text/markup.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/markup.md`.

## Item notes

### `fn every_style_tooltip_says_it_applies_to_the_next_mark`

The disclosure this module exists for. `RIBBON_IA.md` §5.5 puts
"restyle what is already there" on the contextual Format tab, whose
property editors are not built — so an operator who recolours the swatch
expecting the rectangle they just drew to change has no other way to
learn otherwise, and would reasonably report the control as broken.

A test rather than a convention, because the natural edit when a tooltip
reads long is to cut its second sentence.

### `fn the_palette_says_where_its_colours_came_from`

Two disclosures that a shortening edit would take out first, and both are
the kind this project does not leave to convention:

* the heading is the only place in the running program where the
  provenance of these ten values is visible — the operator asked for
  *Adobe's* colours and is entitled to see the claim being made;
* white is invisible on a white page, and an operator who picks it sees a
  tool that has stopped working rather than a colour they chose.

### `fn the_header_counts_what_this_module_actually_holds`

It read *"Three tooltips and one suffix"* for four months after a fourth
tooltip and a second suffix were added. Nothing was broken by it and
nobody could have noticed, which is exactly the class of statement that
rots — a count in prose is a claim with no reader that verifies it.

Falsified by changing the header to say "five tooltips": the assertion
fired. Restored.

### `fn the_two_swatches_are_told_apart_by_their_words`

They are two controls sitting side by side with no labels, so identical
or near-identical hover text would make them indistinguishable — which
is the state the operator is already in before they hover.

### `fn highlighter_colour_tooltip`

A separate control and a separate sentence, because they are separate pens
— see `pdfcer_gui_base::markuppen`'s header. An operator who sets the ink to green
does not thereby want a green highlight, and a tooltip that said "the
markup colour" for both would suggest they had.

### `fn pen_width_tooltip`

Names the **unit** as well as the effect, because "2" on a ribbon is a
number without a scale — and points are what the PDF stores, so it is also
the number the operator would see if they opened the file in another
program.

### `fn pen_opacity_tooltip`

# Why this sentence names the CAD case rather than describing the slider

Because the reason to reach for it is specific and is not obvious from a
percentage: a comment sits on top of the thing it is about, and on a dense
drawing an opaque cloud hides the dimension it is drawing attention to. An
operator who has never used annotation transparency has no reason to guess
that, and a tooltip reading *"the opacity of the next mark"* would restate
the label.

# It says the mark stays selectable, because faint is not gone

The bottom of the range is a tenth, deliberately (`pdfcer_gui_base::markuppen`'s
`MIN_OPACITY` carries the argument), and at a tenth over dark linework a
mark can be hard to find with the eye. Saying it is still there and still
listed is the disclosure that stops a faint mark reading as a failed one.

### `fn palette_heading`

It names **Adobe**, deliberately and once. The operator's ask was for
Acrobat's colours specifically, and a grid captioned "Colours" would look
like ten colours somebody liked. This is the one place the provenance of the
values is visible from inside the program.
