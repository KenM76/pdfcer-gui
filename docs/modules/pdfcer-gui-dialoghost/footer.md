# `pdfcer-gui-dialoghost/footer`: the routes out of a dialog

## G4 — Enter accepts, Escape cancels, and the default is VISIBLY the default

The second half of the operator's item, and the failure mode is the one
everybody has met:

> *"The operator types into the last field, presses Enter out of habit, and
> nothing happens — or worse, something other than what they expected."*

[`Host::buttons`] draws the pair and owns all three obligations, because a
caller that had to remember them would forget one:

- **Enter** activates the affirmative action — but **not while a text field
  has focus and wants the key**, which is why the check asks
  `ctx.text_edit_focused()` first. A multi-line field would otherwise lose
  the ability to type a newline the moment it sat in a dialog.
- **Escape** is equivalent to Cancel *and* to the close button, so all three
  routes out are one outcome — but **not on the press that leaves a text
  field**. egui clears focus before any widget runs, so a guard that asks
  `text_edit_focused()` about Escape is inert rather than weak, and the
  dialog would cancel on the same keystroke that exits the box. The first
  press leaves the field and the second cancels; [`Host::show`] holds the
  mechanism and the argument.
- The affirmative button is **drawn** as the default, from the theme's
  **accent** and the foreground the theme pairs with it
  (`Theme::accent_pair`), so the operator knows what Enter will do before
  pressing it. A default nobody can see is not a default; it is a surprise.
  Never `selection_fill`, a 27 %-opacity canvas tint: a default button
  painted with it reads as disabled. See [`Host::buttons`].

## Item notes

### `fn read_keys`

`Focus::begin_pass` clears `focused_widget` on Escape before any widget code
runs, so `text_edit_focused()` is `false` on exactly the pass where it
matters. The rung is therefore carried across a pass: `remember_field_focus`
records the fact after the body draws, and `read_keys` reads it on the next
pass. Both are asked of the CHILD window's context; the parent's would answer
about a key pressed into the application window.

### `fn enter_accepts`

`pdfcer_gui_textedit::composing`, the predicate the typing-guard gate normally
requires, is `true` while a canvas draft is live, and a canvas draft survives
a dialog opening: it is committed by clicking away on the page. Using it here
would mean an operator with a caret on the page who opened Print and pressed
Enter got nothing, with no surface saying why.

### `fn explained`

An empty hover is the two-button caller's way of saying "no tooltip", which
is not the same as an empty tooltip: `on_hover_text("")` still opens a
box, and an empty box under the cursor reads as a surface that failed to
load rather than one that had nothing to say.

### `const REGION_CANCEL`

This is the button `dialogs.md` G4 makes indistinguishable from Escape and
from the OS close button, so a driven check that presses it is measuring
all three routes at once.

### `const REGION_KEEP`

Absent from the trace on every dialog that passes `None`, which is all of
them but Print. An absent region is not a defect here; it is the R9 answer
-- a route that does not exist renders nothing.

### `fn field_focus_key`

Salted off [`Self::key`] so it cannot collide with the remembered
position even though the two live in different `Context`s. Read
[`Self::show`]'s Escape rung for why the fact has to be carried across a
pass at all.

### `fn scrolled`

> *"Those buttons should always be available, and if there isn't size
> for all the features they get scrolled in their own space."*

He said it while reporting one dialog, and it is written here rather
than there because it is a statement about **every** dialog. It is also
the shape Word and Acrobat use for every options window they have, which
under this project's standing *"use the conventional interaction, never
invent one"* rule makes it the spec and not a preference.

# Why this is the structural fix and [`Host::fit`] is not

`fit` grows a window to its content, and it is a good mechanism, but it
is a **negotiation with the window manager** — it can be refused, it is
bounded by a budget, and it cannot help at all once the operator has
made the window small on purpose or the screen is smaller than the
content. Everything it does is best-effort.

This is not best-effort. The footer is allocated **first**, out of the
window's own rectangle, so the body can only ever have what is left.
There is no size at which the buttons are off-screen, because there is
no path by which the body can take their space. A window too small for
its content becomes a window with a scrollbar, which is a nuisance; the
alternative was a transaction the operator could not finish, which is a
defect.

⇒ The two compose rather than compete: `fit` still opens the dialog big
enough that the scrollbar never appears in the ordinary case, and this
guarantees the outcome when it does.

# Why `state` is threaded rather than captured

Both closures nearly always want `&mut self` of the calling dialog, and
two closures capturing the same `&mut` cannot coexist even though they
run one after the other. Passing the state through as a parameter is the
borrow-checker-shaped way to say *"sequentially, not simultaneously"*.

# A note for `fit`

