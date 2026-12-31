# `pdfcer-gui-commandtext/text/security`

The Security tab's Encrypt, Permissions and Trust commands. What the window
behind Encrypt and Permissions says is `pdfcer_gui_protect::text::protect`.

## Item notes

### `fn group_file_security`

It lives here rather than in `pdfcer_gui_base::text::ribbon` with the other group
captions because the caption is part of these commands' wording: splitting
three words off into another file buys nothing but a second place to look.
`pdfcer_gui_chrome::ribbontabs::security` calls it by its full path.

### `fn file_encrypt`

# The label is a verb and the ellipsis is a promise

*Encrypt…* rather than *Password…*, because the label has to be true of all
three things the control does — set a password, change it, remove it — and
*Password…* reads as "set one". Encryption is what the file gains or loses;
the password is how it is keyed.

**The tooltip names all three jobs**, because the control's most surprising
property is that the one button also takes protection OFF. A user who wants
to unprotect a drawing will not look under a button called Encrypt unless it
says so, and the alternative — three ribbon controls for one subject — is
three chances to press the wrong one.

And it names the refusal in the same sentence. A signed document is
refused by the engine, by name, and finding that out by pressing is the R9
failure this project has paid for: *an unavailable capability renders
nothing, and a button that fails on press is worse than either.* The control
stays present — whether THIS document is signed is not known when the ribbon
is built — so the hover says what will happen.

### `fn file_permissions`

The tooltip's **first job is the disclosure**, not the description. This
is the one control in pdfcer whose plain reading is false: a list of
tick-boxes labelled Print, Copy and Change looks exactly like a set of
locks, and it is not one. The full sentence is on screen the moment the
window opens (`pdfcer_gui_base::text::security::permissions_are_advisory`); the
tooltip carries the short form so an operator who only ever hovers still
meets it.
