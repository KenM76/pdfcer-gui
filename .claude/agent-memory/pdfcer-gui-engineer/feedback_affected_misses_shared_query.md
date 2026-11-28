---
name: affected-misses-shared-query
description: The --affected selector keys on shared tokens, so a change to a query every tool calls (the snap query) selects almost none of its callers; widen the set by hand
metadata:
  type: feedback
---
The release selector picked 11 of 784 checks for a change to the snap query in `canvas/measure/resolve.rs`, which every measure pick goes through. It matches checks by shared trace events, regions and command ids, and a query function has none of those. Ran from a subdirectory, ui-verify also SKIPs every check with "no binary to drive" — 62 SKIPs that look like a run.

**Why:** "skip what the change cannot reach, never what it can"; the selector's reach is narrower than the call graph.

**How to apply:** when the change is in a function shared by a tool family, add that family's checks by name (grep `--list`). Always run ui-verify from the repo root, and supply the sweep's `--pdf fixtures/a1-titleblock.pdf --doc-point 0,2000,320 --second-pdf fixtures/four-pages.pdf` for checks that need a document. Related: [[release-sweep-skips-untouched]], [[feedback_empty_check_list_runs_all]].
