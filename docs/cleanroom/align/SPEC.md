# Align & Distribute: clean-room specification

For implementers of two new crates: `pdfcer-align` (pure maths, no dependencies)
and `pdfcer-gui-align` (egui panel, depends on `pdfcer-align`). Work from this file only.

Limits: ≤ 800 lines per file, ≤ 80 lines per function. `cargo fmt` and
`clippy -D warnings` clean. No `unsafe`, no panics, no I/O, no globals in `pdfcer-align`.

---

## 1. Conventions (apply to every operation)

| Topic | Rule |
|---|---|
| Coordinates | `f64` points, **y grows downward**. "Top" is the smaller y. Positive angles turn **clockwise on screen**. |
| Box | `x0 ≤ x1`, `y0 ≤ y1`. `w = x1−x0`, `h = y1−y0`, centre `((x0+x1)/2, (y0+y1)/2)`. Zero width/height is legal. |
| Item order | The slice order is the **selection order**: index 0 first selected, last index most recent. |
| Result | Always a `Vec` with **one entry per input, same index**. A move is `(dx, dy)` to add. |
| Valid item | All four numbers finite, `abs ≤ 1e8`, and `x0 ≤ x1`, `y0 ≤ y1`. Points likewise. |
| Invalid item | Ignored: never a reference, never counted, gets the zero move. Valid items behave as if it were not there. "n" below always means the number of valid items. |
| Invalid setting | A non-finite number in the settings (gap, radius, angle…) makes the whole call a no-op: all zeros, right length. A negative overlap gap is read as 0. |
| Empty input | Empty result. |
| Output | Always finite. Tests compare with tolerance `1e-9` unless stated. |
| Ties | Unless stated: lowest index wins. Sort with `f64::total_cmp`, then index. |

`TOL = 1e-6` is the overlap tolerance. `TINY = 1e-9` is "zero length".

**Axis abstraction.** Nearly everything works on one axis at a time. For a box on axis
`a`, write `lo` and `hi` for its interval (`x0,x1` or `y0,y1`). `Spot` names a place on
an interval: `Start = lo`, `Mid = (lo+hi)/2`, `End = hi`. Write the maths once over an
axis; never duplicate it for x and y.

---

## 2. Align objects

Inputs: items, an x instruction and/or a y instruction (`Option<Place>` each), a
`Reference`, page/drawing boxes, and `as_group`.

**2.1 Reference box R.**
- `First` / `Last`: first / last valid item's box.
- `Biggest` / `Smallest`: compare area `w·h`; equal areas compare `w+h`; still equal, lowest index.
- `Page` / `Drawing`: the supplied box; absent or invalid → all zeros.
- `Selection`: union of all valid boxes, computed once, before any move.

The first four are *item references*: that item is the **reference item** and never
moves. The other three are *area references*.

**2.2 Delta.** For a box interval `[lo,hi]` and reference interval `[rlo,rhi]`:

