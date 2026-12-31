# `pdfcer-gui-optimize` — the file-optimisation windows

Save a compacted copy ([`compact`](dialogs/compact.md), with its rows
[`compact_target`](dialogs/compact_target.md),
[`compact_classes`](dialogs/compact_classes.md),
[`compact_version`](dialogs/compact_version.md), `compact_compare`,
`compact_profile`, `compact_streams` and `compact_images`), the recompression
job behind it (`recompress`) and Format ▸ Make pictures smaller
([`shrink_images`](dialogs/shrink_images.md)).

## What stays in the application

`pdfcer-gui` owns the dialog slots, the open guards and the dispatch, applies
the in-place edit of Make pictures smaller (`pdfcer_gui_objectverbs::actions::vector::shrinkimages`),
and re-exports each window at its `dialogs::` path.

## `Host`

`host::Host` is `{ answered, seeded }`, two function pointers the application
supplies once (`dialogs::optimizehost`) and hands to the compact window when
it opens: the scripted and later-frame answers to the settings-profile picker.

- `answered(env)` is true when the pick keyed `env` has an answer waiting, so
  a Browse button drawn every frame takes it as a second click.
- `seeded(env)` is that answer: `Some(Some(path))` a file, `Some(None)`
  declined, `None` none yet, so the native picker runs (`host::Seeded`).
