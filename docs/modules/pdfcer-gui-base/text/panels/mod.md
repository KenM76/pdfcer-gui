# `text::panels` — every string the dock's panels show

One area of the catalog described in [`crate::text`]'s header. It covers
the panel bodies in [`crate::panels`]. The three document-structure
panels are in this file; Comments, Fonts, Objects and Properties each have
their own module, and Forms and Pages have their own areas one level up.

| Module | Panel |
|---|---|
| `mod.rs` (this file) | the strings several panels share — [`byte_size`], the no-document and unknown-panel lines, and the three structure-panel openers; each panel's other wording is in `pdfcer_gui_signdialog`, `pdfcer_gui_layers` and `pdfcer_gui_bookmarks` |
| [`attachments`] | the Attachments panel — the files a document carries inside itself, and the four verbs opposite them |
| [`comments`] | the Comments panel — every annotation on the document, what each one is, and the five disclosures a row can carry |
| [`face`] | the **face chooser**, drawn on two surfaces from one module, and the standard-14 disclosure it owes |
| [`fonts`] | the Fonts panel's inventory report |
| [`objects`] | the Objects panel, and the wording of every [`crate::panels::objects::summary::ObjectSummary`] fact |
| [`properties`] | the Properties panel |

## Almost every sentence here is salvaged verbatim, and that is the point

These strings came across from the old shell's `ui_text.rs` (7,912 lines,
1,193 entries) **with their doc comments**, because the doc comment is
usually the record of a defect the wording was changed to fix. Three
examples, all of which are below:

- [`signature_leaves_tail`] is worded as *under-protection* rather than
  as damage, because ISO 32000-1 §12.8.1 makes whole-file coverage a
  `should` — the document is conforming, and an operator told "invalid"
  about a legal file has been misled just as surely as one told nothing.
- [`layers_session_only_note`] exists because a panel of tickboxes over a
  document is, by every other application's convention, an editor — and
  this one is not. Its doc comment carries the reasoning the wording holds.
- [`fonts::font_verdict_removable`] and its four siblings are **two
  words each**, because a full sentence there clips at the dock's edge and
  takes the byte size with it.

⚠ **Rewriting any of those from fresh words re-derives a decision already
paid for**, and the rewrite has no access to the screenshot or the defect
that bought the current wording. Amend a string only with a reason, and
write the reason into its doc comment.

## The three panels in this file share a posture

**Each leads with the shape of what it is about to tell you**, because a
panel headed "Signatures" listing byte counts is the single likeliest
place in this application for an operator to take away more than was said.
The Signatures panel's opener is [`crate::text::trust::panel_intro`],
beside the rest of the trust copy. The Layers panel opens by saying that a
toggle changes what you see and not the document, and that nothing it does
is saved. The Bookmarks panel says when its own reader gave up.

That ordering is not stylistic. A caveat below a list arrives after the
operator has already drawn a conclusion.

## Conventions, restated from [`crate::text`] because they bind here

- **Sentence case, no trailing period on labels; full sentences with
  punctuation for prose.**
- **Name the thing and what the operator can do about it.**
- **Never state a capability the build does not have** — and never state
  the ABSENCE of one either, which is the half that rots. A denial is a
  claim about the engine with a shelf life of hours; see the note above
  [`signatures_none`].

## Item notes

### `fn each_structure_panel_leads_with_its_own_limitation`

Each of the three structure panels leads with a limitation, and the
value of doing so is entirely in the limitation being specific. Three
near-identical hedges would satisfy the convention and teach an
operator to skip the first line of every panel, which is worse than
having none.

### `fn the_layers_note_says_a_toggle_changes_the_view_and_not_the_document`

This test replaces `the_layers_note_states_that_switching_is_unavailable`,
which asserted the S3 truth — that the panel had no visibility control
— by pinning the words "not available". S4 gave the panel its control
back (`crate::app::actions::Action::SetLayerVisible`), so that clause
became a lie and came out **in the same commit as the checkbox**.

