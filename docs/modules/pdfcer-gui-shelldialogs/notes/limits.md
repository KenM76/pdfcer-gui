# `notes::limits` — which page-work limit a page reached

The render notes already count the parts of a page that were skipped or drawn
roughly. This module adds one more line, naming each limit that caused it with
the name it has in Settings ▸ Slow or incomplete pages, so the operator knows
which one to raise.

The renderer has no field for this. It names the limit inside its sample
notes, so `MARKS` matches that wording. Two real renders in the tests, one
with no page content allowed and one with no painted area allowed, fail if the
wording of those two changes.

## Limits this line cannot name

| Limit | Why |
|---|---|
| `max_ps_steps` | A gradient colour that runs out of steps is reported as a function that failed, not as a limit. |
| `max_tile_cell_bytes` | A pattern tile over the limit is drawn another way, and the renderer reports nothing. |

The renderer keeps at most twelve sample notes a page. On a page with more
kinds of finding than that, a limit reached late may be counted and not named.