| Place | Delta | Meaning |
|---|---|---|
| `Start` | `rlo − lo` | left edges / tops meet |
| `Mid` | `(rlo+rhi)/2 − (lo+hi)/2` | centres meet |
| `End` | `rhi − hi` | right edges / bottoms meet |
| `Before` | `rlo − hi` | sits just left of / above R (right edge touches R's left) |
| `After` | `rhi − lo` | sits just right of / below R |

An axis whose instruction is `None` gets delta 0. "Centre both" is x=`Mid`, y=`Mid`.

**2.3 Separate items.** Every valid item except the reference item gets its own delta.

**2.4 As a group.** G = union of all valid items *except the reference item* (with an
area reference: all of them). All members get G's single delta, so their arrangement is
preserved. If G is empty → zeros. Group + `Selection` with `Start/Mid/End` is naturally zero.

**2.5 Text.** Items may carry `text: Option<Point>`: the text's anchor on its baseline.
`align_text` on `Axis::X` makes anchors share an x; on `Axis::Y` makes baselines share a
y. Items without a valid `text` do not move and cannot be the reference; box validity is
irrelevant except for `Biggest/Smallest`. Target: `First/Last/Biggest/Smallest` pick
among text items; `Page/Drawing/Selection` use the smallest x (X), or the largest y,
i.e. the lowest baseline (Y).

Degenerate: one item with an item reference → zero; one item with an area reference
follows the formula. `Before/After` with an area reference is legal maths (the panel
does not offer it).

Invariants: idempotent for item references and for `Page`/`Selection` with
`Start/Mid/End`; an untouched axis is exactly 0; shifting every input (incl. page)
equally leaves the moves unchanged.

Examples. `A=[0,0,10,10] B=[20,5,50,25] C=[60,40,64,44]`

| Call | Result (A, B, C) |
|---|---|
| x=Start, First | (0,0) (−20,0) (−60,0) |
| x=End, Biggest (=B) | (40,0) (0,0) (−14,0) |
| x=Mid,y=Mid, Selection (centre 32,22) | (27,17) (−3,7) (−30,−20) |
| x=After, First (right edge of A = 10) | (0,0) (−10,0) (−50,0) |
| y=Before, Last (=C, top 40) | (0,30) (0,15) (0,0) |
| x=Start, Page [100,0,700,800], group | all (100,0) |
| x=Start, First, group (G=[20,5,64,44]) | (0,0) (−20,0) (−20,0) |
| text Y, First, anchors (0,10), none, (9,16) | (0,0) (0,0) (0,−6) |

---

## 3. Distribute objects

Along one axis only; the other component is 0.

**3.1 By spot** (`Start`, `Mid`, `End`). Key = that spot's coordinate. Sort valid items
by key, then centre on the other axis, then index. With n ≥ 3 the sorted k-th item's key
becomes `K₀ + (K_{n−1} − K₀)·k/(n−1)`. First and last in sorted order get exactly 0.
n < 3 → zeros.

**3.2 Equal gaps, ends fixed** (`Gaps(None)`). Sort by `Mid`, then other-axis centre,
then index. n ≥ 3. `gap = ((hi_last − lo_first) − Σ size)/(n−1)`. First and last exactly
0; lay the others from `hi_first`: each `lo = previous hi + gap`. A negative gap (equal
overlap) is intended, not an error.

**3.3 Equal gaps, set distance** (`Gaps(Some(g))`). n ≥ 2. Same order; first stays; each
next `lo = previous hi + g`. Negative g allowed.

**3.4 Text** (`distribute_text`): as 3.1 with key = anchor x or baseline y, text items only.

Invariants: 3.1 and 3.4 keep the sorted order and are idempotent.

Examples (Axis::X; every y 0..10): `A=[0..10] B=[12..32] C=[90..100]`
- Start: keys 0,12,90 → B's key 45 → B dx +33.
- Mid: 5,22,95 → 50 → +28. End: 10,32,100 → 55 → +23.
- Gaps(None): Σ=40, span 100, gap 30 → B.lo=40 → +28. Gaps(Some(5)): B.lo=15 → +3; C.lo=40 → −50.
- Two items, any kind but a set gap → zeros. All identical boxes, by spot → zeros.
- Overlapping `[0..50] [10..60] [40..70]`, Gaps(None): Σ=130, span 70, gap −30 → B.lo=20 → +10.

---

## 4. Rearrange

**4.1 Exchange positions.** n ≥ 2. Make a cyclic order `o₀ … o_{n−1}`; item `o_k` moves so
its **centre** lands on the original centre of `o_{(k+1) mod n}`.
- `Selection`: slice order.
- `Stacking`: ascending `z[i]` (bottom first), ties by index. `z.len() ≠ items.len()` → zeros.
- `Clockwise`: ascending `atan2(cy−my, cx−mx)` about the mean `(mx,my)` of centres; ties
  by distance from the mean, then index; a centre within TINY of the mean uses angle 0.
  With y down, ascending is clockwise on screen.

Invariant: the set of centres is unchanged; n `Selection` (or `Stacking`) exchanges in a
row restore the start.
Example: centres (0,0),(10,0),(0,10), Selection → (10,0),(−10,10),(0,−10).

**4.2 Randomize.** n ≥ 2. S = union of valid boxes. A seeded generator; **for each valid
item in index order draw u then v** (both always drawn):
`new x0 = S.x0 + u·(S.w − w)`, `new y0 = S.y0 + v·(S.h − h)`. Then zero any axis the
caller disabled. Every item fits in S, so results stay inside S.

Generator `SplitMix64` (64-bit wrapping arithmetic), state `s` = seed. Each draw:

    s = s + 0x9E3779B97F4A7C15
    z = s
    z = (z xor (z >> 30)) * 0xBF58476D1CE4E5B9
    z = (z xor (z >> 27)) * 0x94D049BB133111EB
    return z xor (z >> 31)

Uniform in [0,1): `(draw >> 11) as f64 * 2⁻⁵³`.
Check: seed 0 → `E220A8397B1DCDAF, 6E789E6AA1B965F4, 06C45D188009454F`.
Seed 1, boxes `[0,0,10,10] [50,0,70,20] [0,80,10,100]` → moves
(33.993694510, 67.120358154) (−1.449862321, 35.548737364) (26.655882050, −18.968448647)
(tol 1e-8). The app passes a fresh seed per click.

**4.3 Even out (unclump).** One click nudges crowded items apart and stragglers inward,
so nearest-neighbour gaps become alike. `passes` clamped to 1..=64 (default 8).

    gap(a,b) = hypot(max(a.x0−b.x1, b.x0−a.x1, 0), max(a.y0−b.y1, b.y0−a.y1, 0))
    floor    = 0.1 · mean over items of (w+h)/2        (once, at the start)
    each pass, on a snapshot of the current boxes:
      for each i: j = the other item with least (gap, centre distance, index); q_i = gap(i,j)
      D   = max(mean of q_i, floor)
      u_i = unit vector from j's centre to i's centre;
            if the centre distance < TINY: (−1,0) when i<j, else (+1,0)
      m_i = 0.25·(D − q_i)·u_i        (apart if too close, together if too far)
      subtract the mean of all m_i from every m_i; apply all at once

The result is the total displacement. n < 2 → zeros. O(passes·n²).
Invariants: mean of centres unchanged (1e-6); already evenly spaced (all q_i equal and ≥
floor) → zeros; deterministic. It does **not** promise no overlap.
Examples (all y 0..10): x `[0..10][12..22][40..50]`, 1 pass → dx −0.444444, 2.222222,
−1.777778; 8 passes → −1.052366, 5.261829, −4.209463 (tol 1e-5). Three identical
`[0,0,10,10]`, 8 passes → dx −2, 0, +2. `[0..10][20..30][40..50]` → zeros.

---

## 5. Remove overlaps

Inputs: items, minimum gaps H, V ≥ 0. **Guarantee:** afterwards no two valid boxes, each
grown by H/2 left and right and V/2 top and bottom, overlap. Two grown boxes overlap when
`min(a.x1−b.x0, b.x1−a.x0) > TOL` **and** the same in y. If nothing overlaps at the
start, all moves are exactly zero; an item nothing ever bumps into moves exactly zero.

**Phase 1, relax** (looks natural, not guaranteed). At most 50 rounds. Each round, for
every pair i<j in order, on live positions: `px = (w_i+w_j)/2 − |cx_i−cx_j|` (grown
sizes), `py` likewise. Skip if `px ≤ TOL` or `py ≤ TOL`. Otherwise separate along the
axis with the smaller value (tie: x): each moves half of it, the smaller centre toward
minus (equal centres: lower index toward minus). Mark both "touched". A round that moves
nothing ends the phase.

**Phase 2, finishing sweep** (the guarantee). Order: untouched items by index, then
touched by index. Keep a list of placed boxes. For each item: if it overlaps no placed
box, place it as is. Otherwise try sliding it left, right, up, down (ties prefer that
order), take the shortest slide, place it.
Slide right: take the placed boxes overlapping it in y by > TOL, sorted by x0 ascending;
walk once; whenever the current position overlaps one in x by > TOL, set the item's x0
to that box's x1. One walk suffices: x only grows, so anything already passed stays
passed. The other three are mirror images (left sorts by x1 descending and sets the
item's x1 to the box's x0).

Keep each box's accumulated displacement separately and return that, so untouched items
return exactly 0. Terminates: both loops are bounded, and there is always free space past
the finitely many placed boxes. Cost O(50·n²) + O(n² log n).

Examples: `[0,0,10,10] [6,0,16,10]`, gaps 0 → (−2,0),(2,0); gaps 2,2 → (−3,0),(3,0).
Nested `[0,0,100,100] [40,45,50,55]` → (25,0),(−25,0). Three identical 10-squares →
(−10,0),(10,0),(0,0) (tol 1e-3). Two touching boxes, gap 0 → zeros. Property test: 60
random boxes in a 100-pt square, gaps 3/2 → guarantee holds; run ≥ 100 seeds.

---

## 6. Points (node mode)

`points`: chosen nodes in pick order.

**Line up** on `Axis::Y` puts them on one horizontal line (equal y); `Axis::X` on one
vertical line (equal x). Target coordinate: `First`, `Last`, `Min` (leftmost/topmost),
`Max`, or `Middle = (min+max)/2`. Move = target − coordinate.
**Space out** along an axis: exactly 3.1 with key = coordinate.

Handles of a moved node travel with it (the app's job). Line-up n<2, space-out n<3 → zeros.
Examples: ys 0,4,10 lined up `Middle` → +5,+1,−5; `First` → 0,−4,−10. xs 0,1,10 spaced → middle one +4.

---

## 7. Grid

1. **Order**: `Selection` (index), `Stacking(z)` ascending (bad length → zeros), or
   `Spatial` = `spatial_order` (§7.1) with the fill direction.
2. **Shape.** `Columns(c)`: c clamped to 1..=n, `r = ⌈n/c⌉`. `Rows(r)`: r clamped to
   1..=n, `c = ⌈n/r⌉`. Then drop empties: `ByRow` recomputes `r = ⌈n/c⌉`; `ByColumn`
   recomputes `c = ⌈n/r⌉`.
3. **Slot k**: `ByRow` row=k/c, col=k%c. `ByColumn` col=k/r, row=k%r. The final row/column may be short.
4. **Sizes.** Column width `W_j`: largest w in column j, or if `same_widths`, the largest w of all. Row height likewise.
5. **Spacing.** S = selection box.
   - `Gap{x,y}`: column j starts at `S.x0 + Σ_{<j}(W + x)`; rows likewise from S.y0. Negative gaps allowed.
   - `Fit(box)`: B = given box, or S if `None` (invalid box → zeros). If c>1: gap
     `(B.w − ΣW)/(c−1)`, start B.x0. If c=1: the column starts at `B.x0 + f·(B.w − W)`
     with f from step 6. **Never divide by c−1 = 0.** Same for rows. A negative gap (box
     too small) is allowed and means overlap.
6. **In the cell.** f = 0, ½, 1 for Start, Mid, End, per axis: `new x0 = column start + f·(W_j − w)`.

n=1: with Gap it doesn't move; with Fit it sits in the box by its fractions.
Examples: four items 10×10, 20×10, 10×30, 10×10, S origin (0,0), Columns(2), ByRow, own
sizes, Gap 5,5, Start: W=(10,20), H=(10,30); new corners (0,0) (15,0) (0,15) (15,15).
With Mid both: the 4th at (20,25). With `same_widths`, Start: columns at 0 and 25. Fit in
[0,0,100,100]: gap x 70, y 60: corners (0,0) (80,0) (0,70) (80,70).
One column, Fit in 100 wide from 0, Mid, 10-wide item → x0 = 45.

### 7.1 Spatial order
Reading order. Sort valid items by `(cy, cx, index)`. Repeatedly: the first unassigned
item is a row's *seed*; every unassigned item with `cy − seed.cy ≤ (h + seed.h)/4` joins
the row. Sort each row by `(cx, index)`. Concatenate. For column-first, swap the roles
of x and y. The returned permutation lists **all** indices; invalid ones last, by index.
Example: `[50,2,60,12] [0,0,10,10] [0,30,10,40]` → `[1,0,2]`; column-first → `[1,2,0]`.

---

## 8. Ring (circular arrangement)

### 8.1 Ellipse
`center, rx, ry, rotation`. Point at angle t (radians; 0 = the ellipse's local right,
increasing clockwise on screen): local `(rx cos t, ry sin t)`, rotated by `rotation`
(x' = x cos − y sin, y' = x sin + y cos), plus centre. Outward normal: local
`(ry cos t, rx sin t)` rotated. All finite, radii ≥ 0, else zeros.

### 8.2 Placement
Order as in §7 (Selection/Stacking/Spatial by row). `sweep` is clamped to [−2π, 2π];
*full turn* when `|sweep| ≥ 2π − 1e-9`. Items are spaced by equal **distance along the curve**:
- Table: 1024 equal steps of t from `start` to `start+sweep`; cumulative chord lengths `C_0=0 … C_1024=L`.
- Item k's share: full turn `k/n` (the end coincides with the start and isn't reused);
  partial `k/(n−1)`; n=1 → 0.
- Find the segment containing `share·L`; interpolate t linearly. If `L < TINY`, t = `start + share·sweep`.
- Shares 0 and 1 return exactly `start` / `start+sweep`.

Each item's **grip point** P: `GripPoint::Box{x,y}` of its box, or `TextAnchor` (no text
→ box centre). Shift = E(t) − P.
**Turn:** if `follow`, `turn = atan2(ny,nx) + π/2` wrapped into (−π, π] (zero normal → 0);
else 0. The item at the top stays upright; the one at the far right turns a quarter
clockwise. The app *turns about P first, then shifts*, so P always lands on the curve.

