//! # `constrain` — what Shift does to a drag, written down once
//!
//! ## Why this module exists at all
//!
//! `ui-conventions/drag-moves.md` D5: modifiers constrain, and the constraint
//! is announced. Shift-preserves-aspect is not an advanced feature, it is *the*
//! resize convention — PowerPoint, Illustrator, a drawing program, Figma, Visio and
//! AutoCAD all answer Shift the same way. An operator who holds Shift and gets
//! a free-form resize does not conclude that pdfcer chose differently. They
//! conclude it is broken, and they are close enough to right.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/constrain.md`.
//!
//! ## conventions: drag-moves
//!
//! This module *is* an answer to D5 rather than a surface of its own, so the
//! rows below are answered as they apply to the constraint itself.
//!
//! - D1 live-preview: the constraint is a pure filter on the live delta, so the
//!   ghost the caller already draws is the constrained one from the first
//!   frame Shift is down.
//! - D2 derived-from-commit: there is one filtered value per frame and both the
//!   preview and the commit read it — the callers apply [`axis`]/[`aspect`]
//!   *before* the split, never twice.
//! - D3 escape-cancels: nothing here holds state, so there is nothing to
//!   abandon; the gesture machine's cancel is unaffected.
//! - D4 one-undo-entry: WAIVED — this changes the value a drag commits, never
//!   how many commits it makes.
//! - D5 modifiers-constrain: this module.
//! - D6 snapping: WAIVED — Shift and snapping are independent; the caller
//!   applies snapping to the constrained delta, which is the order every
//!   program uses (constrain the intent, then land it on a target).
//! - D7 no-op-is-not-an-edit: WAIVED — a constraint can only reduce travel, and
//!   the zero-travel guard belongs to each drag's own commit path.
//! - D8 grab-point: [`toward`] exists precisely so an absolute-position drag
//!   keeps its grab point — it filters the *displacement from the press*, never
//!   the pointer's raw position.
//! - D9 disclosure: [`caption`] on the status row, off-canvas, while the
//!   constraint is live.

use pdfcer_gui_foundation::pagespace::{PagePt, PageVec};

/// Which of the two page axes a constrained translation is locked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Left and right; vertical travel is discarded.
    Horizontal,
    /// Up and down; horizontal travel is discarded.
    Vertical,
}

/// What a live constraint is doing, for the announcement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    /// A translation pinned to one axis.
    Axis(Axis),
    /// A resize keeping the object's proportions.
    Aspect,
    /// A corner resize released from its proportions.
    Free,
    /// A rotation snapping to fixed steps.
    ///
    /// The third flavour of the same convention, and the one that is neither an
    /// axis nor a ratio: `drag-moves` D5 says *"Shift constrains to an axis or
    /// preserves aspect"*, and for a rotation every program in the class means
    /// **steps of 15°**. [`STEP_DEGREES`] owns the number.
    Angle,
    /// A drawn segment whose direction from the previous point snaps to
    /// [`STEP_DEGREES`] — an arrow, the next vertex of a polyline or polygon,
    /// the next pick of a measure tool. The same step as [`Self::Angle`], with
    /// its own sentence: nothing is turning.
    Direction,
}

/// How many degrees a constrained rotation or direction snaps to.
///
/// Fifteen divides both the right angle and the diagonal, so all eight of the
/// directions an operator usually wants are reachable.
pub const STEP_DEGREES: f64 = 15.0;

/// Round a radian angle to the nearest [`STEP_DEGREES`].
#[must_use]
pub fn snap_angle(radians: f64) -> f64 {
    let step = STEP_DEGREES.to_radians();
    (radians / step).round() * step
}

/// **Where `at` lands when the direction `from → at` snaps to the nearest
/// [`STEP_DEGREES`].**
///
/// The pointer is projected onto the snapped ray, so the segment's length is
/// the pointer's reach along that direction — the nearest point the constraint
/// allows. A pointer on `from` has no direction and is returned unchanged.
///
/// Works in any space whose axes are scaled alike (canvas, screen, PDF user
/// space): a uniform scale or a quarter-turn page rotation maps a multiple of
/// 15° onto a multiple of 15°.
#[must_use]
pub fn along_step(from: PagePt, at: PagePt) -> PagePt {
    let v = at - from;
    if v.length() < f64::EPSILON {
        return at;
    }
    let dir = PageVec::angled(snap_angle(v.angle()));
    from + dir * v.dot(dir)
}

/// The axis a delta has travelled furthest along.
#[must_use]
pub fn dominant(delta: PageVec) -> Axis {
    if delta.x.abs() >= delta.y.abs() {
        Axis::Horizontal
    } else {
        Axis::Vertical
    }
}

/// **Lock a displacement to one axis.**
#[must_use]
pub fn axis(delta: PageVec) -> PageVec {
    match dominant(delta) {
        Axis::Horizontal => PageVec::new(delta.x, 0.0),
        Axis::Vertical => PageVec::new(0.0, delta.y),
    }
}

