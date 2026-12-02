---
name: fullscreen-viewport-stalls-in-sweep
description: The 3D viewer viewport (8750) can stop emitting frames in a native run (full screen 11-10, measure scan 12-02), so a click is never acknowledged; solo it passes
metadata:
  type: feedback
---

`the_model_viewer_zooms_at_the_pointer_and_fills_the_screen` FAILed only in the 545-check sweep on 2026-11-10: after going full screen, viewport 8750 traced no frames at all (only root frames) until the check's `gone`, so the Fit click was delivered to a viewport that never painted. Its `viewport-inner` briefly read the real monitor size (3424x1401), not the off-screen 1600x648.

**Why:** a sweep-only failure needs a named mechanism before it is waved through ([[feedback_passes_alone_trace]]).
**How to apply:** if it recurs, grep the trace for frames in the model viewport after `model-view-full-screen`; no frames = this stall, not a Fit regression. Worth a harness wait-for-frame guard if it repeats.

Recurred 2026-12-02 outside full screen: `the_3d_viewer_converts_projects_and_reframes_its_measures` with `--no-station`, 159th pointer step into viewport 8750 unacknowledged for 10 s (SKIP), no panic in the trace; the solo rerun passed. Native window on his desktop, so occlusion pausing the viewport's repaint is the leading suspect. Not seen in the station. Twice now — the wait-for-frame guard is due.
