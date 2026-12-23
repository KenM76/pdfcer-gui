# `pdfcer_gui_printdialog::prepress::colour` — Convert colours and Convert to PDF/X options

`ColourForm` holds the destination, rendering intent, the colour spaces to convert and, for PDF/X, the level.

- **Destinations offered:** the document's own output intent (Convert colours only: PDF/X embeds a profile's bytes and the intent's reader does not hand them out) and every installed output-class profile (`pdfcer_print::icc_profiles::installed_profiles`).
- **Intent:** one of the four ICC intents, or `None` meaning each object's own.
- **Apply gating** (`blocked`): no destination chosen; the document's intent chosen for PDF/X; or, for Convert colours, no colour space ticked.
- **Profile read at Apply.** `conversion` and `pdfx` read the profile file when Apply is pressed. An unreadable file returns `Err`, is named in the window through `refuse`, and nothing is pushed.
- Regions: `prepress.destination`, `prepress.destination:<intent|index>`, `prepress.level`, `prepress.level:<engine level name>`.
