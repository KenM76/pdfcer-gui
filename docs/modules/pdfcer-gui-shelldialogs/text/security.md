# `text::security` — shelldialogs's share of the wording

Source: `crates/pdfcer-gui-shelldialogs/src/text/security.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/security.md`.

## Item notes

### `fn password_cancel`

*Cancel*, not *Close*: it abandons an attempt the operator started, and
the tab stays in the document list showing why it did not open. Nothing is
lost by pressing it.

### `fn password_rejected`

It says **which attempt** this was, and that is not decoration. Without
it, a second wrong password produces a dialog identical to the first, and an
operator who did not see the field clear cannot tell whether their press
registered at all — the same ambiguity the measure tools' running count
exists to remove.

It does **not** say how many attempts remain, because there is no limit:
pdfcer is reading a local file and rate-limiting the operator's own guesses
at their own document would be theatre.

### `fn password_needs_normalisation`

# Why this is not "wrong password", and why the engine made it a
separate error

`DocError::PasswordRequiresNormalisation` exists, in `pdfcer-core`'s own
words, *"so that failure does not masquerade as `PasswordRequired`'s 'you
typed it wrong', which would send the operator to re-check a password that
was correct."*

The mechanism: `/R` 5 specifies **SASLprep** (RFC 4013) over the password
before hashing, and pdfcer does not implement it — no stringprep dependency
was taken for a read-only increment. For an all-ASCII password SASLprep is
the identity, so this can only ever arise from a password containing
something else.

⇒ So the sentence tells the operator the true thing: **the password may be
perfectly correct**, and pdfcer cannot prove it either way. Sending them to
re-type it would be this program wasting their afternoon on its own
limitation.
