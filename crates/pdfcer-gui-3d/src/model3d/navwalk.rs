//! Walking's input: the drone sticks and their buttons, the keys that stand
//! in for them (bound in [`super::bindings`]), the mouse
//! ([`super::navmouse`]), a pinch or Ctrl with the wheel to zoom, the wheel
//! to step (seen from behind, to pull the camera in and out), the gimbal's
//! taps, and a double tap that goes to the surface tapped.
//!
//! The drone sticks are offered, while the controls are shown, on a touch
//! screen and whenever the viewer fills the screen.

use egui::{Pos2, Rect, Response, Ui, Vec2};
use pdfcer_3d_nav::{Intent, shaped};

use super::ModelView;
use super::bindings::Act;
use super::drone::{self, CAMERA, Drone, LEFT, RIGHT};
use super::gimbal::{Gimbal, ZONES as GIMBAL_ZONES};
use super::stick::Bases;

/// Eye heights a wheel notch's 50 points steps.
const WHEEL_STEP: f64 = 0.5;
/// Radians a fully tilted left stick turns the body per second.
const STICK_TURN: f64 = 1.6;
/// Radians a fully tilted camera stick turns the camera per second: left
/// and right, up and down.
const CAMERA_TURN: (f64, f64) = (1.6, 1.0);

impl ModelView {
    /// Move the walker from this frame's input on the picture.
    pub(super) fn walk_input(&mut self, ui: &Ui, response: &Response) {
        let rect = response.rect;
        let gimbal = self.gimbal(rect);
        let offered =
            self.nav.prefs.controls && (self.nav.sticks.touch() || self.filling_screen(ui.ctx()));
        let drone = offered.then(|| Drone::layout(rect));
        // The gimbal's areas first, a fixed count of them, so an area's index
        // means the same thing when the finger lifts as when it landed: the
        // first touch is what offers the drone and adds its buttons.
        let mut zones: Vec<Rect> = gimbal
            .as_ref()
            .map_or_else(|| vec![Rect::NOTHING; GIMBAL_ZONES], Gimbal::zones);
        let buttons_from = zones.len();
        if let Some(d) = &drone {
            zones.extend(d.buttons);
        }
        let (centres, radii) = (drone.map(|d| d.centres), drone.map(|d| d.radii));
        let bases = Bases {
            centres: centres.as_ref().map_or(&[], |c| c.as_slice()),
            radii: radii.as_ref().map_or(&[], |r| r.as_slice()),
        };
        let hud = std::mem::take(&mut self.nav.hud);
        let reading = self.nav.sticks.read(ui, rect, bases, &zones, &hud);
        self.nav.hud = hud;
        let (keyed, keys, wheel) = self.walk_keys(ui, response);
        let tilts = self.tilts(&reading.sticks, keys);
        self.nav.drone = drone.map(|d| (d, tilts));

        let before = self.nav.walk;
        let bind = self.nav.prefs.bind;
        let (both, turned) = self.walk_mouse(ui, response, reading.look, drone.is_some());
        // Mode 2: left is throttle and yaw, right is pitch and roll, unless
        // the sides are swapped.
        let (turn, strafe) = bind.turn_strafe(tilts[LEFT].x, tilts[RIGHT].x);
        let intent = Intent {
            forward: if both { 1.0 } else { shaped(tilts[RIGHT].y) },
            right: shaped(strafe),
            rise: shaped(tilts[LEFT].y),
            run: ui.input(|i| bind.run.held(i.modifiers)),
        };
        let dt = f64::from(ui.input(|i| i.stable_dt.min(0.1)));
        let pinch = if self.nav.sticks.touch() {
            reading.pinch
        } else {
            ui.input(egui::InputState::zoom_delta)
        };
        self.stick_turn(turn, tilts[CAMERA], pinch, dt);
        for &z in &reading.tapped_zones {
            match (z >= buttons_from, &gimbal) {
                (true, _) => self.drone_button(ui.ctx(), z - buttons_from),
                (false, Some(g)) => self.gimbal_tap(g, z),
                (false, None) => {}
            }
        }
        self.walk_taps(ui, rect, &reading.taps);
        let step = if self.nav.prefs.behind {
            self.pull_camera(wheel);
            0.0
        } else {
            wheel
        };
        self.walk_step(intent, dt, step);
        self.update_arm();
        self.update_figure(ui);
        let busy =
            self.nav.sticks.active() || keyed || both || turned || wheel != 0.0 || pinch != 1.0;
        self.nav.moving = self.nav.walk != before && busy;
        self.walk_trace(busy);
        if busy || self.nav.walk.is_some_and(|w| w.falling()) {
            ui.ctx().request_repaint();
        }
    }

    /// The body's turn stick, the camera stick and a pinch, over `dt` seconds.
    fn stick_turn(&mut self, turn: f32, camera: Vec2, pinch: f32, dt: f64) {
        let lens = self.lens;
        if let Some(walk) = &mut self.nav.walk {
            walk.turn(-shaped(turn) * STICK_TURN * dt, 0.0);
            walk.look(
                -shaped(camera.x) * CAMERA_TURN.0 * dt,
                -shaped(camera.y) * CAMERA_TURN.1 * dt,
            );
            if pinch != 1.0 {
                walk.zoom_by(f64::from(pinch), &lens);
            }
        }
    }