The test is rewritten rather than deleted because the *thing it
guards* did not go away, it inverted. Two directions now:

1. **The claim that must be present.** A panel of tickboxes over a
   document reads as an editor. "not the document" is the clause that
   says it is not, and it is the single most load-bearing phrase in
   this panel.
2. **The claim that must be absent.** If a later change reverts to the
   S3 wording *without* removing the control, the panel is back to
   describing a program that does not exist — the failure the old
   shell's module header records happening twice, to two different doc
   comments, in this exact file. A control that says of itself that it
   is unavailable is not a copy-edit defect; it is the operator
   concluding the application is broken.

Asserted on clauses rather than on the whole string: a copy edit
should be free, and a capability claim should not.

### `mod annotgeometry`

A module of its own rather than four more functions in [`properties`], and
its header argues the seam: the heading, the units note, the four labels and
the Apply button are **shared with the page-content half and stay in
`properties`**, because the units note states the coordinate convention and
a second copy of a convention is how one panel ends up measuring Y from the
top in one half and from the bottom in the other. What is in the new module
is only what the annotation subject adds — the file's own refusal — plus the
argument for why the *other* refusal it could reach gets no string at all.

### `mod attachments`

Its own header carries the three sentences that are **not optional** on this
feature, each one an obligation `pdfcer-core` states in its own doc comment:
that removing an attachment does not erase its bytes under an incremental
save, that an embedded file may be encrypted inside an otherwise unencrypted
document, and that the name pdfcer writes to disk is not always the name the
document shows.

### `mod bookmarks`

The Bookmarks panel's other strings stay in this file, with Layers and
Signatures; these went to a module of their own under R2 when the two verbs
arrived, and the subject boundary is *the words for the verbs that change a
bookmark's PLACE rather than its name*.

Its header carries the two rules a reader must not have to re-derive: why
**two** numbers describe one move (the engine's `visible_items` counts what
was on screen, and a collapsed branch reports `1` however large it is), and
why neither of its decline sentences names the bookmark it is about.

### `mod dimension`

Its own header carries the one rule this catalog must not break: **it never
builds a label**. A limit tolerance suppresses the nominal rather than
printing beside it, and a panel previewing the two by concatenation
disagrees with the bytes in the page.

### `mod docprops`

A module of its own because the surface is a panel of its own, and because
`properties.rs` sits against its 1,500-line R2 ceiling. Nothing here
carries a `properties_` prefix: the module path already says it.

### `mod face`

Its own header carries the obligation that made it a module rather than a
block inside [`properties`]: since `Pass 162.0` the chooser offers faces the
document does **not** contain, pdfcer authors those without embedding
anything, and the text is then drawn with the reader's own copy of the face
— an inference the operator cannot see on this screen and can see on
somebody else's, which is exactly the case rule 4 requires a sentence for.

### `mod textannotstyle`

Its own module rather than more of [`properties`], on exactly
[`textobject`]'s precedent and the same measurement: that file stood at
**1,487 of its 1,500-line R2 ceiling** when `Pass 253.2` landed. The seam is
the one the code takes one directory over — `properties::markup` draws what
one verb reaches, `properties::markup::textannot` draws what the other does
— so the copy follows the code rather than the file it started in.

### `mod textobject`

Its own module rather than more of [`properties`], and the reason is
measured rather than stylistic: that file stood at 1,446 of its 1,500-line
R2 ceiling on the day this was written. Its header carries the seam as well
as the measurement — [`properties`] says *what is selected*, this says
*what a route the operator could not guess will and will not touch*.

### `fn byte_size`

Base-1024 arithmetic with the colloquial "KB"/"MB" labels rather than the
pedantically correct "KiB"/"MiB": this is read by operators comparing the
figure against what their file manager tells them, and matching that is
worth more here than matching IEC. The exact count is always shown beside
it (see [`fonts::font_size_line`]), so nothing is lost to the rounding.

