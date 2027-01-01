# `renderworker` — rasterization on a background thread

One job: keep a slow page from freezing the application. This module
owns the worker thread, the channel, the cancellation token and the
generation counter; [`crate::raster`] owns the texture upload
on the far side of that seam.

The measured numbers below are the evidence for the design and must not
be paraphrased away: **six rapid zoom steps start six generations and
complete one.**

## Why this exists, and what it is NOT

**It does not make anything faster.** A page that took 10 s still
takes 10 s. What changes is that the 10 s is spent on a thread the
operator is not waiting on, so the window keeps repainting, the
zoom keeps responding, and the render can be abandoned.

The evidence that justifies it: a real CAD sheet measures **~10 s at 1×
and ~58 s at 2×** when rasterized inline on the UI thread. At those
numbers the application does not render slowly — it stops answering.

## The three things that make it correct

**A generation counter.** A worker that finishes after its request
was superseded must have its result *discarded*, not painted. Every
spawn takes the next generation; a reply whose generation is not the
current one is dropped. Without this, releasing a zoom gesture would
paint whichever render happened to finish last rather than the one
that matches the screen.

**Cancellation that stops work.** [`RenderCancel`] is polled between
content-stream operators, so a superseded render abandons the page
rather than running to completion and having its output thrown away.
At 58 s a discarded result still occupies a core and still delays
whatever the operator asked for next. Measured: **28.9 ms** from
`cancel()` to thread exit mid-render, against **10,367 ms** to let
one finish.

**A bounded in-frame wait.** See [`RenderWorker::spawn`] — this is
what keeps a fast page indistinguishable from the synchronous
behaviour it replaces.

## What this module does not decide

Whether, and how, the canvas discloses that it is showing a stale
picture. That is a shell question and it lives in the shell, not here.
This module only reports, via [`RenderWorker::in_flight_since`], how
long the current render has been outstanding, so the shell can decide.

## The staleness keys, and the rule that governs adding one

**A key lands in the same commit as the surface that varies it, never
earlier and never later.** Both halves of that matter:

- Without the key, the cached texture does not invalidate and the
  operator-facing control **silently does nothing**. That is the failure
  mode to expect here — not a crash, a control that appears inert.
- With the key but no surface, the request carries a constant and the
  comparison carries an untriggerable branch, which is the "no state a
  surface can reach" invariant broken from the other side.

`font_env_generation` is the one input this module deliberately does not
key on. Nothing in this build lets an operator name a font folder, so the
bundled [`pdfcer_render::FontEnvironment`] is the only environment any
render can use and a generation counter over it would count to one and
stop. It lands with the font-folder surface, under the rule above.

### The other half of the invalidation, which is NOT in this module

A key on the *request* only stops the worker from de-duplicating two
genuinely different renders. It does not, on its own, make the shell ask
for the second one: the shell decides "the cached texture is stale" by
comparing the texture's own key against the one it wants. That comparison
lives in [`crate::app::state::PdfcerApp::settle_and_rasterize`], and it
reads **this same [`RenderKey`]**, recorded on
[`crate::raster::PageTexture`] when the pixels were uploaded.

That is deliberate and it is the structural half of the guarantee. Two
independent comparisons — one in the shell, one here — would let a third
key be added to one and not the other, compile, run, and produce exactly
the inert control described above. There is **one** key type, constructed
by **one** function ([`RenderKey::new`]), so adding a field to it changes
both sides at once.

`cmyk_intent`, `fonts` and `view_magnification` are not on the request at
all. All three have correct defaults in [`pdfcer_render::RenderOptions`]
(the operator-ruled `NeutralBlack` intent, the bundled font environment,
and `None` = the print-correct `/D`-initial optional-content state), and
no surface varies any of them, so they are left to that default and
travel on the request when a settings surface exists to move them.

**`view_magnification` deserves one extra sentence**, because it looks
adjacent to `layers_generation` and is not. §8.11.4.4's usage
applications recompute a layer's state from the zoom, and §8.11.4.5
forbids a print or aggregate path from applying them at all (core API
trap T-12.8). Leaving it `None` is therefore the *print-correct* answer
rather than a gap — and if a viewer ever opts in, it needs no new key of
its own, because it is a pure function of `raster_scale`, which is
already compared.

