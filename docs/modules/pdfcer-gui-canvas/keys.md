# `canvas::keys` — the keys the canvas owns, and who gets Escape


## Tab, and why it is guarded on the armed tool rather than on a mode

Tab advances the **snap cycle** while a measure tool is armed
([`pdfcer_gui_canvas::measure::cycle_snap`]) — the operator's way of saying
*"the other candidate"* when an endpoint and a midpoint are a few pixels
apart and pointing cannot separate them.

Tab is `egui`'s focus key, so the guard matters more here than for the
other two. It is the **armed tool**, not a mode and not a capability:
with no measure tool armed the branch is false, the key is untouched, and
keyboard navigation of every panel and dialog behaves exactly as it did.
A mode-shaped guard would have been wrong in both directions — Review and
Edit both offer the measure tools, and in neither of them should Tab stop
moving focus when the operator is not measuring.

## Many claimants for Escape, one press, one effect

Decision 025's L1 is that Escape ascends **exactly one rung** rather than
collapsing the ladder, and the same discipline governs everything else that
would like the key. They are ordered *"retire the most transient thing
first"*, and rung 3 has two occupants that cannot both be present:

| # | claimant | who decides | how it says it took the key |
|---|---|---|---|
| 0 | a **form field being typed into** | [`pdfcer_gui_canvas::forms`] | [`pdfcer_gui_canvas::forms::escape_spent`]: `true` when a draft was committed |
| 0b | an **egui popup** (a colour picker, a menu) open when the frame began | `canvas::keys::note_popup_at_frame_start`, called first in the frame, because a popup drawn before the canvas has already closed on this press | the trace `canvas-escape outcome=ClosedPopup`; the selection is untouched |
| 1 | a **drag in flight**, including a markup band | [`pdfcer_gui_canvas::gesture::GestureState::update`] — the only thing that knows whether there is one | [`pdfcer_gui_canvas::gesture::GestureOutcome::Cancelled`], arriving here as `escape_consumed` |
| 2 | a **guide drag in flight** | [`pdfcer_gui_canvas::guides::cancel_drag`] | its return value: `true` when there was one |
| 3a | a **measure pick**, a **markup vertex run**, a **text draft** or a **pending placement** in progress | [`pdfcer_gui_canvas::measure::escape`] / [`pdfcer_gui_canvas::markup::vertex::escape`] / [`pdfcer_gui_canvas::textedit::settle`] / [`pdfcer_gui_objectverbs::placing`] | its return value: `true` when there was one. A run long enough to author and a text draft are **written**; the rest are discarded |
| 3b | an **armed markup or measure tool** | [`pdfcer_gui_canvas::tool::disarm_markup`] / [`pdfcer_gui_canvas::tool::disarm_measure`] | its return value: `true` when there was one armed |
| — | the **armed text tool** is deliberately **not** a claimant — see below | — | — |
| 4 | an **armed region zoom** | [`pdfcer_gui_canvas::zoom::disarm_region_zoom`] | its return value: `true` when there was something to retire |
| 5 | the **selection ladder**, or the **text selection** | [`pdfcer_gui_canvas::selection::SelectionState::escape`] / clearing [`pdfcer_gui_canvas::textsel::TextSelection`] | it is last, so it acts only when none above did |
| 5b | a selected **markup, link or ce dimension**, or a selected **form field**: selections the ladder does not hold | `canvas::keys::escape_selection`, through `SelectionState::clear_annot` and `FieldAction::Select(None)` | acts only when the ladder reported `Nothing`, and traces `canvas-escape outcome=ClearedAnnotation` or `ClearedField` |

### Why the text selection shares rung 5 rather than taking a sixth

The two occupants of rung 5 can both be present. In **Edit**, an operator
can marquee some objects with the select tool, arm the text tool, sweep a
line, and hold both selections at once —
[`pdfcer_gui_canvas::textsel::takes_the_press`] gives a press its text meaning
on a disjunction, not on the single `Capabilities::edit_content` flag that
once made the two mutually exclusive by construction. `canvas::textsel` §3
records that exclusivity as a matter of **precedence** now.

