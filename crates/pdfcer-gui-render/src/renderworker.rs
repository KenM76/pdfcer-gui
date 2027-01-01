//! Rasterization on a background thread.
//!
//! One job: keep a slow page from freezing the application. This module
//! owns the worker thread, the channel, the cancellation token and the
//! generation counter; `pdfcer_gui_render::raster` owns the texture upload
//! on the far side of that seam.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-render/renderworker.md`.

use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use pdfcer_render::cancel::RenderCancel;

/// How long [`RenderWorker::spawn`] will wait, on the UI thread, for a
/// render it just started.
const IN_FRAME_BUDGET: Duration = Duration::from_millis(12);

/// What the raster holds, for the render trace lines; `-1` when there is none.
///
/// `ink` is [`ink::sampled_tone_count`], `1` for a page nothing was drawn on.
/// `notdef` counts glyphs drawn as `.notdef`, the squares an operator sees when
/// a run's codes name no glyph.
fn contents_of(outcome: &Outcome) -> String {
    let Outcome::Done(pixels) = outcome else {
        return "ink=-1 notdef=-1".to_owned(); // ui-text-exempt: diagnostic trace
    };
    let ink = ink::sampled_tone_count(&pixels.pixmap);
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    format!("ink={ink} notdef={}", pixels.diagnostics.glyphs_notdef)
}

/// A received outcome on the UI thread: final, or a page packed for the card
/// that is now uploaded and is stepped once a frame by [`RenderWorker::poll`].
/// A failed upload retires the card and lands as `Cancelled`, so the canvas
/// asks again and the processor draws.
enum Landed {
    Final(Outcome),
    Drawing(Box<crate::rendercard::CardJob>),
}

fn land(outcome: Outcome) -> Landed {
    match outcome {
        Outcome::Scene(packed) => crate::rendercard::begin(*packed)
            .map_or(Landed::Final(Outcome::Cancelled), |job| {
                Landed::Drawing(Box::new(job))
            }),
        other => Landed::Final(other),
    }
}

mod background;
mod draw;
mod ink;
mod key;
mod outcome;
mod request;

pub use background::BackgroundResult;
pub use outcome::{RefusalKind, RefusalReason, RenderOutcome, RenderRefusal, RenderedPixels};
pub use request::RenderRequest;

use draw::render_on_worker;
use outcome::Outcome;

pub use key::{RenderKey, look_bits};

/// A render currently running on a worker thread.
struct InFlight {
    rx: Receiver<Outcome>,
    cancel: RenderCancel,
    handle: Option<JoinHandle<()>>,
    key: RenderKey,
    generation: u64,
    started: Instant,
    /// The page on the card, once the worker's scene has been uploaded.
    card: Option<Box<crate::rendercard::CardJob>>,
}

/// Owns at most one in-flight rasterization.
#[derive(Default)]
pub struct RenderWorker {
    in_flight: Option<InFlight>,
    next_generation: u64,
    /// The page-preview slot; see [`background`].
    background: background::BackgroundSlot,
    next_background: std::cell::Cell<u64>,
}

impl std::fmt::Debug for RenderWorker {
    // Hand-written: `Receiver` and `JoinHandle` are not `Debug`, and the
    // useful state is whether something is running and which request it
    // belongs to — not the channel internals.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RenderWorker")
            .field(
                "in_flight_generation",
                &self.in_flight.as_ref().map(|f| f.generation),
            )
            .field("next_generation", &self.next_generation)
            .finish()
    }
}

