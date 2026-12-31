//! **A finger scrolls the pages as a phone reader does** (O481): touch slop,
//! axis lock and a fling from [`crate::kinetic`], with the view held to the
//! pages and centred on an axis they fit.
//!
//! Offsets are the canvas's scroll offset in points: the pages' near edge sits
//! at the view's edge at the pasteboard's width, and the canvas centres pages
//! narrower than the view inside that. Only a gesture that began with a touch
//! is held here, so a mouse pan keeps the pasteboard.

use egui::{Context, Id, Vec2};
use pdfcer_gui_foundation::pagespace::{PageVec, page_vec};

use crate::glide::Glide;
use crate::kinetic::{Kinetic, confine};

/// This frame's finger scroll over one document's pages.
pub struct Pages {
    ctx: Context,
    key: Id,
    lo: PageVec,
    hi: PageVec,
}

impl Pages {
    /// Once a frame, before the offset is decided: a finger down stops a
    /// fling, a second finger makes a pinch, the last finger up launches a
    /// fling, and a wheel or a mouse press stops one.
    ///
    /// `serial` names the document, so each keeps its own fling. `display` and
    /// `vp` are the pages' and the viewport's sizes; `pasteboard(viewport,
    /// overhang)` is the canvas's slack beyond the pages on one axis. `glide`
    /// is how long a fling runs.
    pub fn begin(
        ctx: &Context,
        glide: Glide,
        serial: u64,
        display: PageVec,
        vp: PageVec,
        overhang: PageVec,
        pasteboard: impl Fn(f64, f64) -> f64,
    ) -> Self {
        let lo = page_vec(pasteboard(vp.x, overhang.x), pasteboard(vp.y, overhang.y));
        let room = display - vp;
        let pages = Self {
            ctx: ctx.clone(),
            key: Id::new(("pdfcer.canvas.fling", serial)), // ui-text-exempt: memory key, never displayed
            lo,
            hi: lo + page_vec(room.x.max(0.0), room.y.max(0.0)),
        };
        let (t, touching, pinch, other) = ctx.input(|i| {
            let mouse = i.pointer.any_pressed() && !i.any_touches();
            let other = i.smooth_scroll_delta != Vec2::ZERO || mouse;
            (i.time, i.any_touches(), i.multi_touch().is_some(), other)
        });
        pages.edit(|k| {
            k.begin_frame(t);
            if touching && k.lock().is_none() {
                k.press();
            }
            if pinch {
                k.pinch();
            }
            if !touching && k.lock().is_some() {
                k.release(k.previous_frame(), glide.factor());
            }
            if other {
                k.stop();
            }
        });
        pages
    }

    fn edit<R>(&self, f: impl FnOnce(&mut Kinetic) -> R) -> R {
        self.ctx
            .data_mut(|d| f(d.get_temp_mut_or_default::<Kinetic>(self.key)))
    }

    fn confined(&self, last: PageVec, want: PageVec) -> PageVec {
        page_vec(
            confine(last.x, want.x, self.lo.x, self.hi.x),
            confine(last.y, want.y, self.lo.y, self.hi.y),
        )
    }

    /// Where a pan of `delta` moves the view from `last`: held to the pages
    /// and axis-locked for one finger, `otherwise` for a mouse or a pinch.
    #[must_use]
    pub fn pan(&self, last: PageVec, delta: Vec2, otherwise: PageVec) -> PageVec {
        let t = self.ctx.input(|i| i.time);
        match self.edit(|k| k.dragging().then(|| k.drag(t, delta))) {
            Some(moved) => self.confined(last, last - PageVec::from(moved)),
            None => otherwise,
        }
    }

    /// Where the fling moves the view from `last` this frame, or `None` at
    /// rest. An axis that reaches the pages' edge stops there for good.
    #[must_use]
    pub fn fling(&self, last: PageVec) -> Option<PageVec> {
        let t = self.ctx.input(|i| i.time);
        let to = self.edit(|k| {
            let want = last - PageVec::from(k.step(t)?);
            let got = self.confined(last, want);
            k.halt_axis(got.x != want.x, got.y != want.y);
            Some(got)
        })?;
        self.ctx.request_repaint();
        Some(to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Pos2, RawInput, TouchPhase, pos2, vec2};

    /// The pages: 400 wide in a 300 view, a strip 3000 tall in a 600 view,
    /// with 50 of pasteboard on each axis.
    fn begin(ctx: &Context) -> Pages {
        Pages::begin(
            ctx,
            Glide::default(),
            7,
            page_vec(400.0, 3000.0),
            page_vec(300.0, 600.0),
            page_vec(0.0, 0.0),
            |_, _| 50.0,
        )
    }

    /// Run one frame at `t` with `events`, scrolling `offset` as the canvas
    /// would: a finger pan by `pan`, else the fling.
    fn frame(ctx: &Context, t: f64, events: Vec<Event>, pan: Option<Vec2>, offset: &mut PageVec) {
        let input = RawInput {
            time: Some(t),
            events,
            ..RawInput::default()
        };
        let _ = ctx.run_ui(input, |ui| {
            let pages = begin(ui.ctx());
            *offset = match pan {
                Some(d) => pages.pan(*offset, d, *offset - PageVec::from(d)),
                None => pages.fling(*offset).unwrap_or(*offset),
            };
        });
    }

    fn finger(phase: TouchPhase, pos: Pos2) -> Event {
        Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(0),
            phase,
            pos,
            force: None,
        }
    }

