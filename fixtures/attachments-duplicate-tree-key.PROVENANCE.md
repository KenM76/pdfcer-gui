# `attachments-duplicate-tree-key.pdf` — one name-tree key, two files

A byte copy of the engine's `fixtures/synthetic/attachments/duplicate-tree-key.pdf`
at pdfcer `v0.208.0`, written by
`git -C D:/Dev/pdfcer show v0.208.0:fixtures/synthetic/attachments/duplicate-tree-key.pdf`.
Copied rather than read from the engine's tree because the engine's checkout is not
guaranteed to be at the pinned tag.

A flat `/EmbeddedFiles` tree with the key `dup.txt` twice (payloads `first` and
`second-longer`) and `unique.txt` once. ISO 32000-1 §7.9.6 gives no rule for a
repeated key, so the engine's copy, cut and detach refuse it with
`AttachmentKeyRefusal::SharedTreeKey` and stage nothing; the unique key still works.

Used by `crates/pdfcer-gui-panels/src/attachments/clip.rs`'s tests: a Copy or Cut of
the shared key puts the engine's own refusal on the status row and nothing on the
clipboard.
