---
name: crate-new-features-never-trim-to-fit
description: New features go in their own crate; deleting comments to fit under the core's ceiling is gaming the ratchet, not crating
metadata:
  type: feedback
---

Every new feature lands in a feature crate; the core crates (pdfcer-gui, pdfcer-gui-base) get only wiring. Ken, 2026-12-09: "Are new features being crated properly? … this was a request from the very beginning, so if it hasn't been followed I don't know why." (row O482)

**Why:** at b4804b5c the core sat at its 198,249-line ceiling (5× the 40k goal) and features kept landing in it by trimming old comments to make room (the Imposition window, the fling draft). check-crate-size.py counts comments, so trimming buys room; the gate measured size, never where a feature lives.

**How to apply:** every brief names the destination crate before code is written. If a feature needs core room, that is the signal to extract, never to trim. One extraction per release is scheduled work. See [[crate-split-is-standing-background-work]], [[crate-cap-is-a-goal]].
