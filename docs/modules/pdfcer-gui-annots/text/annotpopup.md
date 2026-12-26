# `text::annotpopup` — pdfcer-gui-annots's part

Source: `crates/pdfcer-gui-annots/src/text/annotpopup.rs`. The rest of this module, and the posture its strings share, are in `docs/modules/pdfcer-gui-base/text/annotpopup.md`.

## Item notes

### `fn no_string_here_says_a_bare_dimension`

The same sweep `crate::text::panels::comments` runs, over this catalog,
and for its reason: **ce dimensions** are the ones pdfcer authors and
**pdf dimensions** are CAD-exported page content, they have opposite
properties, and the ambiguity has already sent one investigation down
the wrong path. A catalog is exactly the kind of file where a bare noun
slips in during a late reword, so this is swept rather than reviewed.

### `fn only_a_write_that_reached_nothing_says_so`

# Both directions, and the silent direction is the one that matters

`set_annotation_open` reaches up to two objects — the annotation's own
`/Open` when its subtype has one (§12.5.6.4 Table 172 gives it to
`/Text`; Table 169 gives it to nothing else), and the `/Popup`
companion's when there is one. **Any** write is a real edit with a real
undo entry, and confirming it would be noise: the tick is on screen and
it is what the operator asked for.

A build that spoke on every call would make the one sentence that
carries information — *"there was nowhere to record this"* —
indistinguishable from the two that carry none, which is the failure
this project calls a confirmation nobody reads.

### `fn open_state_written`

# The one outcome an operator cannot tell from a defect

`set_annotation_open` writes `/Open` on the annotation only when its subtype
has one — Table 172 gives it to `/Text` and Table 183 to `/Popup`, and
**nothing else in Table 169 carries the key** — and on the `/Popup`
companion only when there is one. An annotation with neither is a legal,
ordinary shape: the call succeeds, writes nothing, and pushes **no undo
entry**.

The affordance is gated on `crate::canvas::notepopup::model::can_record_open_state`
under R83, so this should be unreachable from the control. It is worded
anyway, because *"the button did nothing and said nothing"* is
indistinguishable from a broken build, and because the gate is this shell's
reading of the subtype rules while this sentence is the **engine's own
answer** — if the two ever disagree, the operator hears about it rather
than the disagreement being swallowed.

# `None` on success, and that is not silence

A write that landed needs no sentence: the tick is on screen, it is what
the operator asked for, and a confirmation for every ordinary success is
the noise that makes the exceptional message invisible. Same rule
[`crate::text::panels::comments::reply_posted`] follows.
