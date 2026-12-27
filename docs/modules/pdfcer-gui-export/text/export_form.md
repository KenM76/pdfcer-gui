# `text::export_form` — export's share of the wording

Source: `crates/pdfcer-gui-export/src/text/export_form.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-files/text/export_form.md`.

## Item notes

### `fn no_form`

Distinct from [`no_fields`], and the two are not pedantry: a document with
no form has nothing to export and never will until fields are added, while a
document with an empty form is one somebody has already started. The remedy
differs, so the sentence does.

### `fn wrote_fdf`

The format is named in the operator's terms — *"the format Acrobat
uses"* — because `FDF` is an acronym that tells somebody who does not
already know it precisely nothing, and the reason to pick it over the other
two is exactly that other software reads it.

### `fn neutralised`

See the module header. The three things this sentence has to carry:

**How many**, because one is a curiosity and forty is a form somebody has
been putting expressions into on purpose.

**Which**, because the operator may need to check the value survived
intelligibly — a part number `-40C` is a legitimate value that a spreadsheet
would otherwise read as arithmetic, and its owner should know it now reads
with a leading quote.

**What was done**, in the passive voice of a thing pdfcer did rather than a
thing that went wrong. It is a protection, and an operator who reads it as
an error will go looking for a way to switch it off.

The field list is **elided in the middle** past a few names. A status line
is one line; naming four hundred fields would push everything else off it,
and the first and last names are what an operator scans to recognise the
group.

### `fn written_to`

Its own sentence rather than a clause on the format line, because the two
answer different questions and an operator scanning for *"where is it?"*
should not have to read past *"what is it?"*.
