# `text::panels::fieldbox` — the words for one box of a form field

Source: `crates/pdfcer-gui-fieldprops/src/text/panels/fieldbox.rs`. The strings
other surfaces share are in `docs/modules/pdfcer-gui-base/text/panels/formfield.md`.

- **The `touched_*` strings are sentence fragments.** They reach the status
  line through `text::forms::field_widget_property_changed`, and a refusal when
  the engine names a property the request never mentioned.
- **`/MK` `/BG` and `/BC` have separate notes** because their *no colour* states
  differ: a background paints nothing, a border is still drawn black, since its
  thickness lives in `/BS` `/W`.

## Item notes

### `fn widget_heading`

*"This box"*, not *"Widget"*. A widget annotation is what the file calls
it and is a word no operator has any use for; what they are looking at is a
rectangle on a page. The distinction the heading has to carry is not the
spec's vocabulary but the **scope** — that these properties belong to this
one rectangle and the ones above belong to the field — and
[`widget_scope_note`] says that in the one state where it is visible.

### `fn widget_scope_note`

**The one sentence that makes the field/widget split legible**, and it
is deliberately conditional. On a one-widget field — the overwhelming
majority — there is no distinction to explain and the sentence would be
noise. On a radio group it is the difference between changing one button and
changing the answer, which is exactly the state where an operator would
otherwise expect this section to behave like the one above it.

### `fn label_widget_x`

The four are labelled X / Y / Width / Height rather than with the
standard's `/Rect` corners, because a corner pair is a spelling and a
position-and-size is what an operator is thinking about. `super::geometry`
made the same call for page objects and this matches it, so the two
surfaces read the same way.

### `fn widget_apply_hover`

Moving and resizing are the same gesture on this pane and different acts on
the file: a pure translation moves the baked artwork exactly and for
nothing, while a changed extent makes §12.5.5's algorithm *scale* it, so a
text field made twice as wide is redrawn rather than given room for more
text. An operator who expected the second and got the first — or the other
way round — has been surprised by something the program knew in advance.

### `fn widget_apply_disabled`

R9: greying is for a **temporarily** unavailable capability and must be
explained on hover. The capability is present and the operand — a number
the operator has changed — is not.

### `fn border_colour_no_colour_note`

It says the box is **still drawn black**, which is the opposite of what
the phrase "no colour" suggests and is what the engine does. A box with no
border says so through a border width of 0.

### `fn border_unstated`

**Not "Solid, 1 pt".** `BorderSpec::default()` is solid/1 pt because that
reproduces the bytes pdfcer authors, which is correct for a writer and a lie
from a reader. The engine made the field an `Option` specifically so this
distinction survives, and their load-bearing test —
`a_widget_whose_file_states_no_border_reads_a_dash_not_a_default` — goes red
if the reader substitutes.

Distinct from a border of **width 0**, which Table 166 states as a value
meaning *no border*. That is the file saying something definite and it reads
as `0 pt`, not as this. Collapsing the two would tell an operator the file
is silent when it has spoken.

### `fn visibility_label`

Named by **where you see it** rather than by the flag combination, which
is the only framing that answers the question an operator is asking. `/F`'s
four settable combinations are Hidden, Print, NoView and their pairings;
*"on screen and on paper"* is what those mean.

### `fn visibility_unmappable`

The engine's mapping is **exact-or-`None`**, never nearest, and their note
on why is the same argument as the border's: `/F` admits dozens of
combinations and `Visibility` is the four pdfcer can write, so a file
carrying `Print | NoZoom` has no nearest of the four that is not a lie.

`None` here can never mean *absent*: Table 164 makes an absent `/F` equal
to `0`, which **is** one of the four. So this sentence is always about a
file that has said something pdfcer cannot express, and it says exactly that
rather than showing nothing.

### `fn widget_rotation_label`

`Widget::rotation` is `Option<i64>`, and the distinction is the same one
`Widget::border`'s docs call *"a fact to display, not a value to
substitute"*: `None` means **the file states none**, `Some(0)` means the
file says zero. They render identically and they are different facts, and an
operator debugging why a box looks wrong in another viewer wants to know
which their file carries.

### `fn widget_rotate_left`

*Left* and *right*, never *clockwise* and *anticlockwise*, and never a
signed number. `/MK /R` is counterclockwise while the page's `/Rotate` is
clockwise, and the standard's two sentences differ by exactly one word — so
a label that named a direction convention would be asking the operator to
hold the trap that caught the engine's own reviewers. *Left* is what they
watch the box do.

### `fn widget_rotation_hint`

It says the box stays put, because that is the surprise: `/MK /R` turns
what is drawn INSIDE the rectangle and leaves the rectangle itself alone
(§12.5.5 maps the appearance's `/BBox` into `/Rect`). An operator expecting
a tall box to become a wide one needs telling once.