The ordering within the rung is therefore real, and it is
**the text selection first.** Three reasons, in weight order:

1. **It is the more transient**, which is this table's own rule. A text range
   is made by the gesture the operator is performing right now and is
   destroyed by the very next edit anyway (`textsel` §7's epoch rule); an
   object selection survives edits, navigation, zoom and the mode change that
   hid it.
2. **It is what the operator just did.** Reaching this state requires arming
   a tool and sweeping, and the press that follows means the thing that press
   could plausibly be about.
3. **The content ladder has rungs and a text range has none**, which is the
   asymmetry the paragraph below already describes: clearing the text
   selection costs the operator one re-sweep, while ascending the object
   ladder loses the sub-path or node they had descended into. Given a
   choice, spend the press on the cheaper loss.

A rung of its own is not the answer. It would put a *precedence* between two
things that are the same act
— "clear what is selected" — expressed twice because this shell has two kinds
of selectable thing; and it would make a mode in which only one of them can
exist (Read, Review) look as though it had two rungs to climb. The rung is
"the selection"; which selection is answered by what is actually there.

Both branches obey L1 identically: one press clears, and a **second** press
then does nothing, because there is nothing left. That is deliberately
unlike the content ladder, whose first press *ascends* and whose second
clears — a text range has no rungs to ascend, since there is no larger unit
than the sweep the operator made and no smaller one they have descended into.

### Why the armed TEXT tool takes no rung at all

Rung 3b retires an armed markup or measure tool, so the obvious symmetry is a
third call beside them. It is deliberately absent, and the decision is
recorded here because its absence looks exactly like an omission.

**What rung 3b is actually for.** Both tools it retires paint a **crosshair**
that promises a gesture which *writes to the document*, and a mis-armed pen is
costly enough that the operator needs a universal way out of it. The text tool
paints an I-beam and promises a selection; it authors nothing (see
[`pdfcer_gui_canvas::tool::retire_forbidden`], which permits it in every mode for
the same reason). Nothing about it needs an emergency exit.

**What the rung would collide with.** Escape at rung 5 already means *clear
the selection* while this tool is armed, because clearing a text selection is
what rung 5's first branch does. A rung *below* that — which is where the
transience rule would put it, the tool being less transient than the range —
would make the second press silently move the operator from **sweeping text**
to **marqueeing objects** in Edit: a change of what the primary button means,
delivered by the key they pressed to clear something. One press, one effect
is satisfied; *one press, one **expected** effect* is not.

**What the reference applications do**, under the standing instruction to
match a drawing program, Acrobat and SolidWorks: a drawing program's Escape in the text tool
deselects and **stays in the tool**; Acrobat's Escape changes no tool; only
SolidWorks exits the active command. Two of three keep the tool, which is
what ships — and it is also the answer that needs no code.

The route out is the control that armed it: `view.tool_text` is a toggle, so
pressing it again returns to the select tool
([`pdfcer_gui_canvas::tool::toggle_text`]). That is the same *the button is
pressed, so pressing it un-presses it* rule the four markup buttons follow —
rung 3b is the **extra** affordance those tools get, not their only one.

### Why a run of clicks is TWO rungs rather than one

A markup **band** is a drag, so ending it and retiring the pen are already
separated by the table: the drag is claimant 1, the tool is claimant 3b. A
measure pick, a polyline, a polygon and a cloud are sequences of **clicks**,
so there is no drag for claimant 1 to cancel, and yet a run with points taken
is a gesture in flight. Without 3a, one Escape would settle the run *and* put
the tool down: two effects from one press, which L1 forbids.

Rung 3a **settles** the run; it does not always discard it.

| run | Escape at 3a |
|---|---|
| Polyline, Polygon, Cloud with enough corners | finishes it with the corners placed, as Finish does (`markup-finish via=escape`, `canvas-escape outcome=FinishedMarkupVertexRun`) |
| Perimeter, Length, Area, Circular with enough picks, or already finished and waiting for its placing click | commits the ce dimension with its text at the default place (`measure-finish via=escape`, `canvas-escape outcome=FinishedMeasureRun`) |
| any of the above with too few points, and Linear, Scale and TwoLine picks | discards it (`AbandonedMarkupVertexRun`, `AbandonedMeasurePick`) |

The open-ended runs are finished because that is how the operator ends them:
Escape is the conventional "done" for a chain of corners, and the result is
recovered by undo like any other commit. A fixed-arity pick has no partial
result to keep, so Escape still means "no" there.

A measure run commits directly rather than entering its placing click: that
click would be a gesture in flight, and the next Escape would discard the
ce dimension the first one had just kept.

[`pdfcer_gui_canvas::measure::escape`] and
[`pdfcer_gui_canvas::markup::vertex::escape`] share the rung rather than taking
one each: a measure tool and a markup tool cannot both be armed, so this is
one claimant expressed as two calls, the arrangement rung 3b uses for the two
`disarm` functions. The vertex run takes the pen from [`Keys`] to author what
it finishes.

Pressing Escape twice puts the tool down; pressing it once ends the run and
leaves the tool armed for the next one.

### Why a focused form field is rung 0, and why its rung is unlike every
other

It is numbered 0 rather than 1 because it does not merely *outrank* the
others — while it is live, **none of them can see the key at all**. A
focused field is an `egui::TextEdit`, so `Context::text_edit_focused` is
true, and that predicate is the first line of this very function
(`DEFECTS.md` D1's guard) as well as the gate `interact` builds the gesture
machine's `cancel` flag from. So the exclusion is **mechanical**, not
ordered, and there is no version of this table in which a marquee and a
half-typed field compete for one press.

What the rung is actually for is the *other* direction, and it is a real
hazard rather than a formality. `egui`'s own `TextEdit` surrenders focus on
Escape, and it does so **before** this function runs — so by the time the
guard above is asked, `text_edit_focused` is already false and the key
falls straight through to the selection ladder. One press would commit the
draft *and* ascend a rung: exactly the double effect L1 forbids, and exactly
the shape the `escape_consumed` flag was invented for one row down.
[`pdfcer_gui_canvas::forms::escape_spent`] is the same report-rather-than-
re-derive contract, read once and cleared by the reading.

### Where the markup tool sits, and why the transience rule does not
settle it

Row 1 needed **no change at all**, and that is the first thing to notice: a
markup band is a [`DragKind`](pdfcer_gui_canvas::gesture::DragKind), so a markup
drag in flight is already the *drag in flight* claimant, cancelled by the
existing branch, with no new mechanism and no second rule. Abandoning it
authors nothing — the annotation is only written by
[`crate::app::actions::Action::CommitMarkup`], which the release raises and
a cancellation never does.

Retiring the armed **tool** is a different act, and it needed a row. Its
placement is the one judgement call here, because the table's own rule does
not decide it: an armed markup tool is *less* transient than an armed region
zoom, not more. The zoom arming is a one-shot, spent by the very next drag;
the markup tool is a mode the operator stays in while they draw five
rectangles. On transience alone it would sit **below** the zoom.

It sits above it, and the deciding argument is the one the guide-versus-zoom
row already makes in the paragraph below: *"there is no reading of that press
under which they meant a zoom they armed earlier and have not used."* That
is true here twice over, and the second reason is mechanical rather than a
matter of intent — **while the markup tool is armed, the region zoom cannot
be reached at all.** [`pdfcer_gui_canvas::gesture::press_kind`] gives an armed
markup tool the primary drag unconditionally, so the armed zoom is inert for
as long as the pen is down. Spending the operator's Escape on retiring
something inert, while they are looking at an armed Rectangle button that
does not un-press, is one press with no visible effect — and the effect it
*does* have is on a control that lives on a different ribbon tab, where they
cannot see it.

So the ordering rule is unchanged and is simply not the one that applies to
this pair. What applies is the rule underneath it: **retire the thing the
operator could have meant.**

### Why a guide drag outranks an armed region zoom

Both are "something in flight", so the tie is broken by the rule itself:
**retire the most transient thing first.** A guide drag ends the moment
the pointer is released, and it is following the pointer *now*; an armed
region zoom persists across frames waiting for a drag that has not started.
An operator dragging a guide who presses Escape means the guide, and there
is no reading of that press under which they meant a zoom they armed
earlier and have not used.

A guide drag also does **not** reach [`pdfcer_gui_canvas::gesture`] — see that
module's header for why: a drag that did would move a guide *and* the
selection. So claimant 1 cannot speak for it, which is exactly why it needs
a row of its own rather than folding into `escape_consumed`.

Each claimant reports whether it took the key rather than the caller
guessing, because the caller cannot know: whether a drag exists is the
gesture machine's private state and whether a zoom is armed is the zoom
module's. A version that re-derived either here would be the version that
cancels a drag **and** ascends a rung — which is the defect the whole
arrangement exists to prevent, and which an operator experiences as losing
the sub-path they were editing every time they abandon a mis-aimed drag.

## Item notes

### `struct Keys`

# `DEFECTS.md` D1, from the other end

D1 is *"I can't even click on an object and delete it by hitting the
delete key."* Its cause was `ctx.egui_wants_keyboard_input()` — which means
*any* widget has focus, not *a text field has focus* — combined with a
canvas that takes focus on click. `app::keyboard` already carries the fix
(`ctx.text_edit_focused()`) and the regression test for it. This is the
**verb** the fixed key now reaches: without it, D1 would be fixed and
Delete would still do nothing, because there was no selection to delete
and nothing to delete it with.

The same guard is applied here rather than inherited, because this reads
the key itself. It has to: `app::keyboard::collect` runs before any widget
is built, and although the selection now lives on `OpenDoc` and is
therefore *reachable* from there (module docs, seam 1), moving these two
bindings into the keymap is a change to `app::keyboard`'s key table and its
tests — a separate change with its own argument about chord precedence,
not a consequence of this one. What the move already bought is the ribbon's
Delete: `PdfcerApp::dispatch_token` can now read the selection, so
`format.delete` raises the same action this does, from the same rule
([`pdfcer_gui_canvas::deleting::subject`]).

Backspace is bound alongside Delete because a laptop keyboard without a
dedicated Delete key is the common case, and every editor accepts both.

# `escape_consumed`, and why the gesture gets first refusal on the key

A drag in flight may be abandoned with Escape ([`gesture::GestureOutcome::Cancelled`]),
and that is the *same press* the ladder would otherwise read. One press must
have one effect — decision 025's L1, which is why Escape ascends exactly one
rung rather than collapsing the ladder — so when the gesture machine has
already spent the key, this is told and leaves it alone. The flag travels as
an argument rather than being re-derived here because the machine is the only
thing that knows whether there *was* a drag under the press; an Escape with an
idle pointer arrives here untouched and ascends, as it always did.

# `text_selection` — rung 5's other occupant

Passed as `&mut Option<_>` rather than being read back off the document,
because `canvas::interact` has taken it out by value for the duration of the
frame (the same move it makes for the object selection, and for the same
borrow reason). Clearing it needs nothing but the field: the *making* of a
text selection needs the page's extraction, which is why Ctrl+A and Ctrl+C
live in `canvas::textsel::keys` and only Escape lives here. See this module's
header on why it shares a rung with the ladder instead of taking a sixth.
Everything the key rungs need that is not the keyboard.

A struct because the list reached eight when the form-field Delete landed
(`OPERATOR_REQUESTS.md` **O53**), and eight positional parameters is a call
nobody can read — three of them are `bool`-ish and transposing two would
compile. `gesture::Press`, `resizing::Frame` and `dragroute::Frame` all took
the same shape for the same reason, so this is the local convention.

### `mod el_attempted`

`targets: None` has two causes and only one of them is honest:

| cause | `model_attempted` | what it means |
|---|---|---|
| the page would not decompose | `true` | a real limit; `Refusal::NoObjectModel` is the correct answer and the operator is owed a sentence |
| **nobody asked for it** | `false` | a working verb reachable by nothing, and a key that silently does nothing |

Carried so the second can be made **loud** rather than being reported
in the first's words. See the `debug_assert` at the decline site below,
and `canvas::modelneed` for why a frame might not have asked.

A plain `bool`, so the unit tests below pass `false` and still exercise
every rung of the ladder — they never reach the assert, because they
never supply a selection at a deeper rung without a provider.