impl RenderWorker {
    /// Start rendering `request`, abandoning whatever was running.
    pub fn spawn(&mut self, request: RenderRequest) -> Option<RenderOutcome> {
        let key = RenderKey::of(&request);

        // Already rendering exactly this? Leave it alone. See `RenderKey`
        // — without this the per-frame staleness check would cancel and
        // restart the same render forever, and any page slower than one
        // frame would never appear at all.
        if self.in_flight.as_ref().is_some_and(|f| f.key == key) {
            return None;
        }

        self.cancel_in_flight();

        self.next_generation = self.next_generation.wrapping_add(1);
        let generation = self.next_generation;
        let cancel = RenderCancel::new();

        // Capacity 1: the worker sends exactly one message and exits.
        // A bounded channel makes that a compile-time-ish guarantee
        // rather than an unbounded buffer nobody drains.
        let (tx, rx): (SyncSender<Outcome>, Receiver<Outcome>) = sync_channel(1);
        let worker_cancel = cancel.clone();

        // Traced BEFORE the move, because `request` is consumed by the
        // closure. Every generation that starts gets a line, which is what
        // makes the "six rapid zoom steps start six generations and complete
        // one" observation checkable from outside the process rather than
        // being a claim about code that has to be believed.
        //
        // The page and scale ride along because they are the whole
        // `RenderKey`: a trace that says a render started without saying
        // what OF cannot distinguish a legitimate new request from the
        // restart-the-same-render livelock the key exists to prevent.
        let (traced_page, traced_scale) = (request.page_index, request.raster_scale);
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        pdfcer_gui_foundation::diag::trace(|| {
            format!("render-spawn gen={generation} page={traced_page} scale={traced_scale}")
        });

        let handle = std::thread::spawn(move || {
            let outcome = render_on_worker(&request, &worker_cancel);
            // A send failure means the shell dropped the receiver — the
            // document was closed, or a later render superseded this
            // one and the slot was replaced. Both are ordinary; there is
            // nobody left to tell.
            let _ = tx.send(outcome);
        });

        self.wait_in_frame(InFlight {
            rx,
            cancel,
            handle: Some(handle),
            key,
            generation,
            started: Instant::now(),
            card: None,
        })
    }

    /// The bounded in-frame wait on a render just started; see
    /// [`IN_FRAME_BUDGET`]. The flight is stored when it outlives the budget
    /// or its page goes to the card.
    fn wait_in_frame(&mut self, mut flight: InFlight) -> Option<RenderOutcome> {
        let (generation, started) = (flight.generation, flight.started);
        match flight.rx.recv_timeout(IN_FRAME_BUDGET) {
            Ok(outcome) => {
                // Finished inside the budget: join immediately so no
                // thread outlives the call, and return inline.
                if let Some(handle) = flight.handle.take() {
                    let _ = handle.join();
                }
                let outcome = match land(outcome) {
                    Landed::Final(outcome) => outcome,
                    Landed::Drawing(job) => {
                        flight.card = Some(job);
                        self.in_flight = Some(flight);
                        return None;
                    }
                };
                let elapsed_ms = started.elapsed().as_millis();
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                pdfcer_gui_foundation::diag::trace(|| {
                    format!(
                        "render-inline gen={generation} ms={elapsed_ms} async=0 {}",
                        contents_of(&outcome)
                    )
                });
                Self::outcome_to_result(outcome)
            }
            Err(RecvTimeoutError::Timeout) => {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                pdfcer_gui_foundation::diag::trace(|| {
                    format!(
                        "render-async-started gen={generation} budget_ms={}",
                        IN_FRAME_BUDGET.as_millis()
                    )
                });
                self.in_flight = Some(flight);
                None
            }
            Err(RecvTimeoutError::Disconnected) => {
                // The worker panicked without sending. Surface it as a
                // render failure rather than hanging forever waiting for
                // a message that will never arrive.
                if let Some(handle) = flight.handle.take() {
                    let _ = handle.join();
                }
                Some(Err(RenderRefusal::other(RefusalReason::WorkerStopped)))
            }
        }
    }

