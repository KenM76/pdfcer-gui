# `renderlimits` — the operator's render limits as the renderer takes them

`resolve(&RenderLimitSettings) -> RenderLimits` turns what the settings store
holds into the caps a render enforces. `pdfcer_gui_base::settings`
(`SettingsExt::render_options`) is its only caller in the application, so the
canvas, the thumbnails, printing, exporting and the clipboard all take the same
caps.

| Stored | `render_limits = on` | `render_limits = off` |
|---|---|---|
| `default` | the renderer's built-in cap | no cap |
| a value | that value | that value |
| `unlimited` | no cap | no cap |

A value set for one key applies even with every limit lifted, which is what
`RenderLimitSettings::off` documents: an operator can lift everything and still
hold one limit down.

`built_in(key)` is the renderer's own cap, read from `RenderLimits::default()`.
The Settings window shows it beside each control, so the figure on screen
cannot drift from the one enforced.

The store's keys and `RenderLimits::NAMES` are the same words in the same
order. A test holds that, so a limit the engine adds to one and not the other
fails here rather than being dropped.
