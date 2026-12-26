# `text::diagnostics` — shelldialogs's share of the wording

Source: `crates/pdfcer-gui-shelldialogs/src/text/diagnostics.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/diagnostics.md`.

## Item notes

### `fn blended_in`

# Why an operator is owed this at all

It is the fact that explains the line above it. A page that composites in
four colorant planes costs more to draw than the same geometry composited in
three, and a CAD sheet exported for print routinely does - so a duration
that looks wrong on one sheet and fine on the next is very often this, and
nothing else in this shell says so.

It is also the precondition of `max_cmyk_buffer_bytes` meaning anything: the
operator can raise that ceiling in Settings > Colour and see no change
whatever, because the page never asked for ink in the first place.

# Why it names CMYK rather than "subtractive"

The engine's own vocabulary is *subtractive*, which is correct and is the
word its documentation uses. The operator's vocabulary is CMYK, and this is
the surface where his word wins - the same ruling the markup and text colour
disclosures already took.

### `fn blend_space_from`

# The three cases, and why the middle one is not a failure

* [`BlendSpaceFrom::PageGroup`] - the page's own `/Group` dictionary named a
  space (ISO 32000-1 Table 147). The file said so; nothing was inferred, and
  no setting in this shell can change the answer.
* [`BlendSpaceFrom::DeviceNative`] - the page group named nothing, so the
  output device's own space stands, which for pdfcer is sRGB. This is the
  ordinary case for almost every PDF ever made and reads as a non-event; it
  is stated anyway, because an operator comparing two sheets needs to see
  which of them declared something and which did not.
* [`BlendSpaceFrom::OutputIntent`] - the page group named nothing AND the
  document carries an `/OutputIntents` entry pdfcer could resolve, so the
  intent's own colorant count decided it. **This is the only case
  `page_blend_space_source` governs**, and naming it is how an operator
  learns which setting would change this page.

# Why the sentence names the setting in the third case only

R9's rule applied to prose rather than to a widget: pointing at a control
that cannot change the answer is the same defect as drawing a disabled one.
The first two cases say what happened and stop.

### `fn nothing_drawn`

Reachable, and not only in theory: the dialog is gated on `doc.open`, and
a document can be open with nothing yet drawn — before the first render, and
after a render failure, which is the state `page_texture` is `None` in. A
window that opened empty would read as the command being broken, so it says
which of the two nothings this is.
