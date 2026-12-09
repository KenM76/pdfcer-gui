//! Pressed strokes as egui events: what a harness sends to drive a drag or a
//! one-finger swipe through the same input path a real hand takes.

use egui::{Event, Pos2, TouchDeviceId, TouchId, TouchPhase};

/// The frames of a pressed stroke from `a` to `b`: a move to `a`, the press,
/// `steps` moving frames, the release. `press(pos, down)` builds the button
/// event. A `touch` stroke is one finger: the touch events egui-winit sends on
/// a phone beside the pointer events it synthesises from them, and the
/// pointer leaves when the finger lifts.
pub fn stroke(
    a: Pos2,
    b: Pos2,
    steps: usize,
    touch: bool,
    press: impl Fn(Pos2, bool) -> Event,
) -> Vec<Vec<Event>> {
    let finger = |phase, pos| Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(0),
        phase,
        pos,
        force: None,
    };
    let with = |phase, pos, mut frame: Vec<Event>| {
        if touch {
            frame.insert(0, finger(phase, pos));
        }
        frame
    };
    let mut out = vec![
        vec![Event::PointerMoved(a)],
        with(TouchPhase::Start, a, vec![press(a, true)]),
    ];
    for i in 1..=steps {
        #[allow(clippy::cast_precision_loss)]
        let p = a.lerp(b, i as f32 / steps as f32);
        out.push(with(TouchPhase::Move, p, vec![Event::PointerMoved(p)]));
    }
    let mut up = with(TouchPhase::End, b, vec![press(b, false)]);
    if touch {
        up.push(Event::PointerGone);
    }
    out.push(up);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn press(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn a_mouse_stroke_is_move_press_steps_release() {
        let out = stroke(pos2(0.0, 0.0), pos2(60.0, 0.0), 3, false, press);
        assert_eq!(out.len(), 6);
        assert_eq!(out[3], vec![Event::PointerMoved(pos2(40.0, 0.0))]);
        assert_eq!(out[5], vec![press(pos2(60.0, 0.0), false)]);
    }

    #[test]
    fn a_finger_stroke_carries_the_touch_and_leaves_on_lift() {
        let out = stroke(pos2(0.0, 0.0), pos2(0.0, 30.0), 2, true, press);
        let phases: Vec<_> = out
            .iter()
            .filter_map(|f| match f.first() {
                Some(Event::Touch { phase, .. }) => Some(*phase),
                _ => None,
            })
            .collect();
        assert_eq!(
            phases,
            [
                TouchPhase::Start,
                TouchPhase::Move,
                TouchPhase::Move,
                TouchPhase::End
            ]
        );
        assert_eq!(out.last().unwrap().last(), Some(&Event::PointerGone));
    }
}
