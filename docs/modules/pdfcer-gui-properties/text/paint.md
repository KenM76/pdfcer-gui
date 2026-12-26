# `text::paint` — pdfcer-gui-properties's part

Source: `crates/pdfcer-gui-properties/src/text/paint.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/paint.md`.

## Item notes

### `fn mixed_named_inks`

The state O89 called out as the hard one: *"A mixed selection containing one
spot ink must not let a screen colour flatten it."* It does not.
`EditSession::set_object_paint` refuses each named-ink member by name and
reports it, so the plate is safe whatever this panel draws; what this
sentence adds is that the operator **knows before pressing**, rather than
finding out from a count afterwards.

It names the inks where the file names them, for
[`undecoded`]'s reason: *"this stroke is spot ink PANTONE 300"* tells a
drawing office what it needs. An unnamed undecodable space contributes to
the count and not to the list, because there is nothing truthful to call it.

The list is capped at three names. A selection of two hundred strokes in
nine separations would otherwise put a paragraph on a 180-point panel and
the sentence would be scrolled past — which is the failure mode
`text::panels::fonts`' two-word verdicts were shortened to avoid.

### `fn undecoded_across`

The single-object refusal, widened to say how many. It is
[`undecoded`]'s sentence for `total == 1` — deliberately word for word, so
an operator who selects one spot-inked line and then selects five reads the
same explanation rather than wondering whether the second one is a different
state.
