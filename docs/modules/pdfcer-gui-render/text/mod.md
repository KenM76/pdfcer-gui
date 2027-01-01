# `text` — what the renderer says when there is no picture

The sentences an undrawn page shows, and `render_refusal`, which maps a typed
`RefusalReason` to one of them. They live with the renderer because the refusal
does: the match in `render_refusal` is exhaustive, so a new reason cannot be
added without its sentence.

`text::card` (which way a page was drawn) has its own page. `text::cardstatus`
is the graphics-card window's wording.

## Item notes

### `fn canvas_render_failed`

The document stays open. One page that will not draw is not a reason to
close a file the operator can still navigate, and it is not the same
event as a file that would not load — hence a distinct message rather
than reusing `pdfcer_gui_base::text::open_failed`.

`detail` is `pdfcer-render`'s own error `Display`, passed through rather
than rewritten: the renderer's errors are structured, specific
diagnostics — a content stream that would not decode names the object
that would not decode — and replacing one with "an error occurred" throws
away the only part of the sentence that helps.


It read: *"the renderer's errors are structured, specific diagnostics
('requested raster size 115200x86400 exceeds MAX_PIXMAP_EDGE')"*. That is
`pdfcer_render::RenderError::BadRasterSize`, and on 2026-09-12 the operator
reported seeing exactly it, painted across a site plan he was editing
(`OPERATOR_REQUESTS.md` O186). Two pixel counts are a precise fact about a
pixmap and no instruction at all to a man looking at a blank sheet.

So `crate::renderworker` now takes that variant out of the pass-through
and gives it one of this module's own sentences. The example is kept here
inverted rather than deleted, because the **rule** in the paragraph above is
still right — repeat the engine where it knows more than the shell does —
and the way it goes wrong is to repeat the engine where the shell knows what
the operator should DO.

### `fn canvas_zoom_past_rasterizer`

# What it covers


# Why the engine's `Display` is deliberately thrown away here


**Until `Pass 296.5` (`4f6f5a5`)**, `RasterizerLimit`'s `Display` was
`"the rasterizer cannot work at scale {scale}: {panic_message}"`, where
`panic_message` is **third-party panic text from `tiny-skia`** — e.g.
*"range start index 442613758592 out of range for slice of length
1088737"*. The reply that shipped the variant said outright that it *"is
third-party text and explicitly not a contract, so please do not match on
it"*, in the same breath as putting it in the message. This shell wrote a
named arm to stop it reaching a canvas and reported the workaround under
decision 058; the engine treated that as the defect report it was and took
the panic text out. **The `Display` is now `"the rasterizer cannot work at
scale {scale}"`, and nothing would leak if this function did not exist.**

⇒ **It still exists, on the half of the argument that was never about the
leak.** The engine's sentence is a *fact about the renderer*; this one is
an *instruction to an operator*. A man looking at a blank drawing cannot
act on "the rasterizer cannot work at scale 8053069" — he can act on "zoom
out", and he needs to be told his page is undamaged. Passing the engine's
sentence through now would be correct, contract-respecting, and useless.

The diagnosis still goes to a `diag::trace` — where it is exactly as useful
as the reply intended, and where the deliberately-unsilenced panic hook has
already printed it — and the operator gets the half of the event that is
actionable: **zoom out**.

# Why it names no number

The engine measured the first failing scale across six page geometries and
got three distinct values **ordering with nothing**: an E-size sheet fails
at 284,964 while a business card and an A1 sheet share 8,053,069, and the
largest sheet is the most fragile. There is therefore no threshold this
sentence could honestly quote, and `MAX_GUARANTEED_REGION_SCALE` is
published as a floor rather than a ceiling for that reason. "Zoom out"
is true at every geometry; "zoom out below X" would be invented.

# Why it says the page is unchanged

A refusal that appears where a picture was is read as damage. It is not:
nothing was written, nothing was edited, and the same page at a lower zoom
draws exactly as it did before. Saying so costs one clause and removes the
question.

### `fn canvas_page_drawing`

Present tense and an ellipsis, because something is happening and it will
finish. Distinguished from [`canvas_page_waiting`] so that a strip filling
in slowly looks like progress rather than like a stall — on the benchmark
CAD sheet one page takes over a second, and a row of identical "not drawn"
labels would give the operator no way to tell a working renderer from a
stuck one.

### `fn canvas_page_waiting`

"Not drawn yet" rather than "loading" or a bare page number: it says
plainly that the absence is pdfcer's doing and is temporary, which is the
whole difference between this and a blank rectangle. No ellipsis, because
nothing is happening to *this* page at this moment — the ellipsis belongs
to [`canvas_page_drawing`], and spending it here would make the two
indistinguishable.

### `fn canvas_page_beyond_raster`

# Why this is not [`canvas_page_waiting`], and why that mattered


