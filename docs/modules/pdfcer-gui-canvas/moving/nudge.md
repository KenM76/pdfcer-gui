# `canvas::moving::nudge` — the arrow keys, and the one point they move

The precedence is Delete's (`canvas::deleting::route`): selected form
fields when content may be edited, then selected annotations, then page
content.

- **Form fields**: every field selected on the primary's page, by one
  `VectorAction::MoveMixed` with gesture `nudge`, crossing into PDF space
  through the primary's page (`Fields::page`). Gate `edit_content`.
- **Annotations**: one unlocked markup by `AnnotAction::Move`. Several, or a
  ce dimension, by one `MoveMixed` with gesture `nudge`, which places a ce
  dimension by `dimdrag::placed` exactly as its pointer drag does. A locked
  member stays in the action so the engine refuses it by name and the status
  line counts it, as `canvas::itemgroup`'s drag does; a selection with nothing
  unlocked refuses with the lock sentence. Gate `author_markup`.
- **Page content** — an object, a part, an anchor, a leaf of a placed
  drawing — by the action a pointer drag of the same displacement commits
  ([`super::drag`] at `Phase::Complete`), with that drag's gate
  (`edit_content`), its eligibility and its refusals.

One press is one action, and `app::actions::movemixed` folds a group's
per-item commands into one undo step.

## Page content takes the drag's commit, not a copy of it

The drag's release already chooses the verb per rung (`MoveObjects`,
`MovePart`, `MoveLeavesInForm`, ...), checks eligibility and words each
refusal. A nudge that chose for itself would be a second table of the same
decisions. So `nudge_content` hands the canvas-space step to `super::drag`
and counts a press as moved when anything other than a
`DeclineOnCanvas` was raised.

The decomposition that call needs is built lazily. `canvas::modelneed`
wants it on a frame carrying an arrow with page content selected
(`Need::arrow_on_page_content`); an annotation nudge does not need it.

## Why this is small, and why it is in `canvas::moving` rather than in
`canvas::keys`

**Because the verb already exists and is already called.** A nudge is a
**delta**, and `EditSession::move_annotation` takes a delta —
[`crate::app::actions::annot::AnnotAction::Move`] is raised by
[`pdfcer_gui_canvas::annotdrag`] on the release of a pointer drag and this raises
the identical action with the identical operands. There is no second verb, no
second arithmetic and no second set of refusals; what is new is a second way
to say *how far*.

That is also why it lives here. [`super`] owns the one function in `canvas/`
that crosses into PDF space ([`super::page_delta`]) and owns the module docs
that argue the crossing. A nudge that did its own trigonometry in the key
handler would be a **second derivation of the page transform**, which is the
precise failure `viewer`'s header warns about:

> *"PDF user space is y-UP; canvas and screen are y-DOWN. The failure is
> silent — the page looks perfect until someone selects a line and gets a
> different one."*

## THE Y SIGN, and how it is got right without deciding it here

An operator's **Up arrow means up on the screen.** PDF user space has y
increasing *upward* from the bottom-left corner (§8.3.2.3), canvas space has
it increasing *downward*, and a page may additionally carry `/Rotate 90`, in
which case screen-up is page-**left**.

Three facts, and this module knows exactly one of them: **screen-up is
negative y in canvas space.** So Up builds the canvas-space vector
`(0, -step)` and hands it to [`super::page_delta`], which is the function the
pointer drag already uses and which composes the flip and the rotation
together by inverting the page's own device transform. Nothing here writes a
minus sign into a `dy`, nothing here reads `/Rotate`, and a page turned on
its side nudges in the direction the operator pressed **for free**.

⇒ The precedent is [`pdfcer_gui_canvas::annotdrag::drag`], which converts its
pointer travel the same way and for the same reason, one line before it
raises the same action. A wrong sign here would be invisible in a unit test
that asserted `dy > 0.0` and obvious in one second of use; this arrangement
makes the assertion *"Up produces the same delta a one-point upward drag
produces"*, which is a claim about agreement between two surfaces rather than
about arithmetic.

## The step, and which program it is borrowed from

**One PDF point bare, a quarter point with Ctrl. That is Acrobat's
convention**, and it is chosen over the drawing programs' for one reason that
is local to this canvas.

| program | bare arrow | modifier |
|---|---|---|
| **Acrobat** | 1 pt | a modifier gives a **smaller** step |
| Illustrator / InDesign | the keyboard increment | **Shift** gives a **10×** step |
| A drawing program | 2 px | Shift 10×, Alt 1 px |

⇒ **Shift is spoken for on this canvas and must not be given a second
meaning.** It constrains a drag to one axis
([`pdfcer_gui_canvas::constrain`], applied above both branches of the annotation
fork), it locks a node drag to one axis
([`pdfcer_gui_canvas::annotnodes`]), and it makes a resize uniform
([`pdfcer_gui_canvas::scaling`]). Three gestures, one meaning — *this movement
shall be along one axis* — and a fourth gesture in which it meant *ten times
further* would be the chord that means two things, which is worse than a
missing chord.

