# `text::linkedit` — pdfcer-gui-properties's part

Source: `crates/pdfcer-gui-properties/src/text/linkedit.rs`. The whole module lives in this crate; `pdfcer-gui-annots` re-exports it and adds its own words.

## The shared wording, moved here from `pdfcer-gui-base`

# `text::linkedit` — the words for adding and editing a link

Every operator-visible string of the Add-link window, the Properties link
section, and the link verbs' status lines and refusals.

- Refusals the form decides (`needs_web`, `web_not_ascii`, `needs_name`) are
  shown beside the absent commit button.
- Engine refusals are worded by `pdfcer_gui_annots::links`: `name_not_found`,
  `uri_invalid(reason)` (the engine's reason appended), `width_invalid`,
  `no_area`.
- Disclosures: `replaced_action(kind)` when re-pointing removed an action, and
  `appearance_replaced` when a border change replaced another program's drawn
  appearance.
