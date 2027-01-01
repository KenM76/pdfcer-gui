# `spacingband`

The Format tab's line-spacing chooser, beside the four Align buttons. It draws
`pdfcer_gui_textprops::spacing::chooser` and adds only what a ribbon item owes:
the item's region, its enablement report and the hover reason while greyed.

It is a custom band item because a registered button cannot show the current
value. The command `format.line_spacing` stays registered, so the item has a
name and a place in the command search like its neighbours.