Deliberately different from the byte counts in the Signatures panel, which
are printed raw. Those exist to be compared against a file's own length —
an exactness task. These exist to be ranked across up to a couple of
hundred rows — a magnitude task. Different purpose, different format.

### `fn panel_no_document`

**One sentence for every panel**, deliberately. A panel is never
blanked — a blank region is indistinguishable from a broken one — and a
bespoke "open a document to…" sentence per panel would be nine chances for one of
them to drift into a different voice, for no gain: at the moment nothing
is open, which panel the operator is looking at does not change the
answer.

### `fn panel_unknown`

Reachable exactly one way: a **saved layout** — or a named workspace —
naming a panel whose capability is not compiled into this binary
(`SHELL_FRAMEWORK.md` §5b). The dock's loader drops such entries and
reports them, so in practice this is the belt to that loader's braces.

It says what happened rather than apologising, because the operator's
next question is whether their layout is broken. It is not: the rest of
it loaded, and re-saving will forget this entry.

**Not a placeholder.** The no-placeholders rule forbids a control that
looks available and is not; it does not forbid explaining a pane the
operator's own saved layout asked for. A blank pane here would be
indistinguishable from a panel that had nothing to say.

### `fn layers_session_only_note`

## Wording history, because this string has been wrong twice

It has now had three lives, and the record matters more than any one of
them: **nothing compiles a doc comment against the behaviour it
describes**, so the only defence is that the sentence and the control
change in the same commit, and that the reason is written down here when
it does.

| When | What it said | Was it true? |
|---|---|---|
| old shell, pre-checkbox | *"Switching a layer changes what you see, not the document. Nothing here is saved."* | **No** — for three commits it described a checkbox the panel did not yet have, and the error was found by a person reading the file. |
| old shell, post-checkbox | the same sentence | yes |
| this build, S3 | *"…Switching a layer on or off is not available in this build…"* | yes — the panel genuinely had no control |
| this build, S4 (**now**) | the sentence below | yes — the control is back |

## What changed at S4, and when

S4 completed the third and last of the preconditions
`pdfcer_gui_layers`' header tracks. `crate::app::actions::Action`
gained `SetLayerVisible`, `ResetLayers` and `ToggleAnnotations`, each
implemented in `PdfcerApp::apply`; the render worker's `RenderKey` had
already gained `layers_generation`, and `crate::app::state::OpenDoc` had
already gained the override and its mutators. So the panel has a control
again, and the S3 clause — *"is not available in this build"* — became
false the moment it did. It is removed **in the same commit that added
the control**, which is the whole of the discipline this table exists to
record.

## Why the first sentence is the salvaged one, verbatim

*"Switching a layer changes what you see, not the document"* is the thing
an operator most needs to know and the hardest for them to discover: a
panel of tickboxes over a document is, by every other application's
convention, an editor. Restating it in fresh words re-derives a decision
already paid for, and the restatement has none of the evidence that bought
this wording — so it stands verbatim.

## Why a clause was ADDED, and what it is for

The old sentence's second half — *"Nothing here is saved"* — is true and
incomplete in a way that reads as a pdfcer limitation. It is not one:
§8.11.2.1 puts a group's live ON/OFF state **outside the document
entirely**, so there is nowhere in the file for a save to put it. An
operator who reads "not saved" as "pdfcer cannot save this yet" will wait
for a version that can, and no version can. So the sentence now names the
consequence they will actually meet — the states come back on reopen —
and attributes it to the format rather than to the build.

That is also why it does **not** promise the states survive anywhere
else: they do not survive a reopen, a second window, or an export.

### `fn layer_unnamed`

`/Name` is Required (Table 98), so its absence is a real malformation.
The placeholder says so rather than inventing "Layer 3", which would
disguise a defect as data from the file.

### `fn bookmarks_truncated`

A truncated tree looks exactly like a short one from the outside, so
silence here would let an operator conclude the document simply has few
bookmarks. Stated as what it is: pdfcer stopped, the document did not end.
