# kinetic — one finger's scroll

The pure model behind `pages`: no egui context, no clock of its own. The caller
feeds finger deltas in points and frame times in seconds and moves the content
by what it is handed.

## Constants

From AOSP `ViewConfiguration` and `OverScroller`, in dp (egui points on a phone
are dp):

| Constant | Value | Source |
|---|---|---|
| `TOUCH_SLOP` | 8 pt | `ViewConfiguration.getScaledTouchSlop` at mdpi |
| `MIN_FLING` / `MAX_FLING` | 50 / 8000 pt/s | `getScaledMinimumFlingVelocity` / `Maximum` |
| `DECELERATION_RATE` | ln 0.78 / ln 0.9 | `OverScroller` |
| `INFLEXION` | 0.35 | `OverScroller` |
| `FRICTION_DP` | 0.015 · g · 39.37 · 160 · 0.84 | scroll friction times the physical coefficient at 160 dpi |

`spline(speed)` gives `OverScroller`'s fling duration and distance for a
launch speed.

## Glide factor

`glide::Glide` (percent, 50 to 400, step 10, default 100) is the operator's `flick_glide_percent`. `Kinetic::release` multiplies the fling's distance and duration by its factor; the launch speed is unchanged.

## The curve

Position follows a cubic ease-out over the spline's duration:
`reach = 1 - (1 - t/duration)^3`. Its launch speed is `3 · distance /
duration`, which matches the release speed within 5 % across the velocity
range; that is the curve `OverScroller`'s spline table approximates.

The step is a closed form in elapsed time, so the fling is frame-rate
independent: a slow frame moves the content further, it never slows the
fling, and the total distance is the same at any frame rate (unit-tested at
120 Hz against 4 Hz).

## Gesture rules

- `press` stops a fling and starts a gesture.
- `drag` withholds motion until the travel passes the slop, then locks to an
  axis that dominates 2:1 (else `Free`) and returns the withheld travel,
  projected, so nothing is lost.
- `release` launches from the last 100 ms of motion, counted from the press
  and including the slop travel, so a flick seen in one slow frame flings. It
  launches nothing inside the slop, when the finger rested 40 ms before
  lifting, or when a second finger joined (`pinch`).
- `begin_frame` cancels a fling whose step was skipped for a frame.
- `halt_axis` stops one axis for good at the content's edge.
- `confine(current, proposed, lo, hi)` clamps to `lo..=hi`, returns `lo` when
  the range is empty (centred), and lets an offset already outside the range
  move only back toward it.
