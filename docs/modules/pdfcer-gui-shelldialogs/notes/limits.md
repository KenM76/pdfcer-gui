# `notes::limits` — which page-work limit a page reached

The render notes already count the parts of a page that were skipped or drawn
roughly. This module adds one more line, naming each limit that caused it with
the name it has in Settings ▸ Slow or incomplete pages, so the operator knows
which one to raise.

The renderer publishes the set as data (`Diagnostics::all_limits_reached`), so
every limit is named, including one reached after the renderer's own note list
was full, and one that only made a pattern coarser.
