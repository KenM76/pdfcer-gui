# `pdfcer_gui_pagedialogs::actions` — the page verbs, and the resync a structural edit owes

## The seam

The verbs take a `PageDoc`: the open document (it dereferences to `OpenDoc`)
plus a `Copy` `Host` of function pointers that `pdfcer-gui` names once in
`app::actions::pages::HOST`, with `page_doc()` building the handle.

| field | the application's answer |
|---|---|
| `funnel` | the shared edit funnel (`pdfcer_gui_funnel::Funnel`, filled by `app::actions::funnel::funnel()`) |
| `pick_save_path` | the native save dialog Pages ▸ Extract asks for its target (`SavePick::NoPicker` in a build without one) |
| `same_file` | `app::files::same_file`, which keeps Split off the open file |
| `answered`, `pick` | `app::files`' scripted-answer test and native pickers, for the `Pick` a page dialog asks (Split's folder, Bates batch's sources and folder) |

An edit's refusal is a `Refused`: `Engine(EditError)`, or `Worded(String)`
for a sentence the verb worded itself. The application implements its
`Refusal` trait on it, so an encryption refusal still reaches the unlock
prompt. The handle does not narrow the document because `resync`
re-establishes every piece of view state a page index names. The Pages
panel's picks arrive by value as a `PageSelection`.

Modules: `actions.rs` (router `apply`), `host.rs` (seam types), `verbs.rs`
(engine calls and delete disclosures), `resync.rs`, `pageinsert.rs`,
`insertblank.rs`, `pagestamp.rs`, `pagesize.rs`, `split.rs`,
`whitemargins.rs`. Reorder, merge-files, delete-parts, deskew and page
content stay in the application.

## The router

`apply` routes every `PageAction`. This crate owns the verbs that act on
**pages**: rotate, delete, reorder, extract, insert, insert blank, paste,
merge into the document, size, scale, crop, labels, Bates, running text,
printer's marks, white margins and split. It also owns `resync`, which every
other edit in the application calls too.

**A page index is a position, not an identity**, and the application holds
four things stated in page indices: the flattened page vector, every cached
raster, the canvas's object selection and the Pages panel's picks. What each
verb owes them:

| | page vector | rasters | canvas selection | panel picks | `view.page_index` |
|---|---|---|---|---|---|
| markup, move, fill | unchanged | current page's dropped | survives, resolved against the new epoch | untouched | valid |
| **rotate** | `/Rotate` differs | all stale | survives; nothing renumbers | survives | valid |
| **reorder** | order differs | all stale | cleared | remapped through the permutation | valid, may show another sheet |
| **delete** | shorter | all stale | cleared | cleared | clamped |
| **extract** | unchanged | unchanged | untouched | untouched | valid |

Each cell is a way to draw the wrong sheet or aim a destructive verb at one
nobody chose, and none fails loudly. The tests in `actions/tests.rs` and
`select_tests.rs` assert the cells.

## `resync` is called from the edit funnel, not from the page arms

`Action::Undo` runs the same engine commands backwards through the same
funnel, and an undone delete puts sheets back. Tidying in the page arms
would leave the undo of a delete showing a page vector short of those
sheets, with a page count to match, and nothing would error. So the resync
sits where every document change passes, and is **self-describing**: it
compares the page vector it holds with the one the session reports and acts
on the difference. A verb it has never heard of gets the right treatment.

Cost on an edit that changed no page: one page-tree walk and one `Vec`
comparison per operator gesture, not per frame.

The Pages panel's picks live on the application's panel state, not on
`OpenDoc`, so the funnel cannot reach them. `delete_arm` and `reorder_arm`
handle them, because those are the only two verbs that can move a pick.
Each guards on the edit epoch, so a refused verb leaves the picks as the
operator built them.

The thumbnail cache needs nothing: it is keyed on
`(edit_epoch, pixels_per_point)` and `ThumbnailCache::sync` empties itself
when the epoch moves.

## Item notes

### `fn apply`

Takes the document and the panel's `PageSelection` because three of the
verbs' answers are about the picks, not the document (the table above).
Making that choice beside the bodies keeps it in one place.

### `fn delete_disclosures`

`EditSession::delete_pages` computes the census of what the delete broke and
does not repair; surfacing it is the front end's job. This function decides
which sentences and in what order: references the operator navigates by
first, then numbering, then prepress structure. It returns an empty list
when nothing broke, so the funnel records no sentence rather than an empty
one. The wording is `crate::text::pages`.

