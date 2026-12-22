# `pdfcer-gui-foundation/foldeach`

## Item notes

### `fn each`

`OnRefusal::Stop` is for verbs whose later items depend on the earlier ones
(a delete or paste in order); `Continue` is for independent items (a mixed
move), where one refusal should not strand the rest.

### `fn fold_each`

The undo-depth check is a parameter because refusing it records a decline,
which the application owns: `pdfcer-gui` passes
`app::actions::foldeach::within_undo_depth`, and the form verbs pass
`Host::within_undo_depth`.
