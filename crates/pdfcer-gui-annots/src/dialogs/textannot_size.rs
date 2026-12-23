//! # `dialogs::textannot::size` — how big the note window opens, and where
//!
//! Each kind's height is a constant derived from what it adds, never measured
//! from the `Ui` laid out inside the window it sizes.

use pdfcer_gui_base::stamps::library::Library;
use pdfcer_gui_base::wordmarkup::TextAnnotKind;

/// The size the note window opens at, before it is squeezed by a narrow
/// application window.
pub(super) const WINDOW_PTS: egui::Vec2 = egui::vec2(420.0, 240.0);

/// **How much taller the sticky note's window opens**, in points.
pub(super) const STICKY_EXTRA_PTS: f32 = 190.0;

/// **How much taller the stamp's window opens**, in points.
///
/// [`STICKY_EXTRA_PTS`]'s argument. The stamp body is seven radio rows, a
/// heading and a wrapped disclosure where the text box has a four-line field,
/// and the size chooser adds a second heading, one combo row and a
/// second wrapped disclosure under all of it.
///
/// The ten sizes live inside the combo's POPUP, which is drawn in its own
/// layer and costs the window no height at all. That is the concrete reason
/// the chooser is a combo and the gallery is radios, stated here rather than
/// only in the size chooser: ten radio rows would have needed
/// roughly 250 pt and made the stamp the tallest of the three dialogs by a
/// wide margin, for a control every other program on his desk draws as a
/// dropdown.
///
/// The measured layout the constant is argued from:
///
/// | quantity | measured (content coordinates) |
/// |---|---|
/// | the window's content rectangle | `12 … 402` — 390 pt |
/// | Add / Cancel, pinned by `Host::scrolled` | `378 … 402` |
/// | ⇒ the SCROLLED body's viewport | `12 … 372` — 360 pt |
/// | the standard gallery | `12 … 278` |
/// | two of the operator's own stamps, one category | `278 … 360` |
/// | the Size chooser's combo row | `381 … 409` |
/// | its wrapped `.small()` disclosure below | to roughly `440` |
/// | ⇒ the body's real extent | 425 pt, in a 360 pt viewport |
///
/// The arithmetic the new number comes from, so a reader can redo it:
///
/// ```text
/// body viewport = WINDOW_PTS.y + STAMP_EXTRA_PTS + custom_extra
///                 - 24 (the window's insets)
///                 - 30 (the pinned footer and its spacing)
///               = 186 + STAMP_EXTRA_PTS + custom_extra
/// body needed   = 343 + custom_extra          (425 measured, less the 82 pt
///                                              the two custom stamps and their
///                                              category contributed)
/// ⇒ STAMP_EXTRA_PTS ≥ 157
/// ```
///
/// 190 is that floor with about 33 pt of slack, which buys the disclosure a
/// third wrapped line on a narrow window. `custom_extra` cancels out of the
/// inequality entirely — [`custom_extra_pts`] already pays for its own
/// content — which is why one constant can be right for a library of nought
/// stamps and a library of eleven.
///
/// ⚠ Deliberately generous, for [`STICKY_EXTRA_PTS`]' reason: over-tall costs
/// the operator nothing on a dialog he can resize and drag, and under-tall
/// costs him a control he cannot see.
///
/// ⚠ Derived from what is being ADDED and stated as a constant, never
/// measured from the `Ui` being laid out inside the window this sizes —
/// `print/layout.rs`' rule and `Host::fit`'s, which this project has met
/// three times as R128. A number read off a TRACE is not that loop: nothing
/// about the laid-out window can reach back and change a constant in this
/// file, which is precisely the property [`CUSTOM_STAMP_ROW_PTS`] relies on
/// too.
pub(super) const STAMP_EXTRA_PTS: f32 = 190.0;

/// The attach-file kind's file line and four-icon chooser.
pub(super) const ATTACH_EXTRA_PTS: f32 = 170.0;

/// The attach-sound kind's file line, two-icon chooser and two import choices.
pub(super) const SOUND_EXTRA_PTS: f32 = 170.0;

/// The media-clip kind's file line, type field, two triggers and the
/// temporary-file chooser.
pub(super) const SCREEN_EXTRA_PTS: f32 = 330.0;

/// The insert-text kind's new-paragraph choice and its sentence.
pub(super) const CARET_EXTRA_PTS: f32 = 70.0;

/// **How much taller the stamp's window opens for each CATEGORY of the
/// operator's own stamps**, in points.
///
/// A category costs a 6 pt space and one `.small()` heading. 26 pt is that,
/// rounded up.
pub(super) const CUSTOM_CATEGORY_PTS: f32 = 26.0;

