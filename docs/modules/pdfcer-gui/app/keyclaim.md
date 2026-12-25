# `app::keyclaim` — Tab and the arrows taken from egui's focus walk

## Contract

An `egui::Plugin` whose `input_hook` runs on every viewport's raw input,
after the scripted pointer's and before `Focus::begin_pass`. It calls, in
order:

1. `canvas::textedit::claim_tab` — an open text draft, with no text field
   focused, takes a bare Tab as a typed tab (spaces to the next stop) and
   drops Shift+Tab and every Tab release.
2. `canvas::tabnav::claim` — a form-field or object ring that holds egui
   focus takes Tab and Shift+Tab as a ring step.
3. `canvas::textedit::hold_arrows` — while a draft is open and no text field
   is focused, locks the arrow keys on the widget that holds focus (a page's
   `pagefocus` seat), so `begin_pass` turns none of them into a directional
   focus move. The draft's own key handling still reads them. The lock is
   released on the frame the draft closes, if that widget still holds focus.

A press neither claims reaches egui and walks its focus ring as usual.

**The draft goes first.** While a draft is open the canvas keeps egui focus,
so the object ring's owner is still published; asked first, the ring would
take the Tab the draft types and select the page's first object instead.
`draft_keys` drives this order.

## Why a plugin

`Focus::begin_pass` latches a Tab into a focus move straight from
`RawInput.events`, before any application `ui` code runs. Consuming Tab
later removes the evidence and not the effect: focus still walks, onto the
first focusable widget of the frame — a Quick Access Toolbar button — and the
next Enter presses it. Inside a text draft that opened the file dialog.

`eframe::App::raw_input_hook` also runs before the latch, but it runs before
every plugin too, so it never sees the scripted pointer's events. A plugin
registered after the script sees a driven Tab exactly as it sees an OS one,
which is what lets `ui-verify` measure the operator's route.

It knows nothing about forms, objects or text: whether a surface owns the
press is decided inside the two claim functions.

## Why the arrows too

`Memory::begin_pass` turns any unmodified arrow press into a directional
focus move unless the focused widget's `EventFilter` claims it. A click on a
page gives that page's seat focus, so in a draft the arrows walked focus to
the next page's seat or a ribbon button (the highlight Ken saw), and the next
Enter pressed whatever it landed on — Save As, in the driven reproduction.
`set_focus_lock_filter` is the only per-widget claim egui offers, and it
applies only to a widget that held focus last frame and still does, which
the seat does from the frame after the click.

## Escape leaving a text field

egui drops keyboard focus on a bare Escape in `Focus::begin_pass`, before any
widget runs, so on that pass `text_edit_focused()` is false everywhere. The
input hook runs earlier and still sees the focused id: when it is a
`TextEdit` and the input holds a bare Escape, the id is stored for the pass
and `escaped_field` returns it. The canvas Escape ladder yields while it is
set, so leaving a field does not also clear the selection; a field that sends
on Escape compares the id with its own and sends its draft on that pass.

## Trace

| line | when |
|---|---|
| `keyboard-focus to=<hex id\|none> draft=<bool>` | egui's focused widget changed, root viewport, read at end of pass |

## Verified by

`ui-verify` check `arrows_in_a_text_draft_stay_with_the_caret`
(`docs/modules/ui-verify-text/checks/draft_arrows.md`); the Escape note by
`a_dimensions_override_box_takes_lines_and_symbols`.
