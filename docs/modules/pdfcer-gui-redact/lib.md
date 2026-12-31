# `pdfcer-gui-redact` — the redaction windows

Apply redactions (`dialogs::redact`, with `commit`, `gates`, `report` and
`staged`) and the off-page census (`dialogs::offpage`). Redaction's model is
base's `redact`, so the crate depends on base and nothing depends on it but
`pdfcer-gui`, which re-exports both windows at `dialogs::`.

What stays in the app: the dialog slots, the open guards, dispatch, and the
edits the windows queue (`Action::Redact`, applied in the app's funnel). Redact
outside the region draws `pdfcer_gui_pagescope::page_scope`. The save picker is the app's: Apply
asks through `host::Host`, supplied once by `dialogs::redacthost::HOST`.
