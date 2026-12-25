# `ui-verify/checks/roster`

`checks::roster` — **which checks exist, and the order the suite runs
them in.**

# Why this is its own file

## The seam, and the argument for it

The checks live in family crates (`tools/ui-verify-<family>`, built on
`ui-verify-core`); the bin is wiring only. Three things stay in the bin's
`checks` module, and each changes for a different reason:

| | `ui-verify-core` `check.rs` | `checks/mod.rs` | `roster.rs` |
|---|---|---|---|
| holds | the `Check` trait and the `CheckContext` | one `pub use` per family crate, re-exporting its check modules under `checks::<name>` | one `Box::new(..)` per check, in run order, each with the note explaining why it sits where it does |
| changes when | the harness gains a capability every check can use | a check module is added to or removed from a family | **any** check is added, removed or re-ordered |
| reviewed for | is the contract still right? | does this check exist, and in which family? | is it in the right place, and does its note say why? |

The roster grows with every feature the project ships; the trait barely
moves. Keeping an unboundedly growing list apart from a stable contract means
a landing never touches the contract's file.

## Two files, one order

The list is split at the selection ladder's text rung: `roster.rs` holds the
checks up to and including the descent into placed drawings, and
`roster/from_the_text_rung.rs` the rest. `all()` concatenates them, so the run
order is unchanged across the join. A new check goes in whichever half its
neighbours are in.

## The module declarations live in the family crates

A `mod` declaration defines the module path, so a check's path is
`ui_verify_<family>::checks::<name>`, fixed by the family crate that declares
it. `checks/mod.rs` re-exports each under `checks::<name>`, which is the path
the roster names; a reader asking "does a check for X exist?" looks in
`checks/mod.rs` first, then in the family crate it names.

## The ordering notes are content, not decoration

Several entries carry a paragraph about **why they are adjacent to the one
above** — a dependency (`unshare_form` SKIPs on what `form_selection`
asserts), a pairing (two checks that differ only in the document they open),
or a diagnosis that only reads correctly when two verdicts sit together in
the summary. Those notes travelled with the entries. Re-ordering this list
without reading them has cost this project a misdiagnosis before.