`DeleteOutcome` is `#[non_exhaustive]`, so no test outside the engine can
build one. `DanglingReport` is constructible, so the function takes it plus
the separation count, and the caller does the destructuring.

### `fn edit`

The test helper runs the mutation and the epoch bump that `resync` reads. It
does not run the render worker; the whole protocol is proven by `ui-verify`.

### `fn select_object_on`

Selects through `SelectionState::marquee`, a real gesture entry point; the
canvas is the only writer and there is no setter. A marquee of one target
lands at the Object rung, the state a page edit has to invalidate.

### `fn a_delete_shortens_the_page_vector_and_clamps_the_view`

`OpenDoc::pages` is resolved once at open, so without `resync` the panel
would keep saying "4 pages" and the canvas would render a page object the
engine has freed. Nothing else re-reads that vector.

### `fn a_delete_clears_the_canvas_selection`

A selection is an identity, not a position. An entry that survived would
resolve against another sheet's decomposition and outline an object nobody
selected, with `format.delete` one keystroke away.

### `fn a_reorder_renumbers_and_clears_the_canvas_selection`

The page count is unchanged, so a resync that only watched `len()` would
leave every strip raster and the selection pointing at sheets that moved.

### `fn a_rotation_refreshes_the_pages_without_clearing_the_selection`

The falsifying half of the two tests above: a resync that cleared the
selection on any change would pass both and discard work on every rotate.
A verb that adds and removes no operator renumbers nothing.

### `fn a_delete_discloses_one_sentence_per_broken_thing`

The empty case matters as much as the full one: a placeholder sentence for
nothing broken would put a line under every delete and teach the operator to
ignore the ones that mean something.

### `fn resync`

Called from the application's edit funnel's success path: every document
change, including an undo or redo.

**The comparison is `(id, rotate)`, not the whole page.** `page_tree::Page`
is not `PartialEq`, and a full comparison would compare resolved
`/Resources`. `id` is the page object's identity; a change in the sequence
of ids is a reorder or delete, and nothing else in `Page` separates "page 3
is a different sheet" from "page 3 looks different". `rotate` is the one
attribute an edit changes without changing the id. A changed media box is
not detected by this pair; the funnel's epoch bump is what invalidates the
pictures after a size or crop edit.

**The page vector is replaced on every edit**, not only a structural one.
A resolved `Page` carries `/Contents` and `/Resources`; `EditSession::add_image`
turns `/Contents` into an array and adds an `/XObject` without moving the
id, and skipping the replacement would leave the canvas and the Objects
panel reading the old `/Contents`.

**The current page's raster is dropped only here.** After a content edit the
funnel keeps it, as an older picture of the same sheet, and signals
staleness through the page texture epoch. After a delete or reorder it is a
picture of a different sheet.

**A failed page walk** traces `pages-resync-failed` and keeps the previous
vector: emptying it would turn a transient read failure into a document the
operator cannot save. `page_tree::pages` fails only on structural damage an
`EditSession` edit cannot introduce.

### `fn merge_into`

Merges a whole document into this one with `PageOps::merge_document` at
`InsertPosition::End`, one undo step inside the open session.

`merge_document` re-parents each widget to its field, so the field arrives
working, and carries the source's `/AcroForm`, outline and named
destinations. `insert_pages` (Pages ▸ Insert from file) orphans widgets on
the pages it takes. The two commands are "pages" and "a document, with the
things that make its pages work".

The position is the end: merging adds a document to this one, and the
alternative, asking where, is `pages.insert_from_file`'s question. Tools ▸
Merge combines files into a new one; here the open document is the
destination.

It declines two ways, worded differently because the operator's next step
differs: a source that would not open is `text::pages::merge_failed` with the
engine's reason, and a refusal by the merge itself takes the funnel's decline
path. A landed merge traces `merge-document-applied` with the engine's
counts and discloses through `text::pages::merged`.

### `fn insert_from_view`

The half of an insert that does not care where the source came from; used by
insert from file, insert blank and paste. One `insert_pages` call with the
operator's list as written, repeats included (the engine copies a repeated
index afresh). After a landed insert the view goes to the first new page and
`tracked_page` is left behind on purpose: under a continuous display the
canvas reads `page_index != tracked_page` as a navigation and scrolls,
and equal values would let the next frame's scroll tracking put the view
back.

One copy of the reporting matters: `text::pages::inserted` states six facts
about what did and did not come across, and a second copy would fall behind
the engine.

Returns how many pages the document gained, `0` for every refusal. A
cross-document move removes the source's pages only when the insert
happened, and this function alone knows.
