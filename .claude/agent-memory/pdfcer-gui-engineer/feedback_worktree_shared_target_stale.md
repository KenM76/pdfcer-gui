---
name: worktree-shared-target-stale
description: Two worktrees sharing target/ share fingerprints keyed on RELATIVE paths + mtime; an edit older than the other worktree's build is treated as fresh
metadata:
  type: feedback
---

Two worktrees building into the one `target/` record dep-info with paths relative to
the workspace root, so their artifacts share fingerprints. A file edited in worktree B
*before* worktree A's build finished is older than A's artifact, and B's build calls the
crate Fresh: it compiles B against A's source. Seen 2026-12-08: `CLOSE_PANEL` "not found"
on x86_64 only; arm64 (built earlier by A) was fine. Disabling sccache did not help.

**Why:** the rule "one target folder" (CLAUDE.md) is right for disk, but it makes the
mtime check cross-worktree.

**How to apply:** after editing in a worktree while another worktree is building, `touch`
the edited files (`git diff --name-only | xargs touch`) before building. A "not found"
for a symbol you just added, on one target only, is this. See [[feedback_thing_measured_never]].
