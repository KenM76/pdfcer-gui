---
name: project-operator-hold-x-only
description: Since 2026-11-28 Ken has held all work except open X### requests and their dependencies, until a new channel note lifts it
metadata:
  type: project
---

Ken's channel note `note_2026-11-28_operator_hold_all_but_X_requests.md` (in both channel folders) holds everything except open `X###` requests and what they need: no new features, no G/E work an X doesn't need, no refactors. Held items get "held by operator 2026-11-28" in the roadmap. Reply to each X with `reply_X###_*`. Releases carrying X fixes and pin moves proceed.

**Why:** an operator scheduling decision; the note stays until he lifts it with a new note.

**How to apply:** at every loop tick, check the channel for a lifting note before picking backlog work. Idle ticks with no X work just watch the engine tag. Unclear case: do only the X-needed part. See [[feedback-idle-loop-works-backlog]] — overridden while the hold stands.
