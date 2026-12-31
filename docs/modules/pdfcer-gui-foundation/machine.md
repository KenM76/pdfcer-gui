# `machine` — what this computer lends the renderer

Two per-process lookups the render funnel (`pdfcer_gui_base::settings`,
`SettingsExt::render_options`) applies to every `RenderOptions` through
`lend(options, memory, max_pixels)`:

- **The image-decode budget.** The
  operator's `max_image_memory` / `max_image_pixels`, else half the machine's
  physical memory (`pdfcer_host::physical_memory_bytes`, read once), else the
  engine's fallback (`pdfcer_host::resolve_decode_limits`).
- **The CJK faces, `cjk_faces()`** — one `pdfcer_host::cjk_fonts::CjkFaces` built from
  `CjkSearch::for_this_machine()`. `lend` calls `CjkFaces::attach` on each
  options' `fonts`, which installs a lazy loader: a collection (Japan1, GB1,
  CNS1, Korea1) is searched only when a page first needs it, and the answer is
  shared by every render after. The Fonts panel lists
  `CjkFaces::report().lines()` (the engine's wording) from the same value, so
  what it names is what the pages drew with.

Why here and not in `pdfcer-gui-base`: both are machine facts with no GUI
state, and the core crates take no new code (`check-core-placement.py`).
