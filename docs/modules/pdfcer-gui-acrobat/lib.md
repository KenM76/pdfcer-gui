# `pdfcer-gui-acrobat`

The whole of handing the open document to Acrobat.

| module | holds |
|---|---|
| `viewer` | which Acrobat this machine has, which question the document's state calls for, and the launch |
| `prompt` | the question window |
| `handover` | asking, then save, launch and close, in that order |
| `text` | every word of it, including the Settings field's |

## Who depends on it

The app draws the button, keeps the prompt's slot and implements
`HandoverHost`. `pdfcer-gui-settings` draws the path field and the line that
says which Acrobat was resolved.

Settings sits below `pdfcer-gui-shelldialogs`, which answers whether a
document has unsaved edits. So this crate cannot ask that crate directly:
`HandoverHost` carries the three questions (`has_a_file`, `has_unsaved_edits`,
`unsaved_edit_count`) and the app answers them from `shelldialogs::dirty`, the
one place they are decided.

`pdfcer_gui_files::pick_acrobat` takes its title and filter name as arguments
for the same reason: the wording is here and the files crate does not depend
on it.
