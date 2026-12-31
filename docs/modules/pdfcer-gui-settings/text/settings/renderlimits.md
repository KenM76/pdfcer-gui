# `text::settings::renderlimits` — the words of the page-work limits

The page heading, the master choice, and each limit's name and note, used by
`pdfcer_gui_settings::renderlimits`. The render notes use the same names
(`pdfcer_gui_shelldialogs::notes`), so a limit named there can be found here.

Each note says what the operator sees when the limit is reached, a part left
out or drawn more coarsely, and what raising it costs, time or memory. The
engine's own names for the limits appear nowhere on screen.

`render_limit_amount` formats a value in the unit the operator would type it
in: a memory size for the two limits counted in bytes, a grouped whole number
for the rest.
