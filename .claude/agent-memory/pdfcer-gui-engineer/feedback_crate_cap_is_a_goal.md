---
name: crate-cap-is-a-goal
description: The 40,000-line crate cap is a logical goal, not a hard rule; a single-purpose crate (e.g. all on-screen wording) may sit over it.
metadata:
  type: feedback
---

The crate-size cap (check-crate-size.py, 40,000 production lines) is a goal for
splitting unrelated things apart, not a hard limit. A crate that does one thing,
such as holding all the on-screen wording, can be over it and that is fine.

**Why:** Ken, 2026-12-03, when I said the wording would be over the cap even
in a crate of its own: "I am sure that is fine for some things. Size limit I
expect isn't a hard rule but more of a logical goal."

**How to apply:** Split by responsibility, never by line count. A cohesive
crate over the cap goes in the baseline with a comment naming its single
purpose. The hard rule is still that the ceiling never rises. It is not a reason to
leave unrelated code jumbled together. See [[project_crate_split_standing]].
