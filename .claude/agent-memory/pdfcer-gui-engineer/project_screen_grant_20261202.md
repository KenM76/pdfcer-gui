---
name: screen-grant-until-2026-12-02-2000
description: Ken granted use of his screen (real mouse/keyboard, on-screen drives) until 2026-12-02 20:00; expired after that
metadata:
  type: project
---

Ken, 2026-12-01 evening: "You can use my screen until 8pm tomorrow." Real input and on-screen drives are allowed until **2026-12-02 20:00** local. After that, [[user_keyboard_unless_says]] applies again: off-screen only.

**Why:** the PdfCraft PR #8986 printer-driver test and the Tab-hides-controls repro need native dialogs and real keystrokes.

**How to apply:** before 20:00 on 2026-12-02, prefer on-screen drives where they give better evidence (unblocks ~146 off-screen SKIPs too); still never print to a real queue and never touch the published build. After the deadline, treat this file as expired and delete it.
