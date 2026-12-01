# `text::settings::imagelimits` — the words of the image memory limits

Heading, the what-if-untouched and what-it-changes lines, and the two fields'
labels and notes for the engine's image-decode memory budget
(`max_image_memory`) and pixel cap (`max_image_pixels`). Used by
`pdfcer_gui_base::settingspages::images::limits`.

The title names the symptom that sends the operator looking — a picture that
is not on the page — rather than the mechanism. The notes accept exactly the
spellings `pdfcer_core::settings::parse_image_memory` and `parse_pixel_cap`
accept, since the fields parse through them.