## The files

| file | holds |
|---|---|
| `renderworker.rs` | `RenderWorker`: the slot, the in-frame wait, polling, cancelling |
| `renderworker/request.rs` | `RenderRequest`, the owned inputs of one render |
| `renderworker/draw.rs` | the worker body: options, the card's turn, the raster, the refusal |
| `renderworker/outcome.rs` | `RenderedPixels`, `RenderRefusal` and what a worker sends back |
| `renderworker/background.rs` | a render for a page nobody is looking at yet |
| `renderworker/ink.rs`, `renderworker/key.rs` | each has its own page |

## Item notes

### `RenderRequest::render_options`

The settings funnel, `pdfcer_gui_base::settings::SettingsExt::render_options`,
handed in as a function because it lives above this crate. Each caller that
builds a request passes that function and nothing else, and the worker calls it
on its own thread. It is a plain `fn`, so it cannot capture a live setting: the
request's own `settings` snapshot is all it sees.

### `fn bad_raster_size`

`pdfcer_render::RenderError::BadRasterSize` covers two opposite conditions, and
which one it was is read from the two numbers it carries, never from its prose:

| numbers | meaning | refusal |
|---|---|---|
| either is 0 | the page box has no area, or the scale is tiny | `NoArea`; no zoom ceiling is learned |
| either is above `MAX_PIXMAP_EDGE` | further in than a pixmap can hold | beyond the rasteriser; a ceiling is learned |
| neither | a reason this shell does not know | the engine's sentence; no ceiling |

An empty size learned as a ceiling would pin the zoom near zero, so the first
row is tested first. The predicates match the engine's guard exactly: a pixmap
of `MAX_PIXMAP_EDGE` is allowed, so the comparison is `>`.

### `const IN_FRAME_BUDGET`

# Why a blocking wait is the right answer here

The requirement is that a page rasterizing in milliseconds behaves
exactly as it did when rendering was synchronous — no flash, no
spinner, no frame of stale content. Handing every render to a worker
and collecting it next frame would cost such a page one frame of
staleness for no benefit.

So the spawn waits briefly and collects the result inline when it
arrives. One frame at 60 Hz is ~16.7 ms; this is deliberately under
that, so even in the worst case the wait cannot itself drop a frame.
A page that beats the deadline never touches the asynchronous path
at all, and a page that misses it hands control back to the event
loop after a delay the operator cannot perceive.

This is the one place the UI thread blocks on rendering, it is
bounded by a constant, and the bound is the whole point.

### `fn the_same_request_twice_is_recognised_as_the_same_render`

# Why this is the load-bearing test and not bookkeeping

The shell re-runs its staleness check every frame, and while a
background render is in flight the cached texture has not been
replaced — so the check keeps saying "stale" and keeps asking
for the same render. `spawn` recognises that request as the one
already running *only* through this equality.

If it fails, every frame cancels the render the previous frame
started and begins an identical one. A page slower than a single
frame then **never finishes at all** — which is strictly worse
than the freeze this module was written to remove, and it would
look like a hang rather than a bug.

### `fn changing_any_single_render_input_makes_a_different_key`

The test above cannot distinguish a correct `RenderKey` from one
that compares nothing at all and reports every pair as equal — and
that failure is not hypothetical. A key that ignored a field would
make the guard swallow a *genuine* new request: change the zoom,
and the shell would decline to re-render because it believes the
in-flight job already covers it. The page would stop responding to
zoom entirely.

So each field is varied one at a time. Dropping any single field
from `RenderKey`'s `PartialEq` fails exactly one of these — and
each key this struct grows (see the module docs) must add its own
line here in the same commit.

### `fn a_region_is_part_of_the_key`

