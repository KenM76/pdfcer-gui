# `pdfcer_gui_formatverbs::format` — the contextual Format tab's commands

Every `format.*` command that is not a text toggle or an alignment (those are
`textformat`'s). Each `format.*` entry in
`pdfcer_gui_chrome::commandregisters::PLANNED` lands here when it ships.

## What the selection arms have in common, and it is not the tab

They act on **the selection**, and each has to answer the same question
first: *which of the two index spaces is this?* A selection can name a page
object — an index into the page's own paint order, which every
`EditSession` verb accepts — or a **leaf**, an object painted from inside a
form XObject, whose token range indexes the form's content stream and which
no paint-order verb can address.

Keeping them together is what makes their answers reviewable side by
side:

| arm | what it does about a leaf |
|---|---|
| `format.delete` | raises nothing, and **says why** — an outline with an unexplained dead Delete reads as a broken program |
| `format.select_form` | selects the leaf's outermost enclosing form, which *is* an operand |
| `format.properties` | opens the panel, which describes either kind |

## Why the arms re-ask what `enabled_when` already asked

Because `enabled_when` greys a ribbon item and **enforces nothing**. Every
non-ribbon route — the context menu, a chord, a future script — reaches the
dispatcher without consulting it. A blanket guard at the top of
`dispatch_command` would make `Ctrl+Z` on an empty stack do nothing *and say
nothing*: greying is a hint, the worded decline is the answer, and only the
arms that would otherwise act unconditionally need the check — and they must
say why.

## The parked edits

The Font and Markup groups' controls park the value the operator chose and
return a command token. `dispatch` is lent both: the font change directly, and
the markup edit as a call that takes it, so this crate names no ribbon type.

| commands | takes |
|---|---|
| `format.font`, `format.font_size`, `format.font_colour` | the font change |
| `format.colour`, `format.fill`, `format.line_width`, `format.line_style`, `format.opacity`, `format.arrowheads` | the markup edit |
| every other command | neither |

The take comes before the mode check and every other decline, so a declined edit
is spent and cannot be applied by a later press. No command takes an edit parked
for another. The order is checked in the application by
`app::dispatch::format_tests`.

## Item notes

### `fn delete_the_selection`

# Why this is a function and not four lines inside the arm

Because the rule is destructive and there must be exactly one of it. Both
claimants — this command and the Delete **key** in `canvas::keys` — ask
`pdfcer_gui_canvas::deleting::subject`, which answers for whichever rung of the
ladder the operator is on.

Two hand-written copies of one destructive rule drift apart, and Delete-the-key
and Delete-the-command then act on different things — which `app::keyboard`'s
header calls the defect the single dispatcher exists to make impossible.

**Both** callers therefore ask [`pdfcer_gui_canvas::deleting::subject`], and
the Part and Node rungs come with it: the ribbon's Delete removes one line,
one label or one corner point exactly as the key does, because there is
only one answer to ask for.

# The provider, and why it is read here rather than passed in

The dispatcher is not inside the canvas's frame — it runs from the command
funnel, after the ribbon or a menu has already closed — so it cannot inherit
the canvas's borrow the way `canvas::keys` does. (It takes an
`egui::Context` for a different arm's parked operand; a context is not a
frame and buys this one nothing.) `doc.page_objects()` is keyed on
`(page, edit_epoch)` and the canvas built it on the frame that drew the
selection outline the operator is looking at, so this is a cache read rather
than a second `decompose_page` — the same key, the same epoch, the same
`Ref`.

The `Ref` is taken and dropped inside the `map_or_else` below, before
anything is pushed, because `doc` is borrowed immutably for the whole arm and
holding a `RefCell` guard across an `actions.push` is how a re-entrant read
becomes a panic nobody can reproduce.

# What it deliberately does NOT do

It does not clear the selection, it does not take the erase preview, and it
does not word anything. The first two belong to `actions::vector::apply`
(which owns the four-step protocol and the preview) and the third to
`pdfcer_gui_objectverbs::text::deleting`. This function's whole job is *ask, then raise*.

### `fn handles`

Public for two callers: the dispatcher's guard, and `shell::commands::reach`'s
`guard_claiming`, because the
reachability checker must be able to EVALUATE every guard arm it finds — a
guard it cannot evaluate is a place commands could hide from the check that
exists to find them.

### `fn dispatch`

`id` is guaranteed to be one [`handles`] claims — the caller's arm is
guarded on it — so the fall-through is unreachable and says so rather than
silently doing nothing.

### `fn delete`

The id is `format.delete`, on the contextual Format tab; there is no
`edit.delete`, and an arm for one could never be reached. An empty subject is
reachable, because the tab is visible whenever anything is selected, including
at a rung with no delete verb; it raises nothing rather than an action the
engine would have to refuse.

The selection lives on `OpenDoc`. The `egui::Context` `dispatch` takes is for
operands a pointer or a text draft parked, not a licence to keep selection
state in frame memory, where no test can hold it.

### `fn select_form`

A click reaches inside a form XObject, and the form itself is excluded from
the hit test: a `/BBox` is a clipping extent and not a claim about ink, so a
page-sized form would win every click. The form is still a legitimate operand —
moving a title block is moving the form — and this command is the route to it.

A multi-selection can hold leaves of several forms, which have no single
container. The first leaf in `leaf_indices_on`'s ascending, de-duplicated order
is taken, so the act means one thing always, and `select_only` replaces the
selection, so what is selected afterwards is the form and nothing else.

### `fn select_text_line`

Which line is a property of the pointer, not of the selection, so this is the
one command whose operand is not `doc.selection`. The pick is parked on the
frame that opens the context menu, because by the time the command runs the
pointer is over a menu row. `canvas::runmenu` states the argument.

Re-aiming is not an edit: nothing is pushed or undoable, and Escape ascends to
the whole block. That is why a menu row may do it (`DESIGNS.md` §6.2).

### `fn unshare_form`

`containing_form` answers in paint order and `containing_form_object` in
`ObjId`s; `EditSession::unshare_form` takes the second. `FormLeaf::containment`
is outermost first, and passing the innermost would produce
`FormNestedInAnotherForm` on every nested drawing. The operand leaf is the one
`select_form` uses, so the two commands agree on which form is meant, and one
form is all the engine unshares per call.

### `fn restyle_text`

A `HandlerToken` has no room for a face name, so the renderer parks the change
and this command applies it. Which runs a restyle acts on is derived here for
all three controls, through `pdfcer_gui_textedit::operand::resolve`: a copy of that rule in
the renderer would be the one a chord never reached.

Resolving a whole selected object runs one page extraction with provenance.
That is paid here, once per press; the per-frame surfaces ask the cheap half or
a cache. An I-beam range or the word at the caret is what is meant when there
is a draft; with no draft and no sweep it is the object's whole runs.

### `fn restyle_markup`

The operand arrives with the edit, unlike the Font group's. It is not a rule
but the annotation the control was showing, which the band had already read to
draw itself. A restyle on the wrong annotation is a wrong document.

The lock (§12.5.3) is re-asked because the engine refuses a locked annotation
by name and the refusal would otherwise surface with nothing said. The decline
goes to the trace: the locked sentence is already on the greyed control and in
the Properties panel.

A new Markup control is a `MarkupEdit` variant and one more id on the arm.
