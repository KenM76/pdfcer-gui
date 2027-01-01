# `renderlimits` — the renderer's own caps, by settings key

`built_in(key)` is the renderer's own cap, read from `RenderLimits::default()`.
The Settings window shows it beside each control, so the figure on screen
cannot drift from the one enforced.

Turning the stored limits into the caps a render enforces is the engine's:
`RenderLimits::resolve`, called by `SettingsExt::render_options` in
`pdfcer_gui_base::settings`, so the canvas, the thumbnails, printing,
exporting and the clipboard all take the same caps.

| Stored | `render_limits = on` | `render_limits = off` |
|---|---|---|
| `default` | the renderer's built-in cap | no cap |
| a value | that value | that value |
| `unlimited` | no cap | no cap |

The resolver's other two arguments are for a command line's own switches; the
application has none and passes neither.

The store's keys and `RenderLimits::NAMES` are the same words in the same
order. A test holds that, so a limit the engine adds to one and not the other
fails here rather than being dropped.
