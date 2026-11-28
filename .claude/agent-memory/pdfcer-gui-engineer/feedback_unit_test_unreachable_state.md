---
name: unit-test-unreachable-state
description: A unit test can set up a state the UI can never produce; drive the gesture before trusting a fix built on it
metadata:
  type: feedback
---

A unit test can build a state the canvas cannot reach. A test that calls the
selection API directly passed, and passed its falsification, while the change
it covered had no reachable caller. `select_annot` followed by `select_only`
makes a mixed content-plus-comment selection, but every canvas gesture clears
one kind when it sets the other (`SelectionState` holds one or the other).
The driven check exposed this: Shift+click on a comment after Select All left
`selection=false`.

**Why:** a fix wired for an impossible state is a mechanism with no caller
(see [[feedback_delete_workaround]]), and the green unit test made it look shipped.

**How to apply:** before fixing a defect that needs state X, drive the
gesture that produces X first. If no gesture can produce it, the defect is
somewhere else. Save the patch to D:\scratch and back the change out.
