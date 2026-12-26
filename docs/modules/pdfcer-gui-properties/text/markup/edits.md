# `text::markup::edits` — pdfcer-gui-properties's part

Source: `crates/pdfcer-gui-properties/src/text/markup/edits.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/markup/edits.md`.

## Item notes

### `fn a_delete_with_no_collateral_produces_no_sentence`

The overwhelmingly common annotation has no pop-up, no replies and no
group. A sentence that appeared on every selection would be read the
first three times and skipped for ever after, which is exactly what makes
the interesting case invisible when it finally arrives.

### `fn deletion_would_take`

# The future-tense twin of [`deleted_collateral`], and why they live together

They are one vocabulary in two tenses and they must not drift. A preview that
says *"1 reply will be left without the comment it replied to"* followed by a
disclosure that says *"1 grouped annotation is now on its own"* has described
two different acts, and the operator has no way to tell which of the two
lied. Keeping them adjacent in one file is the cheapest guard available — a
reader editing either one sees the other — and the counts they render come
from **one engine body**: `plan_annotation_deletion` is shared between
`annotation_deletion_preview` and `delete_annotation` precisely so that
*"the warning cannot disagree with the act."*

# Why this is worth showing at all, in the engine's own words


A reply three rows down a scrolled Comments list is not visible, and this
shell's delete carries no confirmation dialog by deliberate decision
(decision 024 §4.4's no-confirm carve-out, which is **conditioned on the
result being visible**). So the only moment this fact can reach the operator
is while the annotation is selected and before the key goes down, which is
where the panel puts it.

# It returns `None` far more often than not, and that is the design

The overwhelmingly common annotation has no pop-up, no replies and no group,
and there is nothing whatever to say about deleting it. A sentence that
appeared on every selection would be read the first three times and skipped
for ever after — which is the failure mode that makes the *interesting* case
invisible. R9: nothing to say renders nothing.

**It does not say "removed" and it does not mention the file.** Deleting
an annotation takes an entry out of `/Annots`; it does not touch page
content, and an incremental save leaves the previous revision in the file.
`docs/core-api/03-capabilities.md` §3.4 — *"delete is not redaction"* — and
[`deleted_collateral`] observes the same rule in its own wording, which is
the other half of why these two functions sit together.