/// **…and for each of his stamps**, in points.
pub(super) const CUSTOM_STAMP_ROW_PTS: f32 = 28.0;

/// **…and for the dynamic-stamp disclosure**, when the collection holds one.
pub(super) const CUSTOM_DYNAMIC_NOTE_PTS: f32 = 22.0;

/// **The most the operator's own stamps may add to the window**, in points.
pub(super) const CUSTOM_EXTRA_MAX_PTS: f32 = 320.0;

/// **How much taller the stamp window opens because the operator has stamps of
/// his own.**
#[must_use]
pub(super) fn custom_extra_pts(library: &Library) -> f32 {
    if library.is_empty() {
        return 0.0;
    }
    let categories = library.categories.len();
    let stamps: usize = library.categories.iter().map(|c| c.stamps.len()).sum();
    // `saturating` arithmetic is not available on f32 and is not needed: the
    // counts come from a directory scan and the cap below bounds the result
    // whatever they are.
    #[allow(clippy::cast_precision_loss)]
    let wanted = categories as f32 * CUSTOM_CATEGORY_PTS
        + stamps as f32 * CUSTOM_STAMP_ROW_PTS
        + if library
            .categories
            .iter()
            .any(|c| c.stamps.iter().any(|s| s.dynamic))
        {
            CUSTOM_DYNAMIC_NOTE_PTS
        } else {
            0.0
        };
    wanted.min(CUSTOM_EXTRA_MAX_PTS)
}

/// The smallest the note window may be, by resize or by squeeze.
pub(super) const MIN_WINDOW_PTS: egui::Vec2 = egui::vec2(320.0, 200.0);

/// How much of the application window is left clear on either side when the
/// note window has to be squeezed to fit it.
///
/// Purely so a squeezed dialog does not sit edge-to-edge with the window it
/// belongs to, which reads as a rendering fault rather than as a dialog.
pub(super) const SCREEN_MARGIN_PTS: f32 = 40.0;

/// **How big the note window opens**, given the application window's content
/// rectangle.
#[must_use]
pub(super) fn window_size(
    screen: egui::Rect,
    kind: TextAnnotKind,
    custom_extra: f32,
) -> egui::Vec2 {
    //
    // ⚠ The text box is now the ONLY kind with no addition, so this match no
    // longer folds two arms into one. Written out rather than left as
    // `_ => 0.0`, so a fourth kind is a compile error here instead of a
    // silently unsized dialog.
    let extra = match kind {
        TextAnnotKind::Sticky => STICKY_EXTRA_PTS,
        // `custom_extra` is added to the stamp's arm and nowhere else. The
        // caller computes it from the library, and the other two kinds have no
        // gallery to put one in — see [`custom_extra_pts`] for why counting the
        // operator's stamps is not the feedback loop this file forbids three
        // times.
        TextAnnotKind::Stamp => STAMP_EXTRA_PTS + custom_extra,
        TextAnnotKind::Attachment => ATTACH_EXTRA_PTS,
        TextAnnotKind::Sound => SOUND_EXTRA_PTS,
        TextAnnotKind::Screen => SCREEN_EXTRA_PTS,
        TextAnnotKind::Caret => CARET_EXTRA_PTS,
        TextAnnotKind::TextBox | TextAnnotKind::Callout => 0.0,
    };
    egui::vec2(
        WINDOW_PTS
            .x
            .min(screen.width() - SCREEN_MARGIN_PTS)
            .max(MIN_WINDOW_PTS.x),
        // Clamped to the application window, minus the same margin the width
        // leaves, so a tall dialog on a short screen is squeezed rather than
        // running off the bottom — and floored at `MIN_WINDOW_PTS.y` for the
        // reason `window_size`'s width floor exists: an unreachable negative
        // size becomes reachable the day somebody adds a monitor at 250 %.
        (WINDOW_PTS.y + extra)
            .min(screen.height() - SCREEN_MARGIN_PTS)
            .max(MIN_WINDOW_PTS.y),
    )
}

/// **Where the note window opens**, in the application window's own screen
/// coordinates.
#[must_use]
pub(super) fn opening_position(screen: egui::Rect, size: egui::Vec2) -> egui::Pos2 {
    egui::pos2(
        ((screen.width() - size.x).max(0.0) / 2.0).max(0.0),
        ((screen.height() - size.y).max(0.0) / 3.0).max(0.0),
    )
}