A `ScrollArea` reports the size it was GIVEN, not the size of what is
inside it, so a dialog converted to this shape stops asking to grow.
That is deliberate and is already documented in [`Host::fit`] — it is
why the print dialog, the first to have a scrollbar, was unaffected by
the fit mechanism. The consequence is that a converted dialog's stated
`default_size` becomes the size it actually opens at, so that number
wants to be generous rather than minimal.

### `fn buttons`

The two-route convenience form of [`Host::footer`], which is where all
of the reasoning lives. Neither button carries a hover sentence and
there is no third route out; a dialog that wants either calls `footer`
directly.

Returns `(accepted, cancelled)`.

### `fn footer`

Each argument is `(label, hover)`. An **empty hover draws no tooltip**,
which is the case [`Host::buttons`] passes for both of its pair.

Returns `(accepted, cancelled, kept)`. `kept` is always `false` when
`keep` is `None`, and no two of the three are ever `true` together:
they are three different rectangles and Enter belongs to exactly one of
them.

# The order is Cancel then Accept, right-aligned

Which is Windows' order and the order every dialog on this operator's
machine uses. It is not a preference: a button's meaning is learned by
position long before it is read, and a dialog that reverses the pair is
a dialog whose Cancel gets clicked by muscle memory aimed at OK.

# Enter is refused while a text field wants it

`ctx.text_edit_focused()` — the same predicate `canvas::textedit`
enforces one copy of, and `tools/gates/check-typing-guard.sh` fails the
build on a second. Without it, a dialog with a multi-line field would
accept on the first newline the operator typed, which is worse than
having no Enter at all: it commits a half-written transaction.

A **single-line** field or a `DragValue` gives up focus on the Enter
that commits it, before this runs, so `text_edit_focused` alone reads
false and the commit would also accept the dialog — typing a poster
scale and pressing Enter would print. So Enter takes the Escape rung:
**the first Enter commits the field, the second accepts**, read from
the flag [`Self::show`] carries across the pass.

# The third button, and why it is LEFTMOST rather than beside the default

Added for **O185**, the print window's *Keep and close*. `dialogs.md`
G4 makes the OS close button, Escape and the cancel button deliberately
indistinguishable — one meaning for every route the window chrome
offers — so a dialog that owns persistent state cannot express *"keep
what I set, but do not act"* through any of them. That is the
`OK / Cancel / Apply` triad, and the third button is the only member of
it G4 does not already govern: it is a labelled control the operator
pressed **on purpose**, which is precisely the case G4 never
contemplated.

It is drawn last in a `right_to_left` layout, so it lands **leftmost**,
furthest from the default. That is the correct position for the
least-used of the three and it keeps the accept/cancel pair in the
place muscle memory expects: adding a route out must not move the two
routes that were already there.

It is deliberately NOT bound to a key. Enter is the default's and
Escape is Cancel's; a third chord would be a gesture with no affordance
naming it, and the one thing worse than an undiscoverable button is an
undiscoverable key that means something different from the button
beside it.


`tools/ui-verify` presses controls by name. Without the three regions no
driven check could press any dialog's Print, OK or Cancel.

The names are **generic** — `dialog.buttons.accept`, `.cancel`,
`.keep` — rather than per-dialog, because the labels are not: this
function is handed *"Print"*, *"Print — 3 sheets will be clipped"*,
*"OK"* or *"Save"* depending on the caller and the state, and a check
that had to know which would be asserting the label rather than
pressing the button.

⚠ **Two dialogs open at once share these three names**, and the last
one drawn wins the frame. Stated rather than guarded: the alternative
is threading a dialog identity through every caller to disambiguate a
case the driven checks never construct, and a name that is sometimes
qualified and sometimes not is worse than one that is never qualified.
A check that needs certainty asserts the dialog's own body region in
the same frame.

### `fn a_status_label_after_a_right_to_left_block_overflows_the_row`

The test above models the consequence; this one reproduces the CAUSE,
which is the part a reader will not believe on assertion alone:

> A `Layout::right_to_left` child inside a left-to-right `horizontal`
> is anchored to the RIGHT EDGE of the space it was offered, and its
> `min_rect` reaches that edge **whether or not it needed the room**.
> Anything appended after it is therefore placed past the edge.

Both orderings are laid out here in the same width, and the assertion is
on the resulting row width against the width the row was given. Buttons
first overflows; the status label first does not. That difference is the
entire fix, and this is where it is proved rather than argued.

Run it against the pre-fix ordering — swap the two blocks in
the print dialog's `footer` — and the first assertion fails. That
is the falsification, and without it this test would only be describing
the code it sits next to.

Measured, so the size of the thing is on the record: in a 400 pt row
the pre-fix ordering produces **481.9 pt** and the fixed ordering
produces **exactly 400.0**. That 81.9 pt is the step the window grew by
on every single frame the dialog was open after a print — which is what
"little steps to infinity" was.
