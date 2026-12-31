# `dialogs::ocr` — the Recognise-text window

The surface for `file.ocr`: one window, its own OS window, that runs a
recognition in a thread, writes the words into the open document as one
undoable edit, and then says what was inferred.

## The phases

| phase | what the operator sees | what exists |
|---|---|---|
| ready | the model list, word lists and read-by-layout, the page scope, Enlarge, Output, and one Recognise button | nothing |
| working | live progress (pages attempted, words, characters) with Stop and Cancel | a thread |
| applied | pages written and skipped, the stopped-early caveat if any, "it is in your document", then the disclosure | the words, in the session |
| cancelled | what was discarded, and a way to start again | nothing |
| refused | a named refusal | nothing |

The ready phase shows no Recognise button, only the refusal and *Open OCR
models*, when no model can run (`preflight`). The button is greyed, not
hidden, while the page scope names no page, because a half-typed range
comes back by itself (R9).

## Applied in the document, then disclosed

`poll_worker` pushes `Action::ApplyOcr { pages, engine, output }` when the job
finishes; the app's funnel applies it (`ocrlayers::apply`) through
`EditSession::add_ocr_layer`, which plans against the session graph, so
unsaved edits are kept and the run is one undo step. The edit is raised in the
poll rather than the body so a window behind another still lands the result,
and a body would raise it every frame it drew.

Every recognised word is a guess and the engine may report no confidence, so
the window states what was inferred directly beneath the outcome:
the confidence sentence first and alone (`confidence_sentence`), then the
engine's own disclosure, the program add-on that ran (`program_sentence`:
which program, its languages, how many files its manifest hashes), the word
lists used and any enlargement. The per-page report is not drawn here: it goes
through the edit-disclosure channel with every other edit's.

Three endings stay apart: *Complete*; *Stopped* (a success with the caveat
"N of M pages", drawn before the reassurance); *Cancelled* (the document is
untouched). Collapsing Stopped into Complete would let a stopped 200-page run
read as whole.

## Where the parts live

- `ocr_phase`: the working and applied drawing (`working`, `applied`,
  `answered`, `LIST_FLOOR`, `REGION_PROGRESS`) and `Applied`, the counts and
  disclosures kept for the outcome.
- `ocr_model`: the model drop-down over `ocr::catalog`
  ([`ocr/catalog.md`](../../pdfcer-gui-ocr/ocr/catalog.md)).
- `ocr_reading`: word lists and read-by-layout, offered only where the chosen
  model takes them (`ocr::reading_offer`, traced `ocr-reading-offer`).
- `pdfcer_gui_pagescope::page_scope`: the page radios
  ([`page_scope.md`](../../pdfcer-gui-pagescope/page_scope.md)).
- The word-list picker is the app's: the window asks through `host::Host`
  (`words_answered`, `pick_words`), which `pdfcer-gui`'s `dialogs::ocrhost::HOST`
  supplies, because the scripted answer and the native file dialog belong to
  the app. A press of Add word list is also taken from `words_answered`.

## Document-scoped

A run is of these pages of this file, so `DialogsState` holds the window with
the document-scoped group and closing the document closes it.

## Remembered

The model and engine of a started run are saved to the preferences by
`show`, which alone holds them (`ocr-engine-remembered`).

## Trace and regions

| Name | What |
|---|---|
| `ocr-dialog` | the window body |
| `ocr-scope` | the page group |
| `ocr-skip` | the skip-pages-with-text choice (on by default: a second pass over a recognised page adds a second invisible layer) |
| `ocr-run` | Recognise; declared only while it exists, so its absence says the run could not have been started |
| `ocr-no-engine`, `ocr-open-manager` | the refusal line and the manager button |
| `ocr-progress` | the progress line. Its content is traced `ocr-progress attempted= of= words= chars=` on change, because a rect proves a label is drawn and only the numbers prove the run is moving |
| `ocr-stop`, `ocr-cancel` | the two controls while working |
| `ocr-applied written= skipped= words= scored= disclosed= program=` | the outcome |
| `ocr-cancelled attempted=`, `ocr-refused reason=` | the other endings |
| `ocr-close` | Close |

## Items

- `Phase`: a state machine, not three `Option`s, because the phases are
  mutually exclusive.
- `ready`: checks run in the order of the questions: can this build look at
  all, then are the files there to look with.
- `preflight`: `None` when a run may proceed; a pure function of the model
  list, so a test reaches it.
- `sentence`: the one place a `Refusal` becomes a sentence, so a refusal is
  worded once and `text::ocr` is the catalog to read.
- `suggested_path`: the name for a recognised copy, never the file that was
  opened, always `.pdf`; only its tests call it, the window writes into the
  open document.
- `open_for`: the dispatch target for `file.ocr`. The ribbon control is gated
  on pages; a chord bound to the same id is not, so it refuses here, at the
  one place the dialog is built. It takes the `Host`.

Tests: `the_suggested_name_is_never_the_source_file`,
`each_named_refusal_says_something_different`,
`a_missing_model_directory_names_every_place_that_was_tried`,
`no_document_means_no_dialog`.
