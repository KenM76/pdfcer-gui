---
name: pause-next-release-after-v0190
description: Ken 2026-12-02 — finish the engine v0.190.0 release, then pause all work on the next release until he resumes it
metadata:
  type: project
---

Ken, 2026-12-02 ~14:10: "Finish this release then pause work on the next release." The release in flight is the engine-v0.190.0 one. After it publishes, start **no** pin move, feature build or release, even one that is pre-approved, until Ken says to resume.

**Why:** an operator scheduling call; no reason was given.

**How to apply:**
- The parked work is O471–O473: the dimension override box defaulting to `<DIM>`, multi-line text and the symbol palette, all needing the engine at v0.193.0+. Its drafts are in `D:\scratch\o471\` (label.rs, strings.rs, the ui-verify check and its doc).
- Also parked (Ken, 2026-12-02 ~15:20, "for the next version when unpaused"): O474 callout tip/knee/box/ending editing (engine X131), O475 live preview re-edit of existing text box/callout (GUI-only, `free_text_note_preview`), O476 Ctrl+B/I/U in text boxes (engine X132). Rows drafted in `D:\scratch\o471\operator_rows_O474_O476.md` — append to OPERATOR_REQUESTS.md after the release publishes (tree must stay clean for packaging).
- Full-tool audit (Ken: "fix fully ... any other tools missing these features"): reports in `D:\scratchudit\`, GUI plan = `gui_plan.md` (21 packages; #1 = Format-tab colour/opacity BUG on text box/note/stamp), engine requests X133–X160 filed. Next version builds O471–O476 + the plan.
- When Ken resumes: pin the engine, apply the drafts, drive the check, release.
- Until then, loop ticks only watch and report. Delete this file when he resumes.
