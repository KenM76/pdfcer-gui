# `pdfcer-gui-decline/line`

The status bar's one-line painter, and the row it draws in.

## Item notes

### `const ROW_HEIGHT_PTS`

[`show`] allocates exactly this, so the bar's content height is a
constant rather than a function of what there is to say — which is the
second half of the R128 defence and the reason the disclosure draws its
line *beside* the triangle rather than beneath it.

### `const NOTES_WIDTH_FRACTION`

The notes are the *least* urgent thing on this surface (`DEFECTS.md`:
"excellent information, wrong prominence"), so on a narrow window they
yield to the navigation controls rather than squeezing them. The full
text is always available on hover, so nothing is lost — only deferred.

### `fn disclosure_line`

The shared body of the status bar's disclosures and the worded decline: the
R128 defence here is not one rule but four small ones that only work
together — a **bounded** sub-region so a long sentence cannot push the
navigation controls off the right of the bar, a **fixed** row height,
`truncate()` rather than wrapping (wrapping is how a one-row bar becomes a
two-row bar, which is the feedback loop with extra steps), and the full text
on **hover** so eliding defers rather than loses. Two hand-written copies
would be two chances to omit one of the four, and the omission would show up
as a page that re-fits itself at the moment an operator finishes a gesture.

`region` is published so `ui-verify` can assert the sentence is on screen
and legible rather than merely constructed — which, for a disclosure, is the
whole of the requirement.
