//! # `viewer::fit` — how the zoom is decided from the viewport, and where the view goes
//!
//!
//! ## The seam
//!
//! [`super`]'s subject is *the view state* — what is shown, at what scale, in
//! what arrangement, and every rule about the zoom LADDER and its ceilings.
//! This file's is the narrower question **"what does the window tell the zoom
//! to be, and where does the page then sit?"**, and the two change for
//! different reasons: a new ceiling or a new rung touches the parent, a new
//! fitting mode touches this.
//!
//! ## Why one file holds both the scale and the placement
//!
//! Because O28 proved they are one decision. [`fit_scale`] answers *how big*
//! and [`FitMode::pinned_axes`] answers *where*, and the second is derived
//! entirely from the first: an axis is pinned exactly when the fit has just
//! decided its extent. Separating them would put two `match`es over one enum
//! in two files, free to disagree — and
//! [`tests::a_pinned_axis_is_one_the_scale_makes_fill_the_viewport`] exists
//! precisely because they *could*, and asserts that they do not.
//!
//! That relationship is also why the placement lives here rather than in
//! `canvas::geometry`, which owns the arithmetic that *uses* it: the canvas
//! asks "which axes did the fit decide?" and does not need to know what a
//! fitting mode is to act on the answer.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/viewer/fit.md`.

/// How `ViewState::zoom` is being decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FitMode {
    /// The operator pinned an explicit zoom; the viewport no longer
    /// influences it.
    None,
    /// Recompute each frame so the whole page is visible.
    #[default]
    Page,
    /// Recompute each frame so the page's full width is visible.
    Width,
    /// Recompute each frame so the page's full height is visible.
    ///
    /// `OPERATOR_REQUESTS.md` O29 — *"Adobe has fit height, so add that
    /// too."* On a landscape drawing sheet in a portrait window it is the
    /// useful one: fit-page leaves the sheet a band across the middle with
    /// empty space above and below, and fit-width makes it taller than the
    /// screen. Fit-height puts both long edges on screen at the largest scale
    /// that keeps them there.
    Height,
}

impl FitMode {
    /// **Which axes this mode pins, and therefore which the view must be
    /// placed on** — `(horizontal, vertical)`, or `None` for a mode that
    /// places nothing.
    #[must_use]
    pub fn pinned_axes(self) -> Option<(bool, bool)> {
        match self {
            Self::None => None,
            Self::Page => Some((true, true)),
            Self::Width => Some((true, false)),
            Self::Height => Some((false, true)),
        }
    }
}

/// The scale at which `page_pts` fits `viewport` under `fit`.
#[must_use]
pub fn fit_scale(page_pts: (f32, f32), viewport: (f32, f32), fit: FitMode) -> f32 {
    let (pw, ph) = page_pts;
    let (vw, vh) = viewport;
    if pw <= 0.0 || ph <= 0.0 || vw <= 0.0 || vh <= 0.0 {
        return 1.0;
    }
    match fit {
        FitMode::None => 1.0,
        FitMode::Width => vw / pw,
        // The exact mirror of `Width`, and deliberately NOT clamped against
        // the other axis: a fit that quietly refused to overflow the width
        // would be fit-page under a second name, and fit-page already exists.
        // Overflowing horizontally is what the operator is asking for — the
        // page scrolls sideways and both long edges of a landscape sheet are
        // on screen at once.
        FitMode::Height => vh / ph,
        // Fit-page is the *smaller* of the two ratios: satisfying the
        // tighter constraint necessarily satisfies the looser one, and
        // taking the larger would overflow the other axis.
        FitMode::Page => (vw / pw).min(vh / ph),
    }
}
