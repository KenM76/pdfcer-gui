# `text::status` — shelldialogs's share of the wording

Source: `crates/pdfcer-gui-shelldialogs/src/text/status.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/status/card.md`.

## Item notes

### `fn diagnostics_tooltip`

Says what the report is *about*, because the difference between "pdfcer
approximated something" and "your document is damaged" is the single
most valuable thing this surface can teach.

### `fn diagnostics_glyphs_substituted`

Positions are the document's own; the shapes are pdfcer's. Worth its own
line rather than being folded into [`diagnostics_glyphs_supplied`],
because the two have different remedies: a bundled substitute is fixed by
supplying the real font, and a supplied one is already the operator's own
deliberate choice.

### `fn diagnostics_fonts_skipped`

Worded as "text not drawn" rather than "fonts unsupported" because the
consequence is what the operator can see on the page. A count of
unsupported fonts is a fact about pdfcer; missing text is a fact about the
picture in front of them.

### `fn diagnostics_annots_no_appearance`

## Why this one is worded as an absence rather than as a fault

Every other sentence in this catalog describes something the operator can
look at and find wrong — a substituted glyph, an image-shaped hole. This
one describes a thing that is **not on the page at all**, and the operator
has no way to know it was ever there. A colleague's sticky note or approval
stamp that arrived without a baked appearance stream renders as clean
paper, and clean paper is exactly what an unannotated drawing looks like.

⇒ That is why it is reported at all, and why it is reported **off-canvas**
per **R8b rule 4**: the finding is not that pdfcer failed, it is that the
operator is looking at less than the file contains. Nothing is drawn onto
the page to mark the absence, because a marker would need a position and
the whole problem is that pdfcer has an appearance-less annotation whose
`/Rect` it will not presume to fill.

## Why *"carries no appearance"* and not *"is broken"*

An annotation with no `/AP` is **legal**. §12.5.2 makes `/AP` optional and
puts the drawing duty on the reader for some subtypes and on nobody for
others; a `/Square` with no appearance stream is a conforming file that
most readers show as nothing. Calling it broken would accuse a document
that is fine, which is the same error
`text::stamps::properties_stamp_no_page` was written to avoid.

## ⚠ What the number is, and the one way it could lie

`annotations_without_ap` summed over its subtypes, **minus**
`annotations_icon_painted` — the ones pdfcer nevertheless drew from its own
standard-icon artwork (`Pass 289.0`). The engine keeps those two apart
deliberately: the map is a fact about the *file* and the counter is a fact
about what the *operator saw*, and folding them together would make one of
the two a lie. This sentence wants the second question, so it subtracts.

The lie it could tell is a **narrowed annotation scope**: the census is
taken under every scope but the icon counter only increments in scope, so
under `--no-annotations` the subtraction would report *"not drawn"* about
content that was **withheld on request**. `pdfcer_gui_statusbar::notes::findings`
therefore suppresses the whole finding when `annotations_out_of_scope` is
non-zero, which is the distinction the engine's own row insists on:
*"withheld"* and *"tried and failed"* must stay distinguishable.

### `fn diagnostics_ops_unknown`

Distinct from [`diagnostics_ops_deferred`]: "not implemented" is a gap in
pdfcer with a name, and "unrecognised" means the content stream contained
something no version of pdfcer expects — which is usually a fact about the
file.

### `fn diagnostics_layers_hidden`

Reported even though hiding a layer is usually the operator's own doing,
because the alternative reading of a suddenly-emptier page is "the render
failed". Naming the cause is the difference between a control working and
a control looking broken.

### `fn diagnostics_contents_missing`

The one entry here that is a statement about the **document** rather than
about the renderer, and it is worded that way: the page is incomplete
because part of it is missing from the file, not because pdfcer declined
to draw it.

### `fn diagnostics_resources_defaulted`

# Why a repair that changes nothing on the page is still disclosed


⚠ **It is not cosmetic bookkeeping, and the reason is easy to get
backwards.** The obvious reading is *"a page with no content stream has
nothing to resolve resources for, so an empty dictionary costs nothing"*.
That reading is **false**: §7.8.3 lets a form XObject or a Type 3 font omit
its own `/Resources` and inherit **the page's**, and the ISO 32000-2
erratum extends that to **annotation appearance streams**. A page whose
only marks are annotations — the shape of the operator's own
Acrobat-written signature file — can genuinely need the dictionary that was
not there.

So this line is drawn **first** in the findings list, because a font or an
image reported missing below it may be missing *because of* it. Read the
other way round, an operator goes looking for a font that was never the
problem.

Terse because [`diagnostics_join`] puts it in the status bar beside other
findings; the argument above lives here and in the Render-diagnostics
dialog's ordering, not in the operator's one-line disclosure.

### `fn every_counted_note_is_singular_at_one`

Not pedantry: these lines are read in a small weak font at the edge
of the window, and "1 glyphs" is the kind of thing a reader notices
*instead of* the number, which is the part that matters.

The property is asserted structurally rather than against a table of
expected sentences: **the singular must not be the plural with the
digit swapped.** That catches a missing branch on every entry,
including the ones whose noun is not the first word ("text from 1
font not drawn"), and it keeps working when the copy is edited.
