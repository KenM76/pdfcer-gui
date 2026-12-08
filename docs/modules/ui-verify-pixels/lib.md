# ui-verify-pixels

The harness's pixel oracle: the screenshot buffer (`image`), PNG in and out
(`png`), the contrast and ink measures read from it (`pixels`), and the
rectangle and point types (`geom`) and the one error type (`error`) they
speak in.

    ui-verify  ->  ui-verify-pixels  ->  std

It depends on std alone, for the reason `error` gives: the harness is what
is reached for when the application misbehaves, and every dependency is a
way for it to fail to build that day. `Image::load_png` decodes through
`powershell.exe`, a process rather than a crate.

**Paths are unchanged for callers.** `ui-verify` re-exports all five modules
and the `bail!` macro at its root, so `crate::geom::PixRect` inside the
harness and `ui_verify::pixels` in its integration tests resolve as before.