There is a tempting counter-argument and it is worth writing down so it is
not re-made: an arrow key is **already** axis-locked by construction, so
Shift's existing meaning is vacuous for a nudge and the chord is "free". That
is true and it is not enough. What the operator learns is *Shift constrains*;
a Shift that multiplied would teach them that Shift means whatever the
current gesture felt like, which is the thing a convention exists to prevent.

**Alt is spoken for too**, and mechanically rather than by convention:
the built-in keymap binds `Alt+Up` and `Alt+Down` to `pages.move_up` and
`pages.move_down`. So this module refuses **any** modifier shape but the two
it claims, and does so by reading the modifiers itself rather than trusting
[`egui::InputState::consume_key`] — that function matches with
`Modifiers::matches_logically`, which **ignores extra Shift and Alt**, so a
pattern of `NONE` would have fired on `Alt+Up` and nudged a mark while
reordering a page. See [`step_for`].

## One undo entry per keypress, including auto-repeat

`egui`'s `key_pressed` counts key-repeat events, and this raises one
`AnnotAction::Move` per press — so holding the key walks the mark across the
sheet a point at a time and leaves one undo entry per point. That is what
Illustrator, InDesign and Acrobat all do, and the alternative (coalescing a
held key into one entry) needs a notion of *gesture end* that a keyboard does
not offer without a timer. It is a nice-to-have and it is deliberately not
built: correctness first, and one press → one entry is the correct half.

## Item notes

### `fn step_for`

# Why the modifiers are read rather than matched by `consume_key`

[`egui::InputState::consume_key`] matches with
[`egui::Modifiers::matches_logically`], whose documented behaviour is that
**extra Shift and Alt modifiers are ignored**. So `consume_key(NONE,
ArrowUp)` fires for `Shift+Up`, for `Alt+Up` and for `Ctrl+Alt+Shift+Up`.

`Alt+Up` is bound in the built-in keymap to `pages.move_up`. A nudge written
the obvious way would therefore have moved the selected mark **and** the page
it is on, from one press, and the second effect would have been invisible in
any unit test that injected a bare arrow.

⇒ So the shapes are enumerated here, exhaustively and exclusively, and
anything else declines. `command` rather than `ctrl` for the fine step: it is
Ctrl everywhere and Cmd on macOS, which is `crate::app::keyboard`'s standing
rule for every chord this shell reads.

### `fn direction`

The one place a sign is written in this module, and it is a screen fact
rather than a PDF one: canvas space is y-down, so *up* is negative. The flip
into PDF's y-up and any page rotation are [`super::page_delta`]'s, which is
the whole point of routing through it — see the module header's section on
the Y sign.

### `fn refuse`

Both, not one. The trace is what a driven check reads and what a harness on
a machine nobody can see reports from; the status row is what the operator
reads. They carry the same fact in two registers, and neither substitutes for
the other — `pdfcer_gui_canvas::deleting::decline` is the same shape and states
the same reason.

### `const STEP_PT`

One point, which is Acrobat's and is also the unit PDF user space is defined
in — so an operator who nudges four times has moved four points, and the
number they would type into a properties box is the number of presses they
made. A step defined in *pixels* would be zoom-dependent and would move a
different distance on the page at every magnification, which is the property
[`super::page_delta`]'s own header is at pains to avoid for the pointer.

### `const FINE_STEP_PT`

A quarter point — Acrobat's *smaller with a modifier*, given a value. A
quarter rather than a tenth because a tenth of a point is below what any
renderer will show as a difference at ordinary zoom, so it would read as a
key that did nothing; a quarter is visible at 400 % and is the finest step
that is honest.

### `struct Frame`

A struct for [`pdfcer_gui_canvas::keys::Keys`]' stated reason: the list reached
five, three of them are `bool`-ish or reference-shaped, and transposing two
would compile.

### `fn keys`

Returns the number of moves raised, which is zero on every
frame that carries no arrow — the overwhelmingly common case, and it costs
one modifier read and four event scans.

# The guard, and it is the worst key in the application to get wrong

`DEFECTS.md` D1 is *"I can't even click on an object and delete it by hitting
the delete key"*, and its cause was a guard that asked **"is any widget
focused?"** where it meant **"is a text field focused?"**. Its second
instance cost the operator the space bar while typing on the canvas.

An arrow key is the worst key on which to repeat that, because moving a caret
is *what an arrow key is for*. There are two claimants and this module must
yield to both:

| claimant | seen by | where it is asked |
|---|---|---|
| a real `egui::TextEdit` — a form field, the page box, the Find bar | `Context::text_edit_focused` | [`pdfcer_gui_canvas::keys::canvas_keys`]'s first line, which returns before this is reached |
| the **canvas caret**, which is deliberately not a widget | nothing egui offers | [`pdfcer_gui_textedit::composing`], asked here |

⇒ So the predicate asked here is `composing`, the wide one — the single
implementation `tools/gates/check-typing-guard.sh` exists to keep single —
and **not** `text_edit_focused`, which would be the founding defect's
spelling and would answer `false` for an operator who is visibly mid-word.

It is asked here rather than relied on from the caller even though
`canvas_keys` has already returned for the *widget* half. The two halves are
different questions with different answers, the caller's guard is
deliberately the narrow one so that Escape can still reach the draft-abandon
rung, and a module that assumed otherwise would be reading a comment in
another file as a contract.
