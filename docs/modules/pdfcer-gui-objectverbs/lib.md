# `pdfcer-gui-objectverbs` — the verbs that change page objects

`actions` holds the verbs: move, delete, transform, paste, node edits,
grouping, restack, run split and merge, placed pictures, page content and
unsharing a form ([`vector`](actions/vector.md), [`xobject`](actions/xobject.md)).
`shrinkable` and `replaceable` are the one answer to which pictures two
commands act on, read by both the command's condition and its dispatch.
[`insert_image`](insert_image.md) is the Insert-image window and
[`placing`](placing.md) its offer to point at the page.

## The seams

- `actions::Host`: the three edit funnels, the erased-objects footprint, the
  active draw layer and a stamp's signed note. The application supplies it
  once and keeps only the routing from its `Action`.
- `host::Host`: whether an image placement is pending on the canvas.

## Placement

The Objects panel (`pdfcer-gui-objects`) never depends on this crate, nor this
crate on it: both read the page through base's `objectprovider`. The Layers
panel sits on the Objects panel and must not rebuild for a verb.

`svg-import` is the picture verb's feature: it places an SVG as vector content
(`Picture::Svg`).
