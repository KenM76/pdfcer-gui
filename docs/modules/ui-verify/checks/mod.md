# `ui-verify/checks/mod`

Where the roster finds each check. The checks live in fourteen family crates,
`tools/ui-verify-<family>/`, each depending on `ui-verify-core` alone; each
family's `checks/mod.rs` holds one `pub mod` per check, with at most a two-line
summary. This module re-exports every family's modules under one path, so the
roster names a check as `module::Type`, and declares `roster`, the run order
([`all`]). It holds no check and no helper: a new check lands in its family
and is added here and to the roster.

What lives elsewhere:

- **A check's argument** — what it drives, what its oracle is, what a build
  with the wiring absent would look like — is its `//!` header and its page,
  `docs/modules/ui-verify-<family>/checks/<check>.md`. The page's `# In brief`
  section is the short form.
- **The contract** (`Check`, `CheckContext`) is `ui-verify-core`'s `check`
  module; the shared drive helpers ([`driving`], [`comments_census`]) are
  core's `checks`; the rules a new check is held to are core's
  `checks::conventions`.
- **Which checks a change reaches** is `tools/ui-verify/affected-checks.py`:
  an edit to this module, the roster or the bin's wiring selects every check.

The principle every check satisfies, and the one to hold a proposed check to:
**it must fail against a build where the wiring is absent, and the wiring must
be something no unit test in the workspace can observe.** A check lands only
after it has been run against such a build and seen to fail.

Four checks encode defects that pass a green test suite:

| Check | Defect | Oracle |
|---|---|---|
| [`delete_key`] (objects) | **D1** — Delete stops working after the first canvas click | the trace |
| [`settings_headings`] (shell) | **D2** — section headings near-white on light grey | the pixels |
| [`ribbon_captions`] (shell) | group captions rendering illegibly, or not at all | the pixels |
| [`ribbon_mockup`] (shell) | the band drawn to different proportions from the mockup, and a resting control drawn in a box | the pixels |

A check may also assert that a control is correctly **DISABLED**, reading the
*absence* of `ribbon-command-invoked` as its evidence — admissible only where
the same control is then shown to invoke, in the same run, once its operand
exists. [`text_markup`] (annots) is the worked example; [`markup_rectangle`]
(annots) keeps its own copies of shared moves, and its header says why.

## Item notes

### `mod roster`

Its own file under **R2**: this module is the index of which family modules
the roster can name, and `roster.rs` is the run-order list, which grows with
every check added and every re-ordering.
