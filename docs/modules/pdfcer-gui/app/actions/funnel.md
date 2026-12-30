# `pdfcer-gui/app/actions/funnel`

## Item notes

### `enum EditScope`

The whole design is in which of these two is the *default*. See
[`crate::app::state::pageepoch`] for the measurements and for why getting
this wrong is worse than the slowness it fixes.

### `fn vector_edit`

`page` here is **for the trace only**: a third of the
call sites pass a literal `0` because their verb has no page (a bookmark, a
font, a metadata field). It is therefore **not** a safe narrowing signal,
which is exactly why [`EditScope::Page`] has to be passed deliberately
through [`vector_edit_on_page`] rather than inferred from this argument.
Inferring it would have narrowed `set-info-field`, `embed-fonts` and
`paste-bookmark` to page 0 and left every other page's thumbnail stale.

### `fn vector_edit_on_page`

Identical in every respect except the invalidation breadth, so the four-step
protocol still exists once. The scope argument is separate from `page`
deliberately — see [`vector_edit`]'s note on why `page` cannot be trusted
as a narrowing signal.

# What a caller is asserting by using this

Not *"it only touched that page this time"*. **Every** call of this verb, on
every document, with every operand, changes nothing a rasteriser would draw
on any other sheet. If that is a property of the operands rather than of the
verb, use [`vector_edit`] and take the extra work.

## The `vector_edit` contract

Apply **one** vector-geometry edit to `doc`, as one undoable command.

The shared body of every arm above that changes the document — Delete, the
three move verbs, and [`Action::CommitMarkup`].

**Markup joins it rather than getting its own copy**, and the name is now a
little narrow for what it does. That is the better trade: `add_markup` needs
the identical four steps in the identical order — the worker cancelled
first, the mutation through `Arc::get_mut`, the epoch bumped so the canvas
re-resolves and the raster is rebuilt, the texture dropped — and the only
thing it does differently is return an `ObjId` where the vector verbs return
a disclosure list. That is one `.map` at the call site, against a whole
second hand-written copy of a protocol whose entire reason for existing is
that four hand-written copies would be four chances to omit a step.

It exists as one function rather than five copies for
the reason the ordering below is load-bearing: each of the four steps is a
separate way to end up with an edit that is silently declined or a page that
silently keeps drawing what was just changed, and four hand-written copies
of a four-step protocol is four chances to omit a step. The `label` and the
operand count are carried only so the trace can say which verb ran.

# The four things that have to happen in this order

1. **Stop the render worker.** `OpenDoc::session` is an `Arc` precisely so
   a worker can hold a clone while it rasterizes, and
   `RenderWorker::cancel_and_wait`'s own docs call itself *"the choke
   point that makes `Arc<EditSession>` sound"*: `Arc::get_mut` fails while
   any other strong reference exists, so a mutation attempted mid-render
   would simply be refused. Cancelling first is what turns "sometimes
   refused, depending on how fast the page rasterized" into "always
   applied".
2. **Mutate through `Arc::get_mut`.** A `None` here is not a panic: it
   means something else still holds the session, which is a bug in the
   caller's ordering rather than in the operator's document. It is traced
   and the edit is declined, because declining an edit is recoverable and
   corrupting one is not.
3. **Bump `edit_epoch`.** `OpenDoc::edit_epoch`'s own doc comment names
   this exact seam: *"the first mutating arm added to
   `PdfcerApp::apply` must bump it"*, so the object-count trace re-reads
   and — the part that matters here — the canvas's selection re-resolves
   against the new decomposition rather than keeping an entry that now
   names a hole.

   **A move needs the epoch bump for the geometry, not for the identity.**
   `move_*` rewrites operator operands in place and adds or removes no
   operator, so paint-order indices are stable across it — measured, by
   `crates/pdfcer-core/tests/object_identity_across_edits.rs`. The selection's
   *entries* therefore survive untouched and nothing has to be remapped;
   what has changed is where each entry's outline goes, and the epoch is
   what makes `SelectionState::resolve` recompute it. `delete_*` excises
   byte spans and does renumber, which is the case
   `pdfcer_core::vector::remap_index_after_delete` exists for.
4. **Drop the cached texture** — see below.

# The disclosures, and the one thing this function cannot yet discharge

Every vector verb returns `Result<Vec<String>, EditError>`, and the
`Vec<String>` is the **disclosure list**: operator-facing strings the
surgery owes under rule 4, non-empty when the edit had to change an
operator's *form* to express the request — an `re` rectangle expanded into
explicit segments, an implicitly-started subpath's `m` materialised. The
drawing is unchanged but the bytes are no longer recoverable by reversing
the gesture, and rule 4 forbids letting the operator find that out from a
diff.

They are traced here, in full, so nothing is lost. **Tracing is not
surfacing**: a disclosure belongs on an operator-visible surface, and the
status line is `pdfcer_gui_statusbar`'s to own, not this module's to invent.

The list is **recorded as well as traced** — as
an [`EditDisclosure`] stamped with the epoch this edit produced — and
[`pdfcer_gui_statusbar`] draws it in the bar beside the fill disclosure it
copies, on the row that may not grow (R128).

Three things about that, each a decision:

# Why the cached texture is dropped

The *right* fix is for the texture's key to carry a content generation, so
staleness is a property of the key rather than something each mutating arm
has to remember. That key lives in `render/`, which is not this module's to
extend; this is the honest interim, and it is one line in one shared
function rather than a convention spread across four verbs and counting.

# Why the error type is generic, and it is one word of generality

It took `pdfcer_core::edit::EditError` for the whole of its life, because
every verb that came through it — delete, the three moves, `add_markup`,
`add_dimension` — reports that type. The two text verbs do not:
`EditSession::edit_text` reports `text_edit::EditError` and
`EditSession::add_text` reports `text_edit::AddTextError`, and neither
converts into the first.

Kept as a re-export rather than updating forty call sites: the move is about
where the code *lives*, and rewriting every caller would have made a
mechanical relocation look like a change to what they do.