    /// A one-finger swipe up the screen, then frames with no input.
    fn swipe_then_coast(offset: &mut PageVec, coast: usize) -> Vec<PageVec> {
        let ctx = Context::default();
        let mut t = 0.0;
        frame(
            &ctx,
            t,
            vec![finger(TouchPhase::Start, pos2(150.0, 500.0))],
            None,
            offset,
        );
        for i in 1..=8 {
            t += 1.0 / 60.0;
            let p = pos2(150.0 + 2.0, 500.0 - 30.0 * i as f32);
            frame(
                &ctx,
                t,
                vec![finger(TouchPhase::Move, p)],
                Some(vec2(0.25, -30.0)),
                offset,
            );
        }
        t += 1.0 / 60.0;
        frame(
            &ctx,
            t,
            vec![finger(TouchPhase::End, pos2(152.0, 260.0))],
            None,
            offset,
        );
        (0..coast)
            .map(|_| {
                t += 1.0 / 60.0;
                frame(&ctx, t, Vec::new(), None, offset);
                *offset
            })
            .collect()
    }

    #[test]
    fn a_swipe_coasts_on_after_the_finger_lifts_and_slows_to_rest() {
        let mut offset = page_vec(100.0, 100.0);
        let coast = swipe_then_coast(&mut offset, 120);
        let lifted = coast[0].y;
        assert!(
            coast[10].y > lifted + 50.0,
            "coasts on: {lifted} -> {}",
            coast[10].y
        );
        let early = coast[2].y - coast[1].y;
        let late = coast[30].y - coast[29].y;
        assert!(late < early, "slows: {early} then {late}");
        assert_eq!(coast[118], coast[119], "comes to rest");
    }

    #[test]
    fn a_vertical_swipe_never_moves_the_view_sideways() {
        let mut offset = page_vec(100.0, 100.0);
        let coast = swipe_then_coast(&mut offset, 60);
        assert!(coast.iter().all(|o| o.x == 100.0), "{coast:?}");
    }

    #[test]
    fn pages_that_fit_the_width_are_centred_under_a_finger() {
        let ctx = Context::default();
        let mut x = 0.0;
        let _ = ctx.run_ui(RawInput::default(), |ui| {
            let fits = Pages::begin(
                ui.ctx(),
                Glide::default(),
                1,
                page_vec(200.0, 3000.0),
                page_vec(300.0, 600.0),
                page_vec(0.0, 0.0),
                |_, _| 50.0,
            );
            x = fits
                .confined(page_vec(80.0, 100.0), page_vec(20.0, 100.0))
                .x;
        });
        assert_eq!(x, 50.0);
    }

    #[test]
    fn a_zoomed_page_pans_freely_but_stops_at_its_edges() {
        let ctx = Context::default();
        let _ = ctx.run_ui(RawInput::default(), |ui| {
            let pages = begin(ui.ctx());
            assert_eq!(
                pages.confined(page_vec(100.0, 100.0), page_vec(120.0, 130.0)),
                page_vec(120.0, 130.0)
            );
            assert_eq!(
                pages.confined(page_vec(100.0, 100.0), page_vec(500.0, -40.0)),
                page_vec(150.0, 50.0)
            );
        });
    }

    #[test]
    fn a_mouse_pan_is_left_to_the_caller() {
        let ctx = Context::default();
        let _ = ctx.run_ui(RawInput::default(), |ui| {
            let pages = begin(ui.ctx());
            let mouse = page_vec(-30.0, -30.0);
            assert_eq!(
                pages.pan(page_vec(0.0, 0.0), vec2(30.0, 30.0), mouse),
                mouse
            );
        });
    }
}
