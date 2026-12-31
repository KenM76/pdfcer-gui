# `text::textannot` — pdfcer-gui-properties's part

Source: `crates/pdfcer-gui-properties/src/text/textannot.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/textannot.md`.

## Item notes

### `fn stamp_label`

Title case, not the `/Name` spelling. The PDF carries `/NotApproved`;
nobody says that out loud, and a gallery that listed it would be showing
the operator the file format rather than the choice. The engine's own
appearance paints its own label — this is only how the option is *offered*.

The catch-all is required because `StampName` is `#[non_exhaustive]`, and
it returns the empty string rather than a guess: a stamp this catalog has
no prose for is one `pdfcer_gui_canvas::textannot::STAMPS` does not list, so
the arm is unreachable from the gallery and inventing a label would be
prose pdfcer made up about somebody else's addition.

### `fn sticky_icon_label`

Title case with a space, not the `/Name` spelling. The PDF carries
`/NewParagraph`; the operator is choosing a picture, not a name object, and
a chooser listing the run-together form would be showing them the file
format. The same rule [`stamp_label`] follows, and the same rule
`pdfcer_gui_commandtext::text` states for every label in this shell.

# No catch-all, unlike [`stamp_label`], and the difference is the enum

`StampName` is `#[non_exhaustive]`, so that function needs a `_ =>` arm and
returns the empty string for a stamp it has no prose for. `StickyIcon` is
**not** `#[non_exhaustive]`, so this
`match` is exhaustive and an eighth icon is a **compile error here** rather
than a blank line in a chooser. That is the stronger arrangement and it is
available only because the engine's enum is closed — worth saying out loud,
because the two functions sit next to each other and look like they should
be shaped the same.

⇒ `pdfcer_gui_canvas::textannot::STICKY_ICONS` carries the same guarantee from
the other side, by list rather than by prose.

### `fn sticky_icon_heading`

*"Icon"* rather than *"Name"*. `/Name` is the format's word for the key
and it is also the word for four other things in a PDF; the operator is
picking a picture. `pdfcer_gui_commandtext::text`' standing rule: a label is the
operator's vocabulary and an id is the format's.
