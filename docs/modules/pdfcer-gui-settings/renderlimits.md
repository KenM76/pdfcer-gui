# `pdfcer_gui_settings::renderlimits`

**Settings ▸ Slow or incomplete pages: how much work one page may take before
pdfcer stops drawing it.** The page is named for what the operator sees, a page
that is slow or has a part missing, because the limits themselves are not
something he would search for.

- The master choice comes first: *Keep the limits* or *Lift every limit*
  (`render_limits` in the settings file).
- *Reset* puts the master choice and all nine limits back to pdfcer's own. It
  is disabled, with the reason on hover, when nothing has been changed. Like
  every edit here it takes effect on Save.
- Then one row per limit: pdfcer's own value, shown as a number; the
  operator's own value; or no limit.
- With every limit lifted, *no limit* on a row is disabled because it already
  applies. The operator's own value stays available: the engine applies it on
  top of the lifted set.
- The field accepts what `pdfcer_settings::parse_limit_setting` accepts, so
  the window and the settings file take the same spellings. An unfinished
  entry leaves the last value standing and says so.

`ROWS` orders the limits by how likely an ordinary document is to reach them.
The figure beside *pdfcer's own* is read from the renderer
(`pdfcer_gui_foundation::renderlimits::built_in`), so it cannot drift from the
one enforced.

Saving hands the limits to every render through
`pdfcer_gui_base::settings`; the open pages are redrawn, each keeping its old
picture until the new one is ready.

Regions: `settings.limits.keep`, `.lift` and `.reset`, then
`settings.limits.<key>.default`, `.own`, `.field` and `.none`.