Examples. n=4, circle r=100 at (0,0), start 0, full: (100,0) (0,100) (−100,0) (0,−100);
turns π/2, π, −π/2, 0 (tol 1e-9; compare ±π as equal). Half-turn 0..π, n=3: (100,0)
(0,100) (−100,0). Sweep 0: all at start. Ellipse 100×50 radii, n=6, full: t ≈ 0, 1.1585,
1.9831, π, 4.3001, 5.1247; 2nd at (40.07, 45.81) (tol 0.05).

### 8.3 Recognise an ellipse from a path
Input: a closed path's 4 anchors with incoming and outgoing Bézier handles (absolute
coordinates). 5 accepted if the last point equals the first within `tol`: drop the fifth
and use its incoming handle as anchor 0's. `size` = the larger side of the anchors'
bounding box, `tol = 0.01·size`. All finite and `size > 1e-6`, else `None`.
- c = mean of P0..P3. Require `|P0+P2−2c| ≤ tol` and `|P1+P3−2c| ≤ tol`.
- `a=P0−c`, `b=P1−c` are conjugate half-diameters (an ellipse is a circle under a linear map).
- κ = 4(√2−1)/3. With `d_i = P_{i+1}−c` (indices mod 4) require
  `|out_i − (P_i + κ d_i)| ≤ tol` and `|in_i − (P_i − κ d_i)| ≤ tol`. This holds for either
  winding and any rotation, stretch or shear.
