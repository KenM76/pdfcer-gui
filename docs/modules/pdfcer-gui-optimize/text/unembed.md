# `text::unembed` — optimize's share of the wording

Source: `crates/pdfcer-gui-optimize/src/text/unembed.rs`. The posture these strings share is in `docs/modules/pdfcer-gui-base/text/unembed.md`.

## Item notes

### `fn remove_row`

The **shared-program** case is disclosed on the row and is the one an
operator cannot possibly infer: two fonts may point at the same stream, and
when the other one is not part of this operation the key comes out of this
descriptor while the **bytes stay in the file**. So the font is unembedded
and nothing is recovered, which looks exactly like a bug from outside.