    /// Collect a finished render, if one is ready. Never blocks.
    ///
    /// Returns `None` both when nothing is running and when the render
    /// is still going — the shell's action is the same either way.
    pub fn poll(&mut self) -> Option<RenderOutcome> {
        let flight = self.in_flight.as_mut()?;
        if let Some(job) = flight.card.as_mut() {
            let outcome = match crate::rendercard::step(job) {
                crate::rendercard::Drawn::Pending => return None,
                crate::rendercard::Drawn::Done(pixels) => Outcome::Done(pixels),
                crate::rendercard::Drawn::Failed => Outcome::Cancelled,
            };
            return self.finish_flight(outcome);
        }
        match flight.rx.try_recv() {
            Ok(outcome) => match land(outcome) {
                Landed::Final(outcome) => self.finish_flight(outcome),
                Landed::Drawing(job) => {
                    if let Some(handle) = flight.handle.take() {
                        let _ = handle.join();
                    }
                    flight.card = Some(job);
                    None
                }
            },
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                let mut flight = self.in_flight.take()?;
                if let Some(handle) = flight.handle.take() {
                    let _ = handle.join();
                }
                Some(Err(RenderRefusal::other(RefusalReason::WorkerStopped)))
            }
        }
    }

    /// End the flight with `outcome` and trace it.
    fn finish_flight(&mut self, outcome: Outcome) -> Option<RenderOutcome> {
        let mut flight = self.in_flight.take()?;
        if let Some(handle) = flight.handle.take() {
            let _ = handle.join();
        }
        let elapsed_ms = flight.started.elapsed().as_millis();
        let generation = flight.generation;
        let kind = match &outcome {
            Outcome::Done(_) => "done",
            Outcome::Cancelled => "cancelled",
            Outcome::Failed(_) | Outcome::Scene(_) => "failed",
        };
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        pdfcer_gui_foundation::diag::trace(|| {
            format!(
                "render-async-done gen={generation} ms={elapsed_ms} outcome={kind} {}",
                contents_of(&outcome)
            )
        });
        Self::outcome_to_result(outcome)
    }

    /// How long the current render has been outstanding, if any.
    #[allow(
        dead_code,
        reason = "the stale-canvas disclosure is a status-bar sentence and lands at stage S2; kept with the clock it reads, because the threshold is the shell's decision and the measurement is this module's" // ui-text-exempt: clippy lint justification, never displayed
    )]
    pub fn in_flight_since(&self) -> Option<Duration> {
        self.in_flight.as_ref().map(|f| f.started.elapsed())
    }

    /// Whether a render is currently running.
    pub fn is_rendering(&self) -> bool {
        self.in_flight.is_some()
    }

    /// **What the worker is rendering right now**, if anything.
    #[must_use]
    pub fn rendering_key(&self) -> Option<RenderKey> {
        self.in_flight.as_ref().map(|f| f.key)
    }

    /// Stop any in-flight render and wait for the thread to exit.
    #[allow(
        dead_code,
        reason = "the mutation choke point; S0 has no mutations, and the first stage that does (S4) must route through this rather than re-derive it" // ui-text-exempt: clippy lint justification, never displayed
    )]
    pub fn cancel_and_wait(&mut self) {
        self.cancel_in_flight();
        self.background.cancel();
    }

    /// Cancel, drain and join. Idempotent.
    fn cancel_in_flight(&mut self) {
        let Some(mut flight) = self.in_flight.take() else {
            return;
        };
        flight.cancel.cancel();
        if let Some(handle) = flight.handle.take() {
            // Join rather than detach: the whole point is that the
            // session's other reference is gone when this returns. A
            // detached thread might still be holding it.
            let started = Instant::now();
            let _ = handle.join();
            let ms = started.elapsed().as_millis();
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            pdfcer_gui_foundation::diag::trace(|| format!("render-cancel-join ms={ms}"));
        }
    }

    fn outcome_to_result(outcome: Outcome) -> Option<RenderOutcome> {
        match outcome {
            Outcome::Done(pixels) => Some(Ok(*pixels)),
            Outcome::Failed(refusal) => Some(Err(refusal)),
            // A cancelled render has no result and is not a failure.
            // The shell keeps whatever it was already showing.
            Outcome::Cancelled | Outcome::Scene(_) => None,
        }
    }
}

impl Drop for RenderWorker {
    /// Closing a document must not leave a 58-second render running
    /// against a session nobody can see.
    fn drop(&mut self) {
        self.cancel_in_flight();
        self.background.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_render::font::StrokeDisplay;

    /// A `RenderKey` for the default render of a page at a scale:
    /// annotations on (what a reader shows), no layer override.
    ///
    /// The two-argument shorthand the geometry cases use, so a test about
    /// page and scale is not obscured by two constants it does not vary.
    fn key(page_index: usize, scale: f32) -> RenderKey {
        RenderKey::new(page_index, scale, true, 0, StrokeDisplay::Actual)
    }

    /// Two renders of the same thing must compare EQUAL.
    #[test]
    fn the_same_request_twice_is_recognised_as_the_same_render() {
        assert_eq!(key(3, 2.0), key(3, 2.0));
    }

    /// Every staleness key must be part of the comparison.
    #[test]
    fn changing_any_single_render_input_makes_a_different_key() {
        let base = RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Actual);
        assert_ne!(
            base,
            RenderKey::new(4, 2.0, true, 7, StrokeDisplay::Actual),
            "page index must be compared"
        );
        assert_ne!(
            base,
            RenderKey::new(3, 2.5, true, 7, StrokeDisplay::Actual),
            "raster scale must be compared"
        );
        assert_ne!(
            base,
            RenderKey::new(3, 2.0, false, 7, StrokeDisplay::Actual),
            "annotation visibility must be compared, or View ▸ Display's \
             `view.show_annotations` toggles a bool and redraws nothing"
        );
        assert_ne!(
            base,
            RenderKey::new(3, 2.0, true, 8, StrokeDisplay::Actual),
            "the layer-override generation must be compared, or the Layers \
             panel's visibility control ticks and redraws nothing — which is \
             the exact defect that kept the checkbox out of the build"
        );
    }