The region tier rasterizes the viewport rather than the page, so two
rasters of the same page at the same scale can show different parts of
it. If the region were not in the key the cache would serve the first
for every position: **the operator pans and the picture does not move**,
with nothing reporting an error, because from the cache's side every
request was a hit.

That is the worst shape of defect this project keeps finding — silent,
and indistinguishable from a frozen canvas.

### `fn every_render_input_is_either_discrete_or_the_scale`

[`RenderKey::discrete_inputs`] and [`RenderKey::scale_bits`] are how
the shell decides whether a change re-rasterizes **now** or waits out
the zoom debounce. A field that appears in neither is a change the
shell cannot see at all: the key would compare unequal, the worker
would happily run the new render — and nothing would ever ask for it,
because the texture would still look current.

That is not the same failure as an uncompared field, and it is worse:
the module's own key would be *correct* while the picture stayed
wrong, so the obvious place to look would be the innocent one.

Each field is varied one at a time and the pair is asserted to move.
A key this struct grows must add its line here in the same commit,
exactly as it must to the test above.

### `fn the_render_key_moves_when_line_weights_are_turned_off`

# The vacuous test this must not become, and it is the likeliest mistake

A test that `view.line_weights` is *plumbed* — that the request carries
it and the worker assigns it — **passes on a build where the cache
serves the old picture.** The operator presses the button, the strip
reports a hit, the texture drawn under `Actual` is drawn again, and
nothing anywhere reports an error. From his chair that is *"the button
never worked"*, which is the sentence O137 exists to answer, arriving
for a second reason.

So the property asserted is not "the field reaches the renderer". It is
**the key moves**, in both of the ways the shell compares keys:

* `RenderKey` equality, which `renderstrip` uses to decide whether a
  cached raster may be served at all; and
* [`RenderKey::discrete_inputs`], which `app::settle` uses to decide
  whether to re-rasterize **at once** rather than after `ZOOM_SETTLE`.

The second matters on its own: a stroke display that landed in the
*scale* category would make the toggle take 150 ms to do anything, on a
control whose entire complaint history is that it did nothing.

And the reverse, so the test cannot pass by making every key unequal:
two keys that agree about line weights and about everything else must
still be equal.

### `fn only_the_raster_scale_is_debounced`

The other half of the split, asserted from the other side: if a
discrete input leaked into the scale category it would inherit the
150 ms zoom debounce, and a click on the annotation toggle would take
a fifth of a second to do anything for no reason an operator could
see. If the scale leaked into the discrete category, every notch of a
wheel gesture would rasterize a CAD sheet — the behaviour
`ZOOM_SETTLE` exists to remove.

### `fn a_one_bit_scale_difference_is_a_different_render`

Comparing `f32` by bit pattern rather than by a tolerance is
deliberate. The shell derives `raster_scale` from the same
arithmetic each frame, so an unchanged zoom yields bit-identical
values and the guard holds; but any difference at all means the
shell has asked for a different picture, and a tolerance would
silently serve it the wrong one.

### `fn an_idle_worker_reports_nothing_in_flight`

Guards the status-bar staleness disclosure against its most
embarrassing failure mode: announcing that the canvas is behind
when nothing is rendering.

### `fn cancelling_an_idle_worker_is_a_harmless_no_op`

The `Drop` impl exists because closing a document must not leave a
58-second render running against a session nobody can see. There is
no page to render in a unit test, so what is checked is the weaker
but still meaningful property that the teardown path is reachable
and idempotent on an idle worker — a `cancel_in_flight` that
panicked or blocked on an empty slot would hang every close.

### `fn the_region_round_trips_bit_exactly`

The placement is computed from what comes back out, and the render was
run from what went in. A rounding step between them is a rounding step
between the pixels and where they are drawn — which at a high zoom is a
visible offset (O24c).

### `fn neighbouring_regions_stay_distinguishable`

This is what lets a held texture be placed by the region it is a
picture of while the shell is already asking for the next one. If the
accessor returned the shell's wanted region — or if the builder
mutated in place and both keys ended up agreeing — the placement would
silently follow the request instead of the pixels, which is the exact
shape of the defect this pair exists to prevent.