- Axes: `p=aₓ²+bₓ²`, `q=aₓa_y+bₓb_y`, `r=a_y²+b_y²`; `m=(p+r)/2`, `k=hypot((p−r)/2,q)`;
  `rx=√(m+k)`, `ry=√max(m−k,0)`; rotation `½·atan2(2q,p−r)` (0 when `k ≤ 1e-9·m`).
- Normalise rotation into (−π/4, π/4]: while outside, add/subtract π/2 and swap rx, ry.
  So t=0 points as nearly right as possible.
- Either radius < 1e-6 → `None`.

Tests: circle r=10; 100×50 ellipse; 50×100 (rotation 0, rx 50); rotated 30°; sheared;
reversed winding; square with handles on the corners → None; 8 anchors → None.

---

## 9. On-canvas line-up handles

**Getting there.** A plain click (released within the app's drag threshold, no modifier)
on an already-selected object, with ≥ 2 objects selected, steps
`Transform → Rotate (if the app has it) → LineUp → Transform`. With < 2 selected, `LineUp`
is skipped. Changing the selection, switching tool or Esc returns to `Transform`. The
panel's switch (§11) sets `LineUp` directly. Dragging objects, nudging and undo work as
usual in this mode; handles follow the new selection box.

**Handles.** Nine on the selection box: 4 corners, 4 edge middles, centre. Drawn 14 px,
hit radius 10 px, in screen space. Nearest within the radius wins; ties by
`HandleSpot::ALL` order. If the box is narrower or shorter than 60 px, positions use a
box grown about its centre to 60 px on that side, so handles never crowd. Hover
highlights the handle and shows ghost outlines of the result; the status line says what
click and Shift-click do.

**Action.** Uses the panel's current reference and move-as-one setting.

| Handle | Click | Shift+click |
|---|---|---|
| Left / Right | x Start / End | x Before / After |
| Top / Bottom | y Start / End | y Before / After |
| Corner | both axes, Start/End | both axes, Before/After (diagonal) |
| Centre | x and y Mid | x Mid only |

Shift on an edge or corner needs an object to sit beside: with an area reference it uses
the first selected object, and the hover text says so. One click = one undo step.
Dragging a handle does nothing.

---

## 10. `pdfcer-align` API

`lib.rs` re-exports everything below. Types derive `Debug, Clone, Copy, PartialEq` (enums
without floats also `Eq, Hash`) unless noted. Every function is total and follows §1. Each
`pub` item has a doc comment; each function a runnable example.

```rust
// geom.rs
pub struct Point { pub x: f64, pub y: f64 }
pub struct Rect  { pub x0: f64, pub y0: f64, pub x1: f64, pub y1: f64 }
pub struct Move  { pub dx: f64, pub dy: f64 }              // Default = zero
pub enum Axis { X, Y }
pub enum Spot { Start, Mid, End }
impl Point { pub const fn new(x: f64, y: f64) -> Self; pub fn is_valid(self) -> bool;
             pub fn along(self, a: Axis) -> f64; }
impl Rect  { pub const fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Self; pub fn is_valid(self) -> bool;
             pub fn width(self) -> f64; pub fn height(self) -> f64; pub fn center(self) -> Point;
             pub fn range(self, a: Axis) -> (f64, f64); pub fn spot(self, a: Axis, s: Spot) -> f64;
             pub fn union(self, o: Rect) -> Rect; pub fn moved(self, m: Move) -> Rect; }
impl Move  { pub const ZERO: Move; pub fn along(a: Axis, d: f64) -> Move; pub fn is_zero(self) -> bool; }
impl Axis  { pub fn other(self) -> Axis; }
impl Spot  { pub fn fraction(self) -> f64; }               // 0, 0.5, 1
/// One selected object.
pub struct Item { pub rect: Rect, pub text: Option<Point> }
impl Item { pub const fn new(rect: Rect) -> Self; }        // text: None
pub fn bounds(items: &[Item]) -> Option<Rect>;             // union of valid boxes

// align.rs
pub enum Place { Start, Mid, End, Before, After }
pub enum Reference { First, Last, Biggest, Smallest, Page, Drawing, Selection }  // Default = Selection
impl Reference { pub fn is_item(self) -> bool; }
pub struct Areas { pub page: Option<Rect>, pub drawing: Option<Rect> }           // Default
pub struct AlignOptions { pub x: Option<Place>, pub y: Option<Place>,
                          pub reference: Reference, pub as_group: bool }         // Default = no-op
pub fn reference_item(items: &[Item], r: Reference) -> Option<usize>;
pub fn reference_rect(items: &[Item], r: Reference, areas: &Areas) -> Option<Rect>;
pub fn align(items: &[Item], o: &AlignOptions, areas: &Areas) -> Vec<Move>;
pub fn align_text(items: &[Item], axis: Axis, r: Reference) -> Vec<Move>;

// distribute.rs
pub enum Spread { Spots(Spot), Gaps(Option<f64>) }
pub fn distribute(items: &[Item], axis: Axis, how: Spread) -> Vec<Move>;
pub fn distribute_text(items: &[Item], axis: Axis) -> Vec<Move>;

// order.rs
pub enum Order<'a> { Selection, Stacking(&'a [i64]), Spatial }
pub enum Fill { ByRow, ByColumn }
pub fn spatial_order(items: &[Item], fill: Fill) -> Vec<usize>;
/// Valid indices only, in the order asked for; None if a stacking slice has the wrong length.
pub fn ordered(items: &[Item], order: Order<'_>, fill: Fill) -> Option<Vec<usize>>;

// rearrange.rs
pub enum Cycle<'a> { Selection, Stacking(&'a [i64]), Clockwise }
pub fn exchange(items: &[Item], cycle: Cycle<'_>) -> Vec<Move>;
pub fn randomize(items: &[Item], seed: u64, along_x: bool, along_y: bool) -> Vec<Move>;
pub const EVEN_OUT_PASSES: u32 = 8;
pub fn even_out(items: &[Item], passes: u32) -> Vec<Move>;

// rng.rs
pub struct SplitMix64 { /* private */ }                    // Debug, Clone; not Copy
impl SplitMix64 { pub fn new(seed: u64) -> Self; pub fn next_u64(&mut self) -> u64;
                  pub fn next_unit(&mut self) -> f64; }

// separate.rs
pub const OVERLAP_TOLERANCE: f64 = 1e-6;
pub fn any_overlap(items: &[Item], gap_x: f64, gap_y: f64) -> bool;
pub fn separate(items: &[Item], gap_x: f64, gap_y: f64) -> Vec<Move>;

// nodes.rs
pub enum PointTarget { First, Last, Min, Middle, Max }     // Default = Middle
pub fn line_up_points(points: &[Point], axis: Axis, to: PointTarget) -> Vec<Move>;
pub fn space_points(points: &[Point], axis: Axis) -> Vec<Move>;

// grid.rs
pub enum GridShape { Rows(usize), Columns(usize) }
pub enum GridSpacing { Gap { x: f64, y: f64 }, Fit(Option<Rect>) }
pub struct GridOptions { pub shape: GridShape, pub fill: Fill,
    pub same_widths: bool, pub same_heights: bool,
    pub cell_x: Spot, pub cell_y: Spot, pub spacing: GridSpacing }
pub fn arrange_grid(items: &[Item], order: Order<'_>, o: &GridOptions) -> Vec<Move>;

// ellipse.rs
pub struct Ellipse { pub center: Point, pub rx: f64, pub ry: f64, pub rotation: f64 }
impl Ellipse { pub fn is_valid(&self) -> bool; pub fn point_at(&self, t: f64) -> Point;
               /// Direction of the outward normal, radians; None if it has no length.
               pub fn normal_angle(&self, t: f64) -> Option<f64>; }
pub struct PathAnchor { pub point: Point, pub handle_in: Point, pub handle_out: Point }
pub fn ellipse_from_anchors(anchors: &[PathAnchor]) -> Option<Ellipse>;

// ring.rs
pub enum GripPoint { Box { x: Spot, y: Spot }, TextAnchor }
pub struct RingOptions { pub ellipse: Ellipse, pub start: f64, pub sweep: f64,
                         pub grip: GripPoint, pub follow: bool }
/// Turn the item by `turn` radians (clockwise) about `pivot`, then apply `shift`.
pub struct Placement { pub pivot: Point, pub turn: f64, pub shift: Move }   // all zero = leave alone
pub fn arrange_ring(items: &[Item], order: Order<'_>, o: &RingOptions) -> Vec<Placement>;

// handles.rs
pub enum CanvasMode { Transform, Rotate, LineUp }          // Default = Transform
impl CanvasMode { pub fn next(self, selected: usize, has_rotate: bool) -> CanvasMode; }
pub enum HandleSpot { TopLeft, Top, TopRight, Right, BottomRight, Bottom, BottomLeft, Left, Center }
impl HandleSpot { pub const ALL: [HandleSpot; 9];
    pub fn position(self, r: Rect) -> Point;
    /// Align options for a click (§9). Substitutes `First` when an area reference cannot be used.
    pub fn options(self, shift: bool, reference: Reference, as_group: bool) -> AlignOptions; }
pub const HANDLE_MIN_SPAN: f64 = 60.0;
pub const HANDLE_HIT_RADIUS: f64 = 10.0;
/// Both take the selection box in SCREEN pixels.
pub fn handle_box(screen: Rect) -> Rect;
pub fn hit_handle(screen: Rect, pointer: Point) -> Option<HandleSpot>;
```
A private `util.rs` holds shared helpers (valid-index list, per-axis sort). Do not copy
helpers between files. Tests go in `tests/<module>.rs`: every example above, plus
NaN/∞/0-item/1-item cases for each function.

---

## 11. Panel: `pdfcer-gui-align`

`pub fn show(ui: &mut egui::Ui, view: &PanelView, form: &mut PanelForm) -> Option<PanelAction>`

`view` is a read-only snapshot, `form` is the panel's own remembered settings, and at
most one action is returned per frame. The app performs the action as one undo step and
reports the outcome in its status line.

```rust
pub struct PanelView {
    pub selected: usize,            // movable objects selected
    pub text_selected: usize,       // of those, how many have a text anchor
    pub points_selected: usize,     // path points selected
    pub point_mode: bool,           // point-editing tool active
    pub has_page: bool, pub has_drawing: bool,
    pub can_turn: bool,             // selection can be rotated
    pub selected_ellipses: usize,   // selected paths recognised as ellipses
    pub page_center: Point,         // default ring centre
    pub handles_on: bool,           // canvas is in LineUp mode
    pub unit_label: &'static str,
    pub points_per_unit: f64,       // > 0; the panel displays units, form and actions hold points
}
#[derive(Debug, Clone, PartialEq)]
pub struct PanelForm {
    pub reference: Reference, pub as_group: bool,
    pub use_fixed_gap: bool, pub fixed_gap: f64,
    pub overlap_x: f64, pub overlap_y: f64,
    pub scatter_x: bool, pub scatter_y: bool,
    pub point_target: PointTarget,
    pub grid: GridForm, pub ring: RingForm,
}
pub struct GridForm { pub fix_columns: bool, pub count: usize, pub order: OrderChoice, pub fill: Fill,
    pub same_widths: bool, pub same_heights: bool, pub cell_x: Spot, pub cell_y: Spot,
    pub fit: bool, pub gap_x: f64, pub gap_y: f64 }
pub struct RingForm { pub source: RingSource, pub center: Option<Point>, pub rx: f64, pub ry: f64,
    pub keep_round: bool, pub full_turn: bool, pub start_deg: f64, pub end_deg: f64,
    pub grip: GripPoint, pub follow: bool, pub order: OrderChoice }
pub enum OrderChoice { Selection, Stacking, Spatial }
pub enum CycleChoice { Selection, Stacking, Clockwise }
pub enum RingSource { Numbers, SelectedEllipse }
pub enum RingShape { Numbers(Ellipse), SelectedEllipse }   // latter: the app finds it and leaves it out of the items
pub enum PanelAction {
    Align(AlignOptions), AlignText { axis: Axis, reference: Reference },
    Distribute { axis: Axis, how: Spread }, DistributeText { axis: Axis },
    Exchange(CycleChoice), Randomize { along_x: bool, along_y: bool }, EvenOut,
    Separate { gap_x: f64, gap_y: f64 },
    LineUpPoints { axis: Axis, to: PointTarget }, SpacePoints { axis: Axis },
    Grid { order: OrderChoice, options: GridOptions },
    Ring { order: OrderChoice, shape: RingShape, start: f64, sweep: f64, grip: GripPoint, follow: bool },
    SetHandles(bool),
}
```
The app maps `OrderChoice::Stacking` to its z list; `Ring` angles are radians.

`PanelForm::default()`: reference Selection, as_group off; fixed gap off, 10; overlaps
6/6; both scatters on; point target Middle. Grid: fixed 3 columns, Spatial, ByRow, not
same, Mid/Mid, set gaps 12/12. Ring: Numbers, centre None (= page centre), radii 150,
round, full turn, start −90°, end 90°, grip Box Mid/Mid, follow off, Selection.

Structure the crate as `lib.rs` (types, `show`), one file per section, `icons.rs`, and
`rules.rs` with pure `fn(&PanelView, &PanelForm) -> Result<(), &'static str>` enabling
checks (the `Err` is the tooltip reason), unit-tested without egui.

### 11.1 Layout (width 260–320 px, inside a vertical scroll area)

Collapsible sections, first two open. Icon buttons 32×32 in a wrapping row with a small
leading word ("Across", "Down"); text buttons are full width with their icon. A disabled
control's tooltip says why. First line of the panel: "3 objects selected", "Select
something to line up", or "4 points selected".

**If `point_mode`**, only *Points* shows:
- Choice "Put them level with": Middle · First picked · Last picked · Lowest value (left/top) · Highest value (right/bottom).
- Buttons `pt-level` "Same height" (Axis::Y), `pt-plumb` "One upright line" (Axis::X), `pt-space-x` "Even across", `pt-space-y` "Even down".

**Otherwise:**

1. **Line up.** "Match to" drop-down: All selected together · First picked · Last picked · Largest · Smallest · The page · Everything on the page. Check "Move as one piece".
   Across: `al-left al-center-x al-right`, divider, `al-before al-after`. Down: `al-top al-center-y al-bottom`, divider, `al-above al-below`. Then `al-center`; when `text_selected > 0`, "Text": `al-baseline al-text-x`. Last: switch "Show handles on the page".
2. **Space out.** Across: `sp-left sp-mid-x sp-right sp-gap-x`. Down: `sp-top sp-mid-y sp-bottom sp-gap-y`. Check + number "Use this gap" (applies to the two gap buttons). When `text_selected > 0`, "Text": `sp-text-x sp-baseline`.
3. **Untangle.** Numbers "Gap across", "Gap down" (≥ 0); `un-separate` "Stop overlapping". `un-even` "Even out spacing".
4. **Swap & shuffle.** `sw-picked` "Swap in picked order", `sw-stack` "Swap back to front", `sw-clock` "Swap clockwise"; checks "Across", "Down" with `sw-shuffle` "Shuffle".
5. **Grid.** Choice Columns/Rows + count stepper (1..=max(selected,1)); "Order": As placed · As picked · Back to front; "Fill": Across first · Down first; nine-dot picker "Place in cell"; checks "Same column width", "Same row height"; choice "Fill current area" / "Set gaps" with two numbers (shown only for set gaps); `gr-apply` "Make grid".
6. **Ring.** Choice "Type in a size" / "Use selected ellipse". For sizes: centre x, y, width, height (full diameters), check "Keep round". Check "All the way round" with a Start°; otherwise From° and To° (0° = right, clockwise; sweep = To − From). "Point on ring": nine-dot picker + "Text start". Check "Turn to follow ring". "Order". `ri-apply` "Make ring".

### 11.2 Enabling

| Control | Enabled when |
|---|---|
| al- edges and centres | selected ≥ 2, or ≥ 1 if reference is Page/Drawing |
| al-before/after/above/below | selected ≥ 2 and reference is an item |
| Page / Everything choices | has_page / has_drawing. A chosen one that becomes unavailable disables the buttons; it never switches silently |
| al-baseline, al-text-x | text_selected ≥ 2 |
| sp-* | selected ≥ 3; sp-gap-* ≥ 2 when the fixed gap is on; text ones text_selected ≥ 3 |
| Untangle, swaps, Grid, handles switch | selected ≥ 2 |
| Shuffle | selected ≥ 2 and at least one axis checked |
| Ring | Numbers: selected ≥ 1 and a radius > 0. Ellipse: exactly 1 recognised ellipse and selected ≥ 2 |
| Turn to follow ring | can_turn |
| Move as one piece | reference ≠ Selection, and selected ≥ 1 (area) or ≥ 2 (item) |
| pt-level/plumb; pt-space-* | points ≥ 2; ≥ 3 |

When "Move as one piece" is disabled, actions send `as_group: false`; when Follow is disabled, `follow: false`.

Reasons: "Select at least two objects first." / "Select at least three objects first." /
"Choose an object under Match to, such as First picked." / "Select text first." / "Select
one ellipse plus the objects to place on it." / "This selection can't be rotated."

---

## 12. Buttons: tooltips and icons

Icons: 24×24 viewBox, stroke 1.75, `currentColor`, round caps and joins, no fill, 2 px
margin. House style: a **guide** is a dotted line (dash 1.5 3); an **object** is a
rounded rectangle (r 1.5); the **match** object has a dot in its middle; motion is a
small open chevron.

| id | Tooltip | Glyph |
|---|---|---|
| al-left | Line up left edges | Dotted vertical guide x=4; long bar y 5–10 and short bar y 14–19, both starting at x=6 |
| al-center-x | Line up centres, left to right | Long over short bar, centred on x=12; dotted guide only in the gaps between them |
| al-right | Line up right edges | Mirror of al-left |
| al-top | Line up tops | Guide y=4 with a long and a short bar hanging from y=6 |
| al-center-y | Line up middles, up and down | al-center-x turned a quarter |
| al-bottom | Line up bottoms | al-top flipped |
| al-center | Centre on each other | Large square, small square inside, sharing a central plus |
| al-before | Put against the left side of the match | Match square x 13–21; narrow bar touching it x 8–13; chevron at x=3 pointing right |
| al-after | Put against the right side of the match | Mirror of al-before |
| al-above | Put on top of the match | Low bar resting on a match square, chevron above pointing down |
| al-below | Put under the match | al-above flipped |
| al-baseline | Sit text on one line | Strokes forming "A" and a smaller "a" on a dotted line y=18 |
| al-text-x | Start text at the same place | Dotted line x=5, three text strokes of varied length from it, small triangle on top |
| sp-left | Even steps between left edges | Three bars of unequal width with a tick above each left edge; ticks evenly spaced |
| sp-mid-x | Even steps between centres, across | Same, ticks above the middles |
| sp-right | Even steps between right edges | Same, ticks above right edges |
| sp-gap-x | Make gaps across equal | Three unequal bars, two short dashes like "=" in each gap |
| sp-top | Even steps between tops | sp-left turned a quarter, ticks on the left at tops |
| sp-mid-y | Even steps between centres, down | sp-mid-x turned a quarter |
| sp-bottom | Even steps between bottoms | sp-right turned a quarter |
| sp-gap-y | Make gaps down equal | sp-gap-x turned a quarter |
| sp-text-x | Even steps between text starts | Three small triangles evenly spaced on a dotted row, a short text stroke from each |
| sp-baseline | Even steps between text lines | Three text strokes on three evenly spaced dotted lines |
| un-separate | Move things until nothing overlaps | Two squares apart, dashed ghost overlap between, chevrons outward |
| un-even | Nudge things so the spacing looks more even | Five small circles in a loose ring around a sixth, two chevrons outward |
| sw-picked | Each object takes the next one's place, in the order you picked them | Squares marked with one and two dots, two opposed curved arrows |
| sw-stack | Each object takes the place of the one in front of it | Two overlapping offset squares, one vertical curved arrow |
| sw-clock | Each object takes the next one's place, going clockwise | Three dots on a circle, broken clockwise arc with chevron |
| sw-shuffle | Scatter at random inside the current area | Dice face (rounded square, three dots) with two tilted short bars outside |
| gr-apply | Arrange in rows and columns | 3×2 grid of small squares, the last one dotted |
| ri-apply | Arrange around a ring | Dotted circle with five small squares on it |
| pt-level | Put points at the same height | Dotted guide y=12 through three small diamonds |
| pt-plumb | Put points in one upright line | Vertical version |
| pt-space-x | Space points evenly across | Three diamonds at differing heights, evenly spaced ticks along the bottom |
| pt-space-y | Space points evenly down | Turned version |
| handles | Show buttons around the selection for lining up by clicking | Dotted square, small circle at each corner, plus in the middle |

Other tooltips. *Match to*: "What the others line up with. A single matched object stays
put." *Move as one piece*: "Move the objects together, keeping their arrangement." *Use
this gap*: "Leave exactly this much space. The first object stays put." *Fill current
area*: "Spread the grid over the space the objects take up now." *Turn to follow ring*:
"Rotate each object so its top faces outward."

Every icon button uses its tooltip as its accessible name and is keyboard focusable.

---

## 13. Provenance

**Consulted 2026-12-10:**
- the program's website : user
  manual, read as an automated paraphrased summary. Confirmed that features exist.
- https://help.figma.com/hc/en-us/articles/360039956914-Adjust-alignment-rotation-and-position :
  user help, summary. General alignment/distribution behaviour.
- https://prng.di.unimi.it/splitmix64.c : Vigna's public-domain SplitMix64; a summary of its
  constants and licence. This is the only source file consulted, and is unrelated to any
  GPL project.

Attempted, nothing retrieved: (web page)
(connection refused); https://helpx.adobe.com/illustrator/using/moving-aligning-distributing-objects.html (403).

Everything else comes from the commissioning brief's feature list, school geometry and
the author's own design. Numeric examples for randomise, even-out, overlap removal and
ellipse spacing were computed with a throwaway prototype of this text; the rest by hand.

**Statement.** No drawing program, libvpsc, adaptagrams or lib2geom source code, UI file,
translation or review was opened or searched for, and no file in the directories excluded
by the brief was opened.

**Doubts disclosed.**
1. The author is a language model whose training may have included public GPL code. No
   such code was knowingly recalled or used; algorithms were designed from stated goals.
2. The feature *list* (the reference choices, exchange orders, on-canvas handles with
   click and Shift-click) came from the brief and mirrors user-visible functionality of
   a drawing program.
3. The author's session automatically loaded the pdfcer project's instruction files
   (`CLAUDE.md`), a memory index and a git status listing. They contain no align or
   distribute implementation detail, and nothing in them was used for the design.