    /// Each stick's tilt from its finger and its keys, clamped to the base.
    /// Solid, the left stick only turns: its knob keeps to the level so the
    /// stick shows that up and down is off.
    fn tilts(&self, held: &[Vec2], keys: [Vec2; 3]) -> [Vec2; 3] {
        let solid = self.nav.prefs.rules().solid;
        std::array::from_fn(|i| {
            let finger = held.get(i).copied().unwrap_or_default();
            let tilt = (finger + keys[i]).clamp(Vec2::splat(-1.0), Vec2::splat(1.0));
            if solid && i == LEFT {
                Vec2::new(tilt.x, 0.0)
            } else {
                tilt
            }
        })
    }

    /// The walking keys as stick tilts, while the keyboard is the viewer's
    /// (its own window, full screen, or the pointer over the picture) and no
    /// text box has it: whether any was held, the three tilts, and the wheel.
    /// The centring actions tap the drone's two centring buttons.
    fn walk_keys(&mut self, ui: &Ui, response: &Response) -> (bool, [Vec2; 3], f64) {
        let wheel = if response.hovered() {
            f64::from(ui.input(|i| i.smooth_scroll_delta.y))
        } else {
            0.0
        };
        let ours = response.hovered() || self.nav.immersive || self.native;
        let waiting = self.nav.capturing.is_some();
        if !ours || waiting || crate::model3d::composing(ui.ctx()) {
            return (false, [Vec2::ZERO; 3], wheel);
        }
        let bind = &self.nav.prefs.bind;
        let (tilts, centre) = ui.input(|i| {
            let pressed = |act: Act| bind.fired(act, |k| i.key_pressed(k));
            (
                bind.tilts(|k| i.key_down(k)),
                [pressed(Act::CentreYaw), pressed(Act::CentrePitch)],
            )
        });
        if centre[0] {
            self.drone_button(ui.ctx(), drone::CENTRE_YAW);
        }
        if centre[1] {
            self.drone_button(ui.ctx(), drone::CENTRE_PITCH);
        }
        let held = tilts.iter().any(|t| *t != Vec2::ZERO);
        (held || centre.contains(&true), tilts, wheel)
    }

    /// Step the walker, timing what it meets.
    fn walk_step(&mut self, intent: Intent, dt: f64, wheel: f64) {
        let Some(mut walk) = self.nav.walk else {
            return;
        };
        walk.height = self.eye_height();
        let rules = self.nav.prefs.rules();
        let started = std::time::Instant::now();
        let mut world = |ray: &pdfcer_3d::Ray| self.hit(ray);
        if wheel != 0.0 {
            walk.travel(
                [wheel / 50.0 * WHEEL_STEP * walk.body(), 0.0],
                rules,
                &mut world,
            );
        }
        walk.step(intent, dt, rules, &mut world);
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        self.nav.walk = Some(walk);
        if rules.solid && !intent.idle() {
            self.nav.walked.1 = self.nav.walked.1.max(ms);
        }
    }

    /// A drone button tapped: centre the camera left and right, or up and
    /// down, or switch stair climbing.
    fn drone_button(&mut self, ctx: &egui::Context, button: usize) {
        match (button, &mut self.nav.walk) {
            (drone::CENTRE_YAW, Some(walk)) => walk.centre_look(),
            (drone::CENTRE_PITCH, Some(walk)) => walk.level(),
            (drone::STAIRS, _) => self.toggle_stairs(ctx),
            _ => {}
        }
        let (look_yaw, pitch) = self.nav.walk.map_or((0.0, 0.0), |w| (w.look_yaw, w.pitch));
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!("model-drone-button n={button} look-yaw={look_yaw:.3} pitch={pitch:.3}")
        });
    }

    /// A double tap on the picture goes to the surface under it; a single one
    /// shows or hides the controls.
    fn walk_taps(&mut self, ui: &Ui, rect: Rect, taps: &[Pos2]) {
        let now = ui.input(|i| i.time);
        for &at in taps {
            if !self.tap_picture(now, at) {
                continue;
            }
            let Some(hit) = self.hit_at(rect, at) else {
                continue;
            };
            if let Some(walk) = &mut self.nav.walk {
                walk.go_to(&hit, walk.eye);
                let eye = walk.eye;
                pdfcer_gui_base::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    format!(
                        "model-walk-went eye={:.4},{:.4},{:.4}",
                        eye[0], eye[1], eye[2]
                    )
                });
            }
        }
    }

    /// Count this walk's frames while it moves, and trace it when it stops:
    /// where it ended and its slowest collision.
    fn walk_trace(&mut self, busy: bool) {
        if busy {
            self.nav.walked.0 += 1;
            return;
        }
        let (frames, slowest) = std::mem::take(&mut self.nav.walked);
        let Some(walk) = self.nav.walk.filter(|_| frames > 0) else {
            return;
        };
        self.nav.slow = (slowest > super::nav::SLOW_MS).then_some(slowest);
        let e = walk.eye;
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed
            format!(
                "model-walk-moved eye={:.4},{:.4},{:.4} yaw={:.3} look-yaw={:.3} pitch={:.3} zoom={:.3} frames={frames} slowest-ms={slowest:.2}",
                e[0], e[1], e[2], walk.yaw, walk.look_yaw, walk.pitch, walk.zoom
            )
        });
    }
}
