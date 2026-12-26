# `text::panels::textannotstyle` — the words for restyling a mark that
carries WORDS

Copy for `pdfcer_gui_properties::markup::textannot`: the sticky note's
and the stamp's style rows, which reach `EditSession::set_text_annot_style`
rather than `set_markup_style`.

## Why a file of its own beside `text::panels::properties`

**R2**, and a subject seam that survives it. `properties.rs` was at 1,487
lines — thirteen short of the ceiling — when `Pass 253.2` landed, so the
four strings below had nowhere to go in it. The cut is the same one the
code took one directory over: `properties::markup` draws what one verb
reaches and `properties::markup::textannot` draws what the other does, and
the copy follows the code rather than the file it happened to start in.
`text::panels::annotgeometry` is the precedent for a sibling here.

## What each mark is offered

| subtype | rows |
|---|---|
| `/Text` | icon, colour, opacity |
| `/Stamp` | colour, text size and fit, words, opacity |
| `/FreeText` | border colour, width and line style, background, text colour, font, size, opacity |
| `/Caret`, `/FileAttachment`, `/Sound`, `/Screen` | icon colour, opacity |
| anything else `set_markup_style` cannot reach | opacity, and [`markup_not_restylable`] |

## Item notes

### `fn appearance_replaced`, `fn rich_text_dropped`

The disclosures after a restyle that replaced a look pdfcer did not draw
(`appearance_was_foreign`) or dropped `/RC` formatting
(`rich_text_dropped`, which names the keys removed). Off-canvas, per the
"fuzzy, never sneaky" rule.

### `fn stamp_label_shrunk`

Off-canvas, in the status line: R8b rule 4's surviving half. The stamp
itself renders exactly as a saved-and-reopened copy will render — nothing
is tinted, badged or outlined — and the fact that a size was decided for
the operator reaches him in words instead.

Both numbers, because the size alone cannot answer the question the
disclosure exists to answer. *"12 pt"* is the same sentence whether he
asked for 12 and got it or asked for 24 and the box took half of it away;
the pair is what makes it an inference report rather than a readout.

### `fn stamp_label_clipped`

The most serious of the four outcomes, and the only one where the file no
longer shows something the operator wrote. It states the count, because
*"some of the words"* is a sentence somebody can look at a stamp and
disagree with.

*"the words are centred, so the loss is split between both ends"* is not
padding: the engine counts a character as hidden when its advance is not
**entirely** inside the box, and the label is drawn centred. An operator
counting the missing letters at the right-hand edge alone would otherwise
make the number look wrong.

### `fn stamp_label_box_grown`

Reported, but as the mildest of the three, and the engine says why:
growing *"is disclosed by the canvas itself — the operator drew a rectangle
and got a wider one, which is visible as itself and cannot be quietly
wrong."* So this sentence is a courtesy rather than an obligation, and it
exists because the operator who has just typed a number into a properties
field is **not** watching the canvas — he is watching the field.

### `fn stamp_label_fit_unknown`

# Why an unknown inference gets a sentence rather than silence

Because the three named outcomes are disclosed, and an operator who has
learnt that pdfcer says when it changed something will read silence as
*nothing changed*. `StampLabelFit` is `#[non_exhaustive]` precisely so the
engine can add a fourth, and `is_inference()` already answers `true` for
it — so the fact that a decision was made is known, and only its shape is
not.

⇒ Say the known half and name the unknown half as unknown. A sentence that
says *"pdfcer changed this and this build cannot say how"* sends the
operator to look at the stamp; a silence sends them nowhere. This is the
same posture `stamp_fit_unknown` takes one file along, and both are
tripwires: seeing either in the wild means the pin has moved past this
shell's vocabulary and the three sentences above owe a fourth.
