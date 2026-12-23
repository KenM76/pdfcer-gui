# `pdfcer_gui_printdialog::prepress::inks` — Ink Manager list and choices

`InkForm` lists `EditSession::inks` once per edit epoch (`refresh`), so a run's result is the next list shown. It holds one choice per spot ink: keep (print as itself), `alias_ink` to another ink, or `spot_to_process`.

- **Alias targets:** every other listed ink plus Cyan, Magenta, Yellow, Black.
- **Apply gating** (`blocked`): nothing chosen, or an alias whose target is itself aliased (a chain).
- **`take_verb`** builds `PrepressVerb::Inks { aliases, to_process }` and clears the choices for the next run.
- **Incomplete list.** When the engine reports it may be missing inks, the window says so above the list.
- Trace `ink-manager-listed epoch= inks= drawn= spots= complete=` on each re-list; ink names `|`-joined, spaces written `_`. `drawn` is the inks some page draws with; a converted spot stays in `inks` (the space's own array is left in place) and leaves `drawn`.
- Regions: `prepress.ink-choice:<ink>`, `prepress.ink-row:<ink>`.
