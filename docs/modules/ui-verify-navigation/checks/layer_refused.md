# `ui-verify/checks/layer_refused`

`a_refused_layer_edit_says_why` — a layer edit the engine refuses because it
would destroy the document's layer settings writes nothing and says so.

It opens `fixtures/layer-config-stream.pdf`, whose `/OCProperties /D` is a
stream, in Edit mode, types `Welds` into `panel.layers.new.name` and clicks
`panel.layers.new`. It passes when:

- no `layer-added` line follows;
- a `layer-refused why=DataNotEditable` line follows, so the sentence is the
  one for this cause and not the general refusal;
- the status bar declares `status-group:decline`;
- the list has no `Welds` row.

Scripted pointer, off-screen window: it runs under `--no-input`.
