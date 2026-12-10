# Notes: `pdfcer-gui-align` against SPEC.md

Decisions where the spec and the task differ, or the spec is silent.

- `show` takes `&mut dyn Host` (task). `Host` has a third, provided method,
  `command_button`, for full-width buttons with an icon and a text label.
- `show` supplies the vertical scroll area. Don't nest it in another.
- Icons are 48x48 with a 2.5 stroke (task), not the spec's 24x24 with 1.75. The
  moving element is in `<g id="accent">`. Two glyphs had their geometry adjusted
  so they stay clear at 16 px.
- `published` ids: icon ids as in spec section 12; other controls, section headers,
  drop-down entries and nine-dot cells have ids of their own. "panel.content" is
  the whole content rectangle.
- Icon rows put the centre button on its own "Both" row.
- Grid count is capped at the number selected when shown and sent; the stored
  value is kept, so a bigger selection later restores it.
- Width and Height show diameters; the form stores radii.
- A "Page centre" button returns the ring to the default centre.
- Extra disabled reasons: no page or nothing on the page; choose something else
  under Match to; tick Across or Down; the ring needs a size; point counts.
- `handle_hint` says when Shift-click falls back to the first selected object.
- The "Text start" grip lights no dot in the nine-dot picker.
- Wording the spec does not give (point-mode headline, some tooltips) is the
  implementer's, in `text.rs`.
