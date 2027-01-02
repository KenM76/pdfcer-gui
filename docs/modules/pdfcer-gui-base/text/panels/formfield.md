# `pdfcer-gui-base/text/panels/formfield`

The form-field wording more than one surface shows: the two `/MK` colour rows,
the border styles and the text face. The rest of the section's wording is in
`docs/modules/pdfcer-gui-fieldprops/text/panels/formfield.md`.

## Item notes

### `fn label_border_colour`

**"Border and mark", not "Border"** — O202 decision 2. This is the ink a
check box's tick and a radio button's dot are drawn in as well as the
outline, because `/MK` carries no third colour for the mark and the
engine's own appearance builders read `/BC` for both. A label naming only
the outline would mis-state what the swatch does on the two kinds where it
matters most.

### `fn background_remove_entry`

Worded as what the operator gets back rather than as what is deleted. The
two entries above it both leave the key present; this one is the only route
to the state a box has before anyone has touched its colour.

### `fn border_colour_remove_entry`

The border row offers this and no *no colour* twin, because the engine
draws an empty `/BC` and an absent `/BC` in the same black — so the only
change worth a press is the one that ends with the key gone.

### `fn border_style_label`

Beveled and Inset are named by their **appearance** rather than by the
standard's word, because *"beveled"* describes a 3-D raised edge that a
person recognises on sight and cannot name, while *"inset"* is the same edge
the other way up. The other three need no help.

### `fn text_font_name`

The operator's vocabulary, applied to font names: the
standard spells them `Helvetica-BoldOblique` and `Times-Roman`, and no font
menu this operator has ever used writes them that way. **Oblique is offered
as Italic** for the same reason — it is the word in every other program's
menu, and the two faces the distinction separates are not both on offer.