    /// **TWO REGIONS OF ONE PAGE ARE DIFFERENT KEYS** — O24.
    #[test]
    fn a_region_is_part_of_the_key() {
        use pdfcer_model::page_tree::Rect;
        let whole = RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Actual);
        let left = whole.with_region(Some(Rect::from_corners(0.0, 0.0, 100.0, 100.0)));
        let right = whole.with_region(Some(Rect::from_corners(100.0, 0.0, 200.0, 100.0)));

        assert_ne!(whole, left, "a region raster is not the whole-page raster");
        assert_ne!(
            left, right,
            "two different regions are two different rasters"
        );
        assert_eq!(
            left,
            whole.with_region(Some(Rect::from_corners(0.0, 0.0, 100.0, 100.0))),
            "the same region must be the same key, or nothing ever caches"
        );
        assert_eq!(
            whole,
            left.with_region(None),
            "clearing the region returns the whole-page key"
        );
    }

    /// **Every field is in exactly one of the two staleness categories.**
    #[test]
    fn every_render_input_is_either_discrete_or_the_scale() {
        let base = RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Actual);
        let moved = |k: RenderKey| {
            k.discrete_inputs() != base.discrete_inputs() || k.scale_bits() != base.scale_bits()
        };
        assert!(
            moved(RenderKey::new(4, 2.0, true, 7, StrokeDisplay::Actual)),
            "page index"
        );
        assert!(
            moved(RenderKey::new(3, 2.5, true, 7, StrokeDisplay::Actual)),
            "raster scale"
        );
        assert!(
            moved(RenderKey::new(3, 2.0, false, 7, StrokeDisplay::Actual)),
            "annotations"
        );
        assert!(
            moved(RenderKey::new(3, 2.0, true, 8, StrokeDisplay::Actual)),
            "layers generation"
        );
        assert!(
            moved(RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Hairline)),
            "stroke display"
        );
    }

    /// Skipping tiny details is a discrete key input, like line weights.
    #[test]
    fn the_render_key_moves_when_tiny_details_are_skipped() {
        let all = RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Actual);
        let skipped = all.with_tiny_details_skipped(true);
        assert_ne!(all, skipped);
        assert_ne!(all.discrete_inputs(), skipped.discrete_inputs());
        assert_eq!(all.scale_bits(), skipped.scale_bits());
    }

    /// **Turning line weights off makes every cached raster stale** —
    /// `OPERATOR_REQUESTS.md` **O137**, and the assertion without which the
    /// whole feature can ship inert.
    #[test]
    fn the_render_key_moves_when_line_weights_are_turned_off() {
        let shown = RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Actual);
        let hairline = RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Hairline);

        assert_ne!(
            shown, hairline,
            "a raster drawn with real widths would be served for a hairline view, so the \
             toggle would look exactly as inert as the dead button it replaces"
        );
        assert_ne!(
            shown.discrete_inputs(),
            hairline.discrete_inputs(),
            "the stroke display is not a DISCRETE input, so the toggle would wait out the \
             zoom debounce before doing anything"
        );
        assert_eq!(
            shown.scale_bits(),
            hairline.scale_bits(),
            "turning line weights off is not a zoom"
        );
        assert_eq!(
            shown,
            RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Actual),
            "two keys agreeing about everything must still be equal — otherwise the assertion \
             above is satisfied by a key that is never equal to anything"
        );
        // The region builder must carry it too, because the region tier is
        // exactly where a dense CAD sheet is read at 200-400 % — which is the
        // zoom this feature exists for.
        let region = pdfcer_model::page_tree::Rect {
            llx: 0.0,
            lly: 0.0,
            urx: 100.0,
            ury: 100.0,
        };
        assert_ne!(
            shown.with_region(Some(region)),
            hairline.with_region(Some(region)),
            "the region tier lost the stroke display, so the toggle would be inert at exactly \
             the zooms the operator asked for it"
        );
    }

    /// **The scale is the ONLY debounced input.**
    #[test]
    fn only_the_raster_scale_is_debounced() {
        let base = RenderKey::new(3, 2.0, true, 7, StrokeDisplay::Actual);
        // A scale change moves the scale category and NOT the discrete one.
        let rescaled = RenderKey::new(3, 2.5, true, 7, StrokeDisplay::Actual);
        assert_ne!(rescaled.scale_bits(), base.scale_bits());
        assert_eq!(rescaled.discrete_inputs(), base.discrete_inputs());
        // …and each discrete change moves the discrete category and NOT the
        // scale.
        for changed in [
            RenderKey::new(4, 2.0, true, 7, StrokeDisplay::Actual),
            RenderKey::new(3, 2.0, false, 7, StrokeDisplay::Actual),
            RenderKey::new(3, 2.0, true, 8, StrokeDisplay::Actual),
        ] {
            assert_eq!(changed.scale_bits(), base.scale_bits());
            assert_ne!(changed.discrete_inputs(), base.discrete_inputs());
        }
    }

    /// A scale difference far below any perceptible threshold is still a
    /// different render.
    #[test]
    fn a_one_bit_scale_difference_is_a_different_render() {
        let a = key(0, 1.0);
        let b = key(0, f32::from_bits(1.0f32.to_bits() + 1));
        assert_ne!(a, b);
    }

    /// A fresh worker is idle, and reports no in-flight age.
    #[test]
    fn an_idle_worker_reports_nothing_in_flight() {
        let worker = RenderWorker::default();
        assert!(!worker.is_rendering());
        assert!(worker.in_flight_since().is_none());
    }

    /// Dropping the worker must not leave a thread running.
    #[test]
    fn cancelling_an_idle_worker_is_a_harmless_no_op() {
        let mut worker = RenderWorker::default();
        worker.cancel_and_wait();
        worker.cancel_and_wait();
        assert!(!worker.is_rendering());
    }
}