> *"This page could not be drawn. requested raster size 50411508x32619210
> is empty or exceeds MAX_PIXMAP_EDGE"*

painted across a neighbouring sheet. That was [`canvas_page_refused`]
carrying `pdfcer-render`'s own sentence, which is the right thing to do for
a page that is *broken* and the wrong thing for a page that is merely
**further in than the renderer's pixmap ceiling** — nothing is wrong with
the sheet, nothing is wrong with the document, and the engine's wording
names a constant the operator has never heard of and a pixel count he cannot
act on.

Closing the hole that ordered that raster (`app::settle::fill_strip` now
declines to place an order it knows cannot be filled) leaves the page with
no picture and no sentence. [`canvas_page_waiting`] would then be the
obvious thing to show and it would be a **lie**: nothing is coming, at this
zoom, ever. A wrong refusal sentence hides the defect in whoever believes
it, so the state gets its own words.

# Why it says what to do and not why

*"Zoom out"* is the whole of the operator's available response, and it
works. The cause — a pixmap edge limit measured in device pixels, which
bites at a different zoom on every sheet size — is traced for us and is of
no use to him. [`canvas_zoom_past_rasterizer`] made the same choice for the
same reason, and the two sentences are deliberately close: one is about the
sheet he is reading, this one is about a sheet beside it.

It names the page because a strip shows several at once and an unqualified
sentence in one rectangle reads as a statement about the document.

### `fn canvas_page_refused`

The per-page sibling of [`canvas_render_failed`], and the difference
between them is which page is being talked about: that one is shown
*instead of* the canvas when the current page fails, this one is shown *in
the failing page's own rectangle* while the pages around it draw normally.
One bad sheet in a forty-page set must not replace the other thirty-nine
with a message.

`detail` is `pdfcer-render`'s own error text, passed through rather than
rewritten, for the reason [`canvas_render_failed`] gives: the renderer's
errors are specific and replacing one with "an error occurred" throws away
the only part of the sentence that helps.

### `fn canvas_page_has_no_area`

Distinguished from [`canvas_render_failed`] because the causes are
different in kind: a render *failure* is something about this page, and
a stopped worker is something about the process. Conflating them would
send an operator looking at their document for a fault that is ours.
Shown when the renderer was asked for a picture with no pixels in it.

`pdfcer_render::RenderError::BadRasterSize` covers two conditions in one
variant — *"is empty **or** exceeds MAX_PIXMAP_EDGE"* — and they are
opposite failures that want opposite sentences. This is the empty half;
[`canvas_zoom_past_rasterizer`] is the other. `crate::renderworker`
decides which by reading the two pixel counts the variant carries, never by
reading its prose.

# Why it names the page box rather than the zoom

Because a real page cannot reach this by zooming out.
`pdfcer_gui_base::viewer::MIN_ZOOM` is 0.10, so rounding a pixmap's width to zero at
that scale needs a page under about ten points on a side. Every ordinary
page — the smallest thing in a drawing set is a business card at 252 pt —
is an order of magnitude clear of it. What does reach it is a `/MediaBox` or
`/CropBox` with no area, which is a property of the **file** and is the
thing the operator can act on: the page is malformed, not mis-displayed.

Saying *"zoom out and it will draw"* here would be the worse failure. It
is false, it is actionable, and an operator who follows it concludes the
program is broken rather than the sheet.

It says *this page* and not *this document*, because a drawing set with
one degenerate sheet navigates perfectly and the other thirty-five draw.

### `fn the_engine_keeps_its_panic_text_out_of_the_message`

This is a tripwire on `pdfcer-render`, not on this crate, and that is
the point. Until `Pass 296.5` (`4f6f5a5`), `RasterizerLimit`'s
`Display` carried `tiny-skia`'s panic text and the shell's named arm in
`crate::renderworker` was the only thing keeping *"range start index
442613758592 out of range for slice of length 1088737"* off a site
plan. The engine took it out, and the comment on that arm now states
plainly that **the wildcard arm below it would no longer leak
anything**.

That is a claim about somebody else's source, on a pin that moves
several times a day. A comment asserting it is worth nothing; this
constructs the variant and reads what the engine actually renders. If
the panic text ever returns to the format string, the sentence on that
arm becomes false and this goes red the same hour.

It deliberately does NOT assert the whole string. The wording is the
engine's to choose; what was promised is that the field does not appear
in it, and that the scale — the actionable half — still does.

### `fn the_zoom_refusal_tells_him_what_to_do_and_that_nothing_broke`

[`canvas_zoom_past_rasterizer`] outlived the leak it was written to
stop, and the doc on it explains why: the engine reports *what the
renderer could not do*, and an operator staring at a blank drawing
needs *what to do next* plus the assurance that nothing was damaged.

A future edit that "simplifies" this back to the engine's wording would
compile, pass every gate, and quietly delete the reason the function is
still here. So the three clauses are asserted, and the engine's phrasing
is asserted absent.