/// **The absolute form of [`axis`]: where the pointer would be if it had stayed
/// on one axis from the press.**
///
/// For the drags whose outcome carries a *position* rather than a displacement
/// — a Bézier handle, a perimeter vertex — because those verbs take the point
/// the thing is going to, not how far it moved.
///
/// It filters `at - from`, never `at`. That is [`drag-moves` D8] restated:
/// the grab point survives because the constraint acts on the displacement, so
/// a handle grabbed three pixels off its centre stays three pixels off its
/// centre for the whole locked drag instead of snapping onto the axis line.
///
/// `from` is whatever the caller decides the drag is measured from, and the two
/// callers decide differently on purpose: a perimeter vertex measures from the
/// **press**, because it is a translation and the grab must be preserved; a
/// Bézier handle measures from its **anchor**, because a control point's
/// meaning is its direction and distance from the on-curve point it belongs to,
/// and locking it to the anchor's horizontal is what makes a smooth join.
///
/// [`drag-moves` D8]: https://example.invalid/ "ui-conventions/drag-moves.md D8"
#[must_use]
pub fn toward(from: PagePt, at: PagePt) -> PagePt {
    from + axis(at - from)
}

/// **Lock a pair of scale factors to a common ratio.**
#[must_use]
pub fn aspect(sx: f64, sy: f64) -> (f64, f64) {
    if !sx.is_finite() || !sy.is_finite() {
        return (sx, sy);
    }
    let s = if (sx - 1.0).abs() >= (sy - 1.0).abs() {
        sx
    } else {
        sy
    };
    (s, s)
}

// ===========================================================================
// The call sites, one function per kind of constraint
// ===========================================================================
//
// APPLY AND ANNOUNCE ARE ONE CALL, and that is the point of this section.
//
// A caller cannot reach the arithmetic without the announcement, or the
// announcement without the arithmetic, because a drag that constrains silently
// is not a smaller version of this feature — it is `drag-moves` D5's stated
// failure mode: the operator holds Shift, gets a result they did not expect,
// and cannot tell whether the modifier did anything.
//
// Letting each drag pair the two for itself would also spell "is Shift down" at
// every call site, which is the predicate-with-two-claimants failure the module
// header forbids.
//
// Each function takes `active` rather than reading the modifier itself, because
// *which* modifier constrains is the canvas's decision and this module's job is
// what it does.

/// **A constrained translation**: the delta to move by, announced.
///
/// For the drags whose outcome is a displacement — the object move and the
/// ce-dimension label placement, which share one gesture.
#[must_use]
pub fn translate(ctx: &egui::Context, active: bool, delta: PageVec) -> PageVec {
    if !active {
        return delta;
    }
    announce(ctx, Lock::Axis(dominant(delta)));
    axis(delta)
}

/// **A constrained absolute move**: where the thing goes, announced.
#[must_use]
pub fn reposition(ctx: &egui::Context, active: bool, from: PagePt, at: PagePt) -> PagePt {
    if !active {
        return at;
    }
    announce(ctx, Lock::Axis(dominant(at - from)));
    toward(from, at)
}

/// **A constrained direction**: where the next point of a drawn segment goes,
/// announced. `from` is the previous point — the arrow's tail, the run's last
/// vertex, the measure tool's previous pick.
#[must_use]
pub fn direction(ctx: &egui::Context, active: bool, from: PagePt, at: PagePt) -> PagePt {
    if !active {
        return at;
    }
    announce(ctx, Lock::Direction);
    along_step(from, at)
}

/// **Whether a resize keeps the proportions**: announced here, applied inside
/// the drag.
///
/// A corner keeps them unless Shift is held, which stretches freely; an edge
/// stretches its own axis unless Shift is held, which keeps them. The corner
/// default is the operator's (O469): a corner drag that distorts by default
/// spoils pictures. Only the Shift case is announced, because the caption names
/// the key.
#[must_use]
pub fn resize(ctx: &egui::Context, corner: bool, shift: bool) -> bool {
    match (corner, shift) {
        (true, true) => announce(ctx, Lock::Free),
        (false, true) => announce(ctx, Lock::Aspect),
        _ => {}
    }
    corner != shift
}

// ===========================================================================
// The announcement
// ===========================================================================

/// The `egui::Memory` slot the announcement travels in.
fn slot() -> egui::Id {
    egui::Id::new("pdfcer.canvas.constraint") // ui-text-exempt: memory key, never displayed.
}

/// **Record that a constraint is active this frame**, for the status row to
/// read on the next one.
pub fn announce(ctx: &egui::Context, lock: Lock) {
    let frame = ctx.cumulative_pass_nr();
    // Traced ONCE per lock change, not once per frame.
    //
    // A drag runs at 60 Hz and the announcement is re-made every frame of it.
    // Tracing unconditionally would put sixty identical lines a second on the
    // channel and bury every other event — the same reason `canvas::moving::drag`
    // traces its refusal only on release.
    //
    // The previous value is already in memory, so "has it changed" costs the
    // read this function was going to do anyway. What survives on the channel
    // is one line per *transition*: the frame Shift went down, and the frame
    // the locked axis flipped — which are exactly the two events a driven check
    // asks about.
    let previous: Option<(u64, Lock)> = ctx.data(|d| d.get_temp(slot()));
    let changed = match previous {
        // A stamp older than the previous frame means the last constraint has
        // already retired, so this is a new one even if it locks the same way.
        Some((then, was)) => was != lock || frame.saturating_sub(then) > 1,
        None => true,
    };
    if changed {
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("constrain lock={lock:?}")
        });
    }
    ctx.data_mut(|d| d.insert_temp(slot(), (frame, lock)));
}

/// **The sentence for a constraint that is live right now**, or `None`.
#[must_use]
pub fn caption(ctx: &egui::Context) -> Option<&'static str> {
    let (frame, lock): (u64, Lock) = ctx.data(|d| d.get_temp(slot()))?;
    let now = ctx.cumulative_pass_nr();
    if now.saturating_sub(frame) > 1 {
        return None;
    }
    Some(crate::text::constrain::caption(lock))
}
