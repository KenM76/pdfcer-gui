# `pdfcer-gui-settings/redraw`

Makes every picture of an open document stale after its settings changed.

`every_page(doc)` is called once per open document when Settings is saved, by
`app::settings_window::adopt_settings`, after the document has been given the
new settings.

- The running render is stopped. It was started under the previous settings and
  carries the same `RenderKey` as the render that replaces it, so nothing would
  tell the two pictures apart when it landed.
- Every page's epoch moves. The page on screen no longer matches its epoch, so
  it is ordered again while its old picture stays up.
- The strip's cached pages are dropped. Their epoch no longer matches, so they
  could not be shown, and holding them would only use up the page-cache budget.
