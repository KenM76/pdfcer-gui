# `app::status::decline::record` — every writer of the decline slot

**The recording half of [`super`].**

## Why this is the seam, and not a cut anywhere convenient

[`super`] answers two questions that share a store and nothing else:

| question | where it is now answered |
|---|---|
| *what is a decline, and how long does it owe its sentence?* | [`super`] — the [`Declined`] enum, `still_true`, `line`, `retire`, `live`, `show` |
| *who says one, and from which phase?* | **here** — one constructor per source of truth |

The second is a family of twenty-odd functions whose whole content is a
one-line write plus the argument for **where it is called from** — dispatch
or apply, before the verb or inside it — and that argument is the same
argument twenty times over. It reads better as a file about recording than
as a tail on a file about retirement.

`decline/floor.rs` and `decline/textedit.rs` are recorders too, so the
arrangement is regular rather than invented for this file. Those two keep
files of their own because each carries an argument of its own (the floor's
ordering rule; the text caret's channel argument) that would be buried in a
file of twenty siblings.

## Re-exported, so no call site names this module

[`super`] carries `pub(crate) use record::*;`, so every `decline::record_*`
call in the crate resolves through the parent. A split that also renamed
its callers could not be reviewed as a split.

**Written unconditionally, overwriting whatever was live**, everywhere in
this file. `LAST` is a slot rather than a queue precisely so the most recent
answer is the visible one — see [`super::record_text_style`]'s rule, and
`decline/textedit.rs`'s restatement of why it matters for a control an
operator presses twice.

## Item notes

### `fn record_declined`

The recorder the field verbs reach as `pdfcer_gui_forms::actions::Host::decline`.
They live in another crate and name the refusal themselves, so the
per-refusal reasoning sits with each call site, in
`docs/modules/pdfcer-gui-forms/actions.md` and its `actions/` siblings.

### `fn record`

**Written unconditionally**, including for a grant, which stores `None`.
That mirrors `crate::app::actions::record_edit_disclosure`'s discipline:
the slot never holds a sentence whose only defence against being shown is a
filter somewhere else. A zoom that *worked* silences a decline immediately,
on the same call, rather than relying on [`retire`] having been reached.

Called from `crate::app::dispatch`'s `view.zoom_selection` arm — which is
still routing rather than computing: it hands over the value the verb
returned and decides nothing about it.

### `fn record_text_style`

Called from `crate::app::actions::textstyle`, in the **apply** phase like
[`record_save_failure`] rather than in the dispatcher — the refusal comes
from the engine, which is only reached once the action is being applied.

A constructor of its own rather than a second argument to [`record`]:
[`record`] converts a `ZoomOutcome` and this has no outcome to convert. One
constructor per source of truth is what keeps this enum from acquiring a
`From` impl for every type in the crate.

### `fn record_flatten_certified`

Called from the dispatch arm rather than from the apply phase, unlike
[`record_save_failure`], because the refusal is knowable **before** the
action is raised — `flatten_refusal` is a query — and raising an action the
apply arm would then have to refuse would put the same rule in two places.

### `fn record_custom_stamp_unavailable`

Called from two places in `crate::app::actions::customstamp`, one on
each side of the funnel: the collection is opened *before* `vector_edit`
(a `DocumentView` must outlive the borrow), and the page is asked for
*inside* it. That is why this recorder takes a reason rather than being
split in two — the two call sites are an artefact of where a borrow ends,
not two different things to say.

It is the *verb speaking first*, in `vector_edit`'s sense: the inner call
records this and then returns the engine's error, so the funnel's floor
yields to it and the operator gets the sentence that names a remedy instead
of `Declined::EditRefused`'s floor, which names none.

### `fn record_node_tool_needs_edit_mode`

Called from `PdfcerApp::dispatch_command`'s `view.tool_node` arm, beside the
trace it already wrote. The trace stays: it names the id and the reason for
a reader of a machine they cannot see, and this names the remedy for the
operator in front of it. Two audiences, two lines, one event.

### `fn record_vertex_edit_refused`

Called from `canvas::dimdrag::count_edit` on the release frame of a
count-editing drag whose preflight refused, beside the trace it writes on
the same frame. Two audiences, two lines, one event — the split
[`record_node_tool_needs_edit_mode`] states.

This is the **only** report of that refusal. The gesture preflights, so
no action is raised, no funnel is entered and no `EditRefused` is recorded;
if this call is removed the operator gets a drag that does nothing and says
nothing, which is the exact defect the variant exists for.

### `fn record_bookmark_move_refused`

The whole point of the function, stated for whoever adds the next
refusal to this gesture: **a refusal must be a sentence, never a silence.**
A drag that is released and does nothing is this project's founding defect
shape, and a bookmark drag is the worst instance of it — the row leaves the
operator's pointer during the gesture, so a silence reads as *"it moved and
I cannot find it"*, which is a state this very feature can genuinely
produce.

Called from **inside** the `vector_edit` closure, one position rather
than [`record_rotate`]'s two, and the difference is worth stating: the
shell-side condition that gesture words from the canvas — *"this landing is
inside the thing you are dragging"* — is one the **engine** also refuses by
name, so there is nothing left for the panel to say and nothing gained by a
second door. The panel's forecast of it drives the caret and stops there.
See [`Declined::BookmarkMoveIntoOwnSubtree`].

`own_subtree` chooses between the two variants. A `bool` rather than the
`EditError` itself, so this module stays free of the engine's error type —
the same shape [`record_resize_not_rebuildable`] takes, and for the same
reason: what reaches the bar is a sentence, and which sentence is the only
fact that has to cross the boundary.

### `fn record_resize_not_rebuildable`

Called from **inside** the `vector_edit` closure, which is unusual and is
the honest place for it: whether an appearance is pdfcer's own is not
knowable before the call, so — unlike [`record_flatten_certified`], whose
refusal is a query — this one can only be recognised from the error the verb
returns. `record_save_failure` is called from the apply phase for the same
reason.

### `fn record_resize_fixed_size_marker`

Called from the same place as [`record_resize_not_rebuildable`], for the
same reason: what the annotation IS is only knowable from the error the
verb returns. The `bool` rather than the engine's `why` string keeps this
module free of the engine's prose, as every other constructor here does.

### `fn record_rotate`

The whole point of the function, stated for whoever adds the next
refusal to `RotateRefusal`: **a refusal must be a sentence, never a
silence.** A rotate handle that is dragged, released, and does nothing with
no explanation is this project's founding defect shape, and every resize
grip is one drag away from the same fault.

Called from **two positions**, deliberately, and the split is the same
one this module already draws twice:

| caller | when | precedent |
|---|---|---|
| `canvas::rotating` | before any verb, for `NoDimensionRecord` — a condition the shell can **query** | [`record_flatten_certified`] |
| `app::actions::annots` | inside the `vector_edit` closure, for what the **engine** returns | [`record_resize_not_rebuildable`] |

A shell-side condition raised from the apply phase would put the same rule
in two places; an engine-side one raised from the dispatcher would be a
guess about a call that has not happened yet.

### `fn record_unshare`

Called from **three positions**, extending [`record_rotate`]'s split:
`app::dispatch::format` records `NothingInAForm` from the **selection**
([`record_inside_form`]'s placement); `app::actions::xobject::fanout`
records `NotShared` from the **document**, after one page walk on the press
and before `vector_edit`; and `xobject::unshare` records what the **engine**
returns from inside the closure ([`record_resize_not_rebuildable`]'s).

**There is deliberately no matching "it worked" call**, unlike
[`record`], which writes `None` on a grant. This verb's success is narrated
instead — `crate::text::unshare::unshared`, carried out through
`vector_edit`'s **disclosure** list rather than through this store, because
a disclosure and a decline are different speech acts and this module's
header forbids sharing a slot between them.

### `fn record_save_failure`

Called from `crate::app::save::write_and_report`, which is in the **apply**
phase rather than in the dispatcher — the one difference from [`record`]'s
call site, and it is why this is a separate entry point rather than a second
argument to that one. [`retire`] runs at the top of `dispatch_command`, so a
sentence recorded during the apply of the *same* frame survives it: the
order is dispatch (retire, raise the action) → apply (write, record) → next
frame (the bar draws it) → the operator's next command (retire).

Unconditional, and there is deliberately no matching "the save worked" call
that stores `None`. A successful save-a-copy produces a file at a path the
operator typed into a dialog they were looking at, which is the most visible
confirmation this application has; adding a sentence for it would narrate
what they just did. Two saves in a row, one failing and one succeeding, are
still handled — the second press retires the first's sentence through
[`retire`] before its own arm runs.

### `fn record_settings_not_saved`

Called from `crate::app::settings_window::save_settings`, and **only** on
the failure path — there is deliberately no matching "the settings saved"
call. A successful settings save is not narrated for the same reason a
successful save-a-copy is not: the operator pressed a button in a window
they were looking at, the window closed, and a sentence telling them so
would narrate what they just did.

# What must be true at the call site before this is reached

The configuration has **already been adopted**. That ordering is the whole
meaning of [`Declined::SettingsNotSaved`]'s sentence, and calling this
before the adoption — or instead of it — would make the sentence a lie in
the more damaging direction: the operator would be told their choice is
in force for this session when it is not.

### `fn record_history_empty`

Called from `crate::app::actions::apply`'s history arm — the **apply**
phase, exactly as [`record_save_failure`] is, and for the same reason: the
arm that can tell is the one holding the session, and [`retire`] runs at the
top of `dispatch_command`, so a sentence recorded during the apply of the
same frame survives it.

# Why the dispatcher does not decide this

It could: `PdfcerApp` has the session, and `view.zoom_selection` sets the
precedent of a dispatch arm recording an outcome. It must not, because the
dispatcher's arms **route**, and "is there anything to
undo?" is a question about the document that the apply phase has to ask
anyway before it touches the session. Asking it in both places is how the
greyed control and the sentence come to disagree.

**`Declined` is the parameter rather than a `bool`**, so the call site reads
as the state it is reporting and a third stack would not silently become a
fourth meaning of `true`. Only the two history variants are constructible
here in practice; passing anything else records a decline the arm did not
mean, which is why the two callers are one arm apart in one function.

### `fn record_markup_node_refused`

Called from `app::actions::apply`'s `AnnotAction::DeclineNodeEdit` arm,
which is where the canvas's gesture and `annotnodes::explain_unreshapable`
both land. Two raisers, one recorder, because they are one event from the
operator's side: *I looked for a node edit and did not get one.*

This is the **only** report of that refusal. The gesture preflights
through `EditSession::reshape_annotation_preview`, so no action reaches an
engine verb, no funnel is entered and no `EditRefused` is recorded; if this
call is removed the operator gets a drag that does nothing and says nothing,
which is the exact defect the variant exists for.
