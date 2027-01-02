# `text::settings::rasterchoices` — the words of the drawing choices

The page heading, each question and its answers, used by
`pdfcer_gui_settings::rasterchoices`. Each answer is a `RasterAnswer`: the
value the settings file holds, whether it is the normal one, a label and a note.

Each note says what the operator sees, not how the renderer works: a seam
between pictures, text that looks heavier, a line that fades. The normal answer
says so in its label. The tests hold that it is the one the renderer uses by
itself, so an engine whose own choice changes fails them.
