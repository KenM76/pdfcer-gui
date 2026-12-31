# `pdfcer_gui_modelfile::assembly` — a 3D model's data assembled into meshes

## `assemble(data)` — decode, place and colour a PRC model

A thin mapping of `pdfcer_3d::assemble`, the routine the engine's own mesh
export, renderer and default poster use, so the viewer cannot disagree with
the page picture. `Assembled::colours` is parallel to `meshes` (empty when
the tree could not be read; `placed` is then false and each mesh sits where
its file stores it); `uncoloured()` counts the meshes drawn grey. `skipped`
is wires + markups + compressed meshes left out. `Unassembled` maps
`AssembleError`: `NotPrc`; `CompressedOnly { count }` and `NoTriangles` to
`Empty`; anything else to `Unreadable` with the engine's sentence.

## `load_view(doc, artwork)` — the View… button

Re-lists and extracts as `pdfcer_gui_attachments::models::save` does, then `assemble`s; the error is the
sentence `apply` records as a note (with `model-view-declined page=`). On
success `apply` opens `pdfcer_gui_3d::model3d`.

Driven by `ui-verify` check `a_3d_model_turns_under_the_pointer`.