#[cfg(test)]
mod region_accessor_tests {
    use super::RenderKey;
    use pdfcer_model::page_tree::Rect;
    use pdfcer_render::font::StrokeDisplay;

    fn key() -> RenderKey {
        RenderKey::new(0, 1.5, true, 0, StrokeDisplay::Actual)
    }

    /// A whole-page raster has no region, and must say so rather than
    /// inventing one — the caller switches on exactly this to choose between
    /// filling the page's rect and placing a sub-rectangle.
    #[test]
    fn a_whole_page_key_reports_no_region() {
        assert_eq!(key().region(), None);
        assert_eq!(key().with_region(None).region(), None);
    }

    /// The round-trip must be EXACT, not close.
    #[test]
    fn the_region_round_trips_bit_exactly() {
        let awkward = Rect {
            llx: 0.1 + 0.2,
            lly: -1.0 / 3.0,
            urx: 1e12 + 0.5,
            ury: f64::MIN_POSITIVE,
        };
        let back = key().with_region(Some(awkward)).region().expect("a region");
        assert_eq!(back.llx.to_bits(), awkward.llx.to_bits());
        assert_eq!(back.lly.to_bits(), awkward.lly.to_bits());
        assert_eq!(back.urx.to_bits(), awkward.urx.to_bits());
        assert_eq!(back.ury.to_bits(), awkward.ury.to_bits());
    }

    /// Two keys that differ only by region are different keys, and each
    /// reports its own.
    #[test]
    fn neighbouring_regions_stay_distinguishable() {
        let a = Rect {
            llx: 0.0,
            lly: 0.0,
            urx: 100.0,
            ury: 100.0,
        };
        let b = Rect {
            llx: 50.0,
            lly: 0.0,
            urx: 150.0,
            ury: 100.0,
        };
        let ka = key().with_region(Some(a));
        let kb = key().with_region(Some(b));
        assert_ne!(ka, kb, "two regions of one page must not share a key");
        assert_eq!(ka.region().expect("a").llx, 0.0);
        assert_eq!(kb.region().expect("b").llx, 50.0);
    }
}