### `struct RenderedPixels`

The worker produces pixels; it does not touch egui. Texture upload
needs an `egui::Context` and belongs on the UI thread, which is also
what keeps this module free of any GUI type beyond the ones the
shell hands back.

### `struct RenderRefusal`

# Why a refusal is typed and not a bare `String` — `OPERATOR_REQUESTS.md` O186

The operator:

> *"If this error is caused by some other limitation that will always
> happen, zoom should stop at the limit and not end up showing an error —
> the canvas will just stop zooming in and can still function."*

That ruling is only executable if the shell can tell **this page cannot be
rasterized any further** apart from **this page is broken**. Both arrive
here as an `Err`, and a sentence is exactly the wrong thing to branch on:
never substring-match another crate's prose, because a narrowing upstream
leaves the words in place and shrinks the condition underneath them.

So the category travels beside the sentence, typed, set in exactly the two
arms of `draw::refusal_of` that know it.

## The sentence is still the operator's, not the engine's

`message` is always one of [`crate::text`]'s strings. It is built here, on
the worker side, because this is the one place that can see which
`RenderError` variant arrived; it is never `RenderError::to_string()` for
the two refusals below, and for everything else the pass-through arm's own
comment explains why repeating the engine is the honest answer.

### `struct RenderWorker`

Deliberately single-slot: the canvas shows one page at one scale, so
a second concurrent render is always a superseded first one. Keeping
a queue would mean deciding which of several stale results to paint,
which is a question with no good answer.

### `struct RenderRequest`

`DocumentView<'a>` borrows its graph, so the worker cannot be handed
one — it is handed the `Arc<EditSession>` and calls `view()` on the
far side, where the borrow stays local to the closure. That is the
whole reason the open document's session is an `Arc`, and the reason
`ObjectGraph` had to gain `Send + Sync` in the engine.

### `fn spawn`

Returns `Some` when the render finished inside
[`IN_FRAME_BUDGET`] — the fast path, which behaves exactly as
the previous synchronous code did. Returns `None` when it is
still running, in which case the shell should keep drawing the
previous texture and call [`Self::poll`] on later frames.

Cancels the previous render *before* spawning rather than after:
two rasterizations of a CAD page competing for cores make both
slower, and the old one's output is already known to be unwanted.

### `fn in_flight_since`

The shell uses this to decide whether the canvas has been stale
long enough to say so. Returning the duration rather than a
boolean keeps the threshold — a presentation decision — out of
this module.

### `fn rendering_key`

Two callers need it:

* a page that is being drawn *now* says so
  ([`crate::renderstrip::PageState::Drawing`]) rather than saying it
  is waiting, because those are different promises to the operator;
* a **failure** arrives from the worker as a bare message with no key
  of its own, so the page it is about has to be read from the slot
  before [`Self::poll`] takes it. Without that, a strip page that would
  not draw would be attributed to the current page and blank the whole
  canvas.

Returns the whole key rather than the page index because the second
caller files the failure under it, and a key rebuilt at that call site
could disagree with the one the render actually ran from.

### `fn cancel_and_wait`

**This is the choke point that makes `Arc<EditSession>`
workable.** A worker holds a clone of the session for as long as
it renders, so `Arc::get_mut` fails while one is running. Every
mutation must go through a path that calls this first — so by the
time any edit touches the session, the render holding the other
reference has exited.

The alternative rulings were rejected with numbers: blocking the
edit until the render finishes costs up to 58 s, which is the
freeze this whole module exists to remove; snapshotting the
session would need a public deep-copy impl on `EditSession`
(which is not `Clone`) and would copy the document per edit.
Cancel-then-mutate costs the measured **28.9 ms** of teardown.

## Trace

`render-inline gen= ms= async=0 ink= notdef=` for a page small enough to render on
the frame, `render-async-done gen= ms= outcome= ink= notdef=` for one rendered
off it. `notdef=` is the raster's `glyphs_notdef` — glyphs drawn as `.notdef`,
the squares an operator sees — and `-1` when there is no raster (cancelled or
failed).
