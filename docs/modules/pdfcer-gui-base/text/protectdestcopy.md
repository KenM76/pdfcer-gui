# `text::protectdestcopy` — where a protected or signed copy goes

The Encrypt / Permissions window (`pdfcer-gui-protect`) and the Sign window
(`pdfcer-gui-signdialog`) offer the same destination choice, a new file or the
one on disk, and say it in the same words. The words are here, below both, so
neither window's crate depends on the other. `text::redactdestcopy` is the
redaction window's own wording of the same choice.

## Item notes

### `fn destination_heading`

The whole destination mechanism is `pdfcer_gui_redact::dialogs::redact`'s, followed
deliberately rather than re-invented — see `pdfcer_gui_protect::dialog`'s
page. The wording differs only where the act differs: a redaction destroys
content, and this replaces a file.

### `fn destination_replace_tooltip`

Softer than the redaction's equivalent, and deliberately: nothing here
destroys content. What it destroys is the **unprotected copy**, and on the
remove-protection job the opposite — the protected copy. Both are recoverable
only by having kept the other one, which is what the sentence says.
