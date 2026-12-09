---
name: consumed-row-moves-never-deletes
description: When briefing the librarian that an engine request is consumed, say its ENGINE_BACKLOG row moves to `shipped` — it deleted G351/G352's rows and two gates went red
metadata:
  type: feedback
---

A consumed engine capability keeps its ENGINE_BACKLOG row; the row moves from
`wanted` to `shipped` naming the call site. Never "remove the consumed rows".

**Why:** 2026-12-09 I told the librarian G351/G352 were consumed; it deleted
both rows. `check-engine-backlog` (every engine `[x] core / [ ] gui` row needs
a register row) and `walk-engine-backlog` failed a full gate run. The
register's own rule says no row is ever deleted. ENGINE_BACKLOG repeats
subsection headings (e.g. "Reading, navigation & printing") under every
verdict, so insert after the `## \`shipped\`` heading, not the first match.

**How to apply:** in every "consumed" brief, write "move its row to shipped",
then run `walk-engine-backlog.py --write <date>` and `check-engine-backlog.sh`
before the full gates. See [[feedback_backlog_row_record]].
