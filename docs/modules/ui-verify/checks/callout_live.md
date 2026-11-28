# `a_callout_points_at_what_it_annotates`

**Detects:** a Callout tool that opens no box where the drag ends, words that
are not typed in place, or a saved annotation that is a plain text box with no
leader to the point dragged from.

## Drive

1. Open a copy of the multi-select fixture in Review with Markup ▸ Callout
   armed, with `PDFCER_DIAG_SAVE_PATH` set by `run_on`.
2. Drag from (240, 120) to (300, 200) on blank paper; require
   `text-box-draft-begun … callout=` within 1.5 pt of (240, 120).
3. Type a word; require `text-box-preview … callout=true` drawn to pixels.
4. Ctrl+Enter, then Ctrl+S.

## Oracle

The saved file, whitespace removed, contains `/IT/FreeTextCallout`,
`/CL[` (the leader), `/LE/OpenArrow`, `/RD[` (the box
inset inside the widened `/Rect`) and the word. The saved bytes judge, because
the preview can draw a leader the commit never writes.
