# `pdfcer-gui-dialoghost` — a dialog is an OS WINDOW

Modules: `opening` (a fresh opening, the window asked for, the keyboard),
`placement` (where it opens), `fit` (growing to the body), `owning` (which
window owns it), `footer` (Enter, Escape and the buttons), `pointerscripted`
(the harness's scripted pointer). The crate sits below every crate that opens
a window and does not depend on `pdfcer-gui-base`.


> *"Print dialogue box doesn't pop up in its own movable window. It is
> locked within the boundaries of the program's window. Like, I just assume
> you've been trained on a million lines of code and software that pops it
> up in its own window."*

He is right, and the last sentence is the diagnosis. `ui-conventions/dialogs.md`
G1 states the rule and states why immediate-mode toolkits get it wrong:

> **Why immediate-mode toolkits get this wrong.** Their in-viewport "window"
> widget is the path of least resistance — it looks like a dialog and is one
> function call. A real OS window needs a viewport/second-window API that is
> newer and more awkward. The default is wrong and nothing pushes back.

Every retained toolkit makes the OS window the **default** and the inline
panel the special case — `QDialog`, `NSWindow`, `ContentDialog` vs `Window`.
That default ordering is itself the guidance. This module restores it here:
calling [`Host::show`] is now as easy as calling `egui::Window::new`, so the
path of least resistance and the right answer are the same path.

## What an OS window buys, concretely

Not aesthetics. Four things an operator does with a print dialog:

1. **Move it off the document** to read the page underneath while choosing a
   range. An in-viewport window can be dragged to the edge and no further.
2. **Put it on the second monitor**, which is what a two-screen desk is for.
3. **Find it in the taskbar / Alt-Tab** when it has gone behind something.
4. **Resize it past the application window**, which matters for the print
   preview specifically: the preview is the point of the dialog and it is
   the first thing the 520 pt floor squeezes.

## It degrades, and that is deliberate rather than incidental

`Context::show_viewport_immediate` falls back to an **embedded** window —
literally the `egui::Window` this replaces — when the backend has no
multi-viewport renderer, which is the case on **web**. `MODES_AND_PANELS.md`
records the web fork as a live target, so a dialog host that only worked
natively would be a surface that vanishes on one of the two platforms.

The fallback is egui's, not ours: one code path, two renderings, and
[`Frame::class`] says which so a caller that genuinely must know can ask.
Nothing in this module branches on it except the position memory, which has
nothing to remember when the OS is not placing the window.

## G6 — it remembers where it was left

Position is held per dialog, keyed on the string [`Host::new`] was given,
and re-applied on the next open through `ViewportBuilder::with_position`.
**Nothing is remembered in the embedded fallback**, because egui places that
window and the OS does not.

It is stored in memory rather than on disk, deliberately. A position that
survived a restart would have to be validated against the *current* monitor
layout — G6 says so in the same breath — and a dialog that opens on a
monitor which is no longer attached is worse than one that opens centred.
Persisting it is a real feature with a real check to write; the session-long
version is the nine-tenths of it that costs nothing and cannot strand
anybody.

## THE HOST OWNS NO STATE, AND THAT IS WHAT MADE THE OTHER THIRTEEN
## DIALOGS ONE LINE EACH

The first version of this module kept the remembered position in a `Host`
**struct field**, which meant every dialog that wanted an OS window had to
grow a `host: Option<Host>` field, a `new_host()` constructor, and a
`take()`/put-back dance around the borrow — because `show` needed `&mut` on
the host while the closure it was handed needed `&mut` on the dialog.

That is fine for one dialog and it is a tax on thirteen. Worse, it made
`ShortcutsDialog` — a **unit struct**, deliberately stateless — impossible
to convert without giving it state it does not otherwise need.

So the position lives in `egui::Memory` keyed on the dialog's own id string,
`show` takes `&self`, and a `Host` is a **description** built fresh each
frame rather than an object with a lifetime. Three consequences, all wanted:

1. A conversion is one expression: `Host::new(…).show(ctx, |ui| …)`.
2. The memory **survives close-and-reopen**, which is what G6 actually asks
   for. The struct version lost the position the moment the dialog closed,
   and called that correct because it had no way to be otherwise.
3. There is no second copy of the position to go stale.

It is `insert_temp`, so it is session-scoped and never written to disk —
see the paragraph above for why that is the feature and not a shortcut.

## What this does NOT fix, said so it is a decision


This section read *"filed as a gap rather than papered over"* for a day. The
gap said: `eframe 0.35`'s `ViewportBuilder` has no owner or parent option —
`grep with_` over `egui/src/viewport.rs` returns thirty builders and none of
them is one — and `egui-winit` never passes down the parent relationship
egui itself tracks in `viewport_parents`. So a dialog could fall behind the
main window, which is *the* classic Windows bug.

**What closed it was a second symptom, not a second look.** The dialog
also **lost the keyboard a third of a second after opening**, measured with
both windows reporting their own focus, with the application asking for none
of it. The operator's version: *drag out a note box, type without clicking
the field first, and the words go nowhere.* Asking for focus again does not
work and that was tried — Windows refuses the foreground to a process that
does not already hold it.

**Ownership is not a request.** An owned window is by definition above its
owner and keeps activation as a property of the relationship. It is what
every native dialog on the machine already uses, which is why none of them
has either problem. The crate sets it through
[`native_window::own_window`], finding the child by title among **this
process's** windows — the crate that call lives in exists so that this
crate's `#![forbid(unsafe_code)]` survives.

`with_always_on_top` remains refused, and the reason is worth keeping now
that it is not the only option: this project's own RAG records an
always-on-top window swallowing the driven harness's clicks with
`SetForegroundWindow` still reporting success. Trading a rare confusion for
a class of undiagnosable harness failure was always a bad trade. Ownership
gets the z-order guarantee without the input trap.
- **G5, focus trapping and tab order.** An OS window gets keyboard focus of
  its own, which is most of what G5 asks for and is strictly better than the
  in-viewport version had. Ordered tab traversal and a focus trap are not
  asserted by anything and are still a gap.

## The diagnostic channel had to learn about viewports, and why

`pdfcer_gui_foundation::diag::ui_rect` publishes a named region's rectangle so a driven
check can aim at a control without guessing. Those rectangles are **relative
to the viewport that drew them**, and until this module existed there was
only one viewport, so the harness could add the main window's client origin
and be right.

A dialog in its own window breaks that silently — the coordinates stay
plausible and land somewhere else entirely, which is the exact shape of
defect `D:/dev/rag/egui/` records twice already. So [`Host::show`] publishes
`viewport-inner`, the child's own client rectangle in **desktop**
coordinates, and `ui_rect` tags every region it publishes with the viewport
that drew it. The harness then has both halves and can convert; it is also
the only way a check can *tell* that a dialog opened in its own window,
which is what makes G1 assertable rather than a matter of looking.

## Item notes

### `const BODY_MARGIN_PTS`

# Why a constant, and why it lives on the host

The operator's report — *"the print button that is so far off
in the corner it is touching the edge the window"* — was true of all
fourteen dialogs, because the `Ui` egui hands a viewport callback is the
window's root and nothing pads it. The main window never showed it: its
`CentralPanel` brings egui's own inner margin.

One number, owned here, so that fourteen dialogs cannot pick fourteen
values and so that nobody has to remember to pad theirs.

12 pt rather than egui's default 8: this shell's own `Metrics` use
`panel_padding` of 8-12 depending on preset, and a **dialog** is the one
surface where the window edge is a hard boundary rather than a seam onto
the next panel. Windows' own dialogs are roomier at the frame than at
internal gutters for the same reason.

It is deliberately NOT read from `Theme::of(ctx).metrics`, and that
is a real decision. This value is fed into [`Self::fit`], which sizes the
window; a metric that changes with the preset would change the window
size on a theme switch, and `fit` is the function whose doc comment
records an unbounded growth loop. A constant cannot participate in a
feedback loop.

### `fn each_dialog_gets_its_own_viewport`

A shared `ViewportId` is a shared OS window: the second dialog would
draw into the first one's frame, and which one you saw would depend on
draw order. Cheap to assert, and the failure is invisible until two
dialogs are open at once.

### `fn a_position_is_remembered_per_dialog`

The second half is the one worth a test. Two dialogs sharing a memory
key would drag each other around the desktop, and the key is derived
from the same string as the viewport id, so a mistake there is a
mistake in both places at once and invisible in either.

### `fn set_owner`

# Why a channel through `egui::Memory` and not an argument

Because the alternative is a fourteenth argument on thirteen call sites to
carry one fact that never varies. `eframe` hands the application window's
handle out **exactly once**, to `PdfcerApp` at start-up, and every dialog in
the program wants the same one; threading it by hand would be thirteen
opportunities to pass `None` and one dialog that quietly kept G3's
symptoms.

It is safe as a hidden channel for the reason most hidden channels are
not: **it has exactly one writer**, `app::frame`, on the frame path, and the
value is a constant for the life of the process. There is no ordering to get
wrong and no second producer to disagree with.

### `struct Host`

Held by the dialog it belongs to, so its lifetime is the dialog's — which is
what makes the position memory correct without anything having to clear it.
A dialog that is closed and reopened gets a fresh `Host` and therefore opens
where the platform puts it; a dialog that stays open across frames keeps the
position it has been dragged to.

### `fn new`

`id` must be unique and stable per dialog — `"print"`, `"insert-image"`.
It keys the OS window, and it is also what the diagnostic channel
publishes, so a driven check names the same string the code does.

### `fn opening_near`

# Why this exists: A16c


# What the host promises about the position, and what it does not

* It is honoured **only on the pass the window is created**, and only
  when there is nothing remembered — a position the operator dragged the
  dialog to always wins over one the program computed. G6 is unchanged.
* It is **clamped onto the application window**, so a caller may compute
  freely without knowing the desktop's size or which monitor the
  application is on, and cannot open a dialog half off the screen or over
  the ribbon. See `placement::opening`.
* It positions the window's **outer** corner, so the dialog lands about
  one title bar higher than a caller thinking in content coordinates
  imagines. This is a "roughly here" placement; a child window's
  decoration height is not knowable before the window exists.

A builder method rather than a fifth argument to [`Host::new`],
because having an opinion about where you open is the rare case: a
dialog raised from a menu has no reason to, and only one raised by a
gesture on the page does. Every dialog that does not care should not
have to pass `None` to say so. (Deliberately not stating how many do
care — a count written in prose beside the thing it counts is a claim
that decays, and this project has spent six corrections on that shape.)

### `fn show`

`add` is handed a `Ui` inside the window and may do anything an
`egui::Window`'s closure could. What it returns comes back untouched, so
a dialog that computes something while drawing does not need a field to
carry it out.

# Why the close signal comes back rather than through an `&mut bool`

`egui::Window::open(&mut bool)` is the idiom this replaces, and it has a
property worth losing: the flag is written *during* the draw, so a
caller reading it afterwards cannot tell whether the operator closed the
window or the caller's own code did. [`Frame::closed`] is a report about
this frame only, and the caller decides what closing means — which for
a dialog that is mid-transaction is not always "stop".

## Independent windows: `Host::independent`

A dialog is owned by the application window for as long as it is open. A
window marked `independent()` (the 3D viewer is the only one) is owned for
`owning::HOLD_SECS` (1.5 s) after it opens and then released by
`native_window::disown_window`. Released, it has its own taskbar button and
minimises, restores and goes behind without the application window, and the
application window minimises without it.

The hold exists for the focus defect described above: a window that is never
owned is handed the keyboard and loses the foreground back to the
application window a third of a second later. The hold outlasts that
window. While holding, the host asks for a repaint at the hold's end so the
release happens even on an idle window.

Traces: `dialog-owned title= owned=` for an ordinary dialog,
`dialog-independent title= holding= done=` for an independent one, each on
change.

Cost of independence: while the application window is minimised, eframe
throttles the repaints the application asks for, so an independent window
animates more slowly then. Read from eframe's source, not measured.
