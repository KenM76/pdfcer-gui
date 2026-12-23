# `protect` — the window behind **Encrypt…** and **Permissions…**

`OPERATOR_REQUESTS.md` **O119**: *"yes add encryption and permissions"*.

`ProtectDialog` is the `Ui` half. Everything decidable without a window (what
the document says today, which jobs it may be offered, which engine verb a
choice reaches, the atomic write) is `pdfcer_gui_base::protect`, so the rules
are asserted headlessly. The file is split: `protect.rs` holds the state, the
gates and the commit; `protect/form.rs` draws the body (`body`,
`standing_section`, `change_section`, `permission_ticks`,
`destination_choice`, `confirm_row`). The save picker comes through the
signdialog `Host`'s `pick` with `Pick::SaveCopy`.

## 1. Two sections in a fixed order

The window shows the document's current state before offering to change it.

| § | heading | what it is | movable |
|---|---|---|---|
| 1 | `text::protect::standing_heading`: *"This document, as it is now"* | a read-back: the cipher, which password opened it, and each of the eight permission bits with the document's own three-valued answer | no |
| 2 | `text::protect::change_heading`: *"What to change"* | the job, the passwords, the permission ticks, the destination | yes |

Nothing in §1 is a control and nothing in §2 has a hard-coded default: every
tick is seeded from `Standing::initial_ticks`, which reads the file.
`choose_job` reseeds from the same source, so going from *remove the
protection* back to *change the passwords* never leaves a previous job's
ticks. On an unprotected document the read-back is eight ticks, and
`text::protect::permissions_start_open` says so in words, because true ticks
and a convenient default look identical.

## 2. Three disclosures, all on screen

| # | the fact | drawn where | when |
|---|---|---|---|
| 1 | a permission is a request, not a lock: `text::security::permissions_are_advisory`, the engine's sentence, in the danger role | above the tick-boxes | every job that writes permission bits |
| 2 | a signed document is refused: `text::protect::signed_refusal` | instead of the whole form | the document carries a signature |
| 3 | re-permissioning needs the owner password: `text::protect::owner_password_note` | above the current-owner field | every job on an already-protected file |

Disclosure 1 is the engine's `EncryptionSettings::PERMISSIONS_DISCLOSURE`,
not re-worded here. Disclosure 2 is R9: the ribbon controls stay present
because whether this document is signed is unknown when the registry is
built, so the window states the refusal, names the count and offers nothing:
no greyed form, no button that fails on press.

## 3. Saving

Protecting rewrites every byte, as applying a redaction does, so the
mechanism is the redaction dialog's (`pdfcer-gui-redact`), part for part.

| | behaviour |
|---|---|
| default destination | a new file, chosen in the picker (`Destination::NewFile`) |
| suggestion | never the source: `-protected` or `-unprotected` (`suggested_path`) |
| replacing the original | `Destination::ReplaceOriginal`: one extra acknowledgement naming the file, no picker; offered only when `can_replace_original` (`is_file` on the source) |
| the write | temp file then rename, atomic (`Prepared::write_to`) |
| confirm control | the label is the consequence: an ellipsis promises a picker, naming the file promises none |
| the open document afterwards | untouched, and the outcome sentence says so |

Replacing takes no picker: a picker pre-filled with the source is the shape
of every accidental overwrite. The engine cannot defer the write to a later
Save: the three encryption verbs return bytes and stage nothing in a session.

`commit` calls the engine before the picker on the new-file path, so every
failure this surface can meet (wrong owner password, a signed document the
census missed, an unreachable CSPRNG) arrives before the operator names a
file.

## 4. No `Action`

A dialog uses the action funnel when it edits this document; this one never
does. Every job produces bytes on disk and the open session is not mutated:
two of the three engine verbs take `&mut EditSession`, and what they clear is
the guard that stops the next `Ctrl+S` writing plaintext objects into a file
of AES ciphertext. See `pdfcer_gui_base::protect`.

## 5. After a replace the window is stale, and says so

A protected file looks identical to its source, so `text::protect::written`
names the file to re-open (rule 4: report separately, do not pretend).

## 6. Headings are not `.strong()`

`tools/gates/check-strong-text.sh` and `DEFECTS.md` D11: `.strong()` resolves
to the accent-filled widget colour, pale on pale. The hierarchy is carried by
layout and wording: a rule and a gap between sections, full-phrase headings
and `.small().weak()` notes.

## 7. Document-scoped

Closing the document discards the unsaved bytes.

## Item notes

### `const REGION_STANDING`

Declared whenever the form is drawn; its absence from a trace is the evidence
that a form offered to change something it never reported.

### `const BODY_FLOOR`

A floor under the body: with none, `available_height()` minus a reservation
goes negative and a negative `max_height` is a silently empty scroll area.

### `enum Phase`

A state machine: the states are mutually exclusive.

### `fn fmt`

Five fields hold a typed password, so `Debug` is hand-written and prints
lengths; a derived one would put the passwords into the trace file. They are
`String` rather than `Secret` because `egui::TextEdit` binds to a `String`.

### `fn open`

A `Standing::read` and a signature census; no rewrite.

### `fn ready_to_confirm`

The whole of the confirm rule, pure:

1. A form is being filled in (a refusal or finished write has no confirm).
2. The current owner password is present on every job acting on a protected
   document.
3. The new owner password is present on every job that sets one; a blank one
   gives protection anybody can remove (`text::protect::owner_password_required`).
4. Both copies of both new passwords match.
5. The two new passwords differ: the owner password ignores `/P`, so if it also
   opens the document every reader is the owner. The engine leaves this to the
   surface.
6. The replace acknowledgement, when replacing.

### `fn gates`

The outstanding conditions, computed from the expressions that decide whether
each control is drawn, so the disabled-hover sentence never points at a field
that is not on screen (`text::protect::confirm_disabled`). `Gates` is a named
struct, not positional `bool`s.

### `fn granted`

`always_granted` bits are forced in regardless of the tick, so the list is
what the written file will say.

### `fn has_non_ascii_password`

Asked of the boxes, so the warning appears while typing.
`EncryptionSettings::has_non_ascii_password` is the engine's predicate, which
`prepare` calls for the trace line.

### `fn failure_line`

A free function mapping every `PrepareFailure` to its sentence; a new variant
is a compile error here.

### `fn job_label`

Free, in `form.rs`: `Job` lives in `pdfcer_gui_base::protect`, which holds no
operator-facing strings.

### `fn open_for`

The dispatch target for `file.encrypt` and `file.permissions`. It declines
unless a document is open: the ribbon control is gated on `doc.open`, a chord
bound to the same id is not, and this is the one place the dialog is built.
