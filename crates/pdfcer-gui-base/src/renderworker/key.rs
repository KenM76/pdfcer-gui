//! # `render::worker::key` — **what a render is OF**, as one comparable value
//!
//!
//! ## Why this is the seam, and not "move the tests out"
//!
//! The obvious way to get a file under the ceiling is to move its `#[cfg(test)]`
//! modules to a sibling, and it would have worked here — there are 375 lines of
//! them. It was rejected because it answers the gate without answering the
//! rule: R2 exists so that a reader can hold a file's subject in their head,
//! and a file whose tests live elsewhere has exactly the same subject it had
//! before, only harder to read.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-base/renderworker/key.md`.

use super::RenderRequest;
use pdfcer_annot::annot::AppearanceKind;
use pdfcer_model::object::ObjId;

/// What a render is *of* — the staleness keys, as one comparable value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RenderKey {
    /// Which page (0-based).
    page_index: usize,
    /// The raster scale, by bit pattern — see the type docs.
    raster_scale_bits: u32,
    /// Whether annotation appearances (`/AP` `/N`) are painted over the page
    /// content (§12.5). The `bool` **is** the key: there is no generation to
    /// count, because there is exactly one bit of state.
    annotations: bool,
    /// How many times the operator's optional-content override has changed.
    ///
    /// A **counter, not the set**. The set is a `BTreeSet<ObjId>` that the
    /// staleness check would otherwise compare element-by-element on every
    /// frame, for a value that changes only when a control is clicked. A
    /// monotonic counter answers the same question — *is this a different
    /// override from the one that texture was drawn with?* — in one `u64`
    /// comparison, and it answers it correctly for the case a set comparison
    /// would get wrong nowhere and slower everywhere.
    ///
    /// It counts *changes*, so `0` means "no override at all — obey the
    /// document's own default configuration", which
    /// [`pdfcer_render::LayerVisibility`]'s replace-not-merge contract makes a
    /// genuinely distinct state from "an override that hides nothing" (core
    /// API trap T-12.9).
    layers_generation: u64,
    /// **Whether strokes were drawn at their declared widths or capped at
    /// one device pixel** — `view.line_weights`, `OPERATOR_REQUESTS.md` O137.
    ///
    /// # Why this HAD to join the key, and what breaks without it
    ///
    /// It is the first View ▸ Display toggle that changes the **raster** rather
    /// than what the canvas paints over one. Rulers, grid, guides and
    /// show-points are all overlay marks; a cached texture is equally correct
    /// under any of them. A texture drawn under `Actual` is simply a
    /// **different picture** from one drawn under `Hairline`.
    ///
    /// Leave it out and the failure is silent and exactly the operator's
    /// complaint: he presses the button, the cache reports a hit, the old
    /// picture is served, and *"the button never worked"* — the sentence O137
    /// exists to answer — is true again for a second reason. Nothing errors,
    /// no test that only checks the plumbing goes red, and the control looks
    /// inert. `the_render_key_moves_when_line_weights_are_turned_off` is what
    /// makes that a build failure instead.
    ///
    /// # Why the engine's enum and not a `bool`
    ///
    /// `StrokeDisplay` derives `Eq` and `Hash` — checked on the enum's own
    /// `#[derive]` in `pdfcer-render` — so it is a key component as it stands. It is `#[non_exhaustive]` with room for a third variant — the
    /// **opposite** convention, Acrobat's *enhance thin lines* — and a `bool`
    /// here would silently collapse that third state onto one of these two the
    /// day it arrives, which is a stale-raster bug that would look like a
    /// rendering fault.
    ///
    /// A **discrete** input ([`Self::discrete_inputs`]): it is changed by
    /// pressing a button, so there is no gesture in flight and nothing to
    /// debounce.
    stroke_display: pdfcer_render::font::StrokeDisplay,
    /// The page-space rectangle this raster covers, by bit pattern, or
    /// `None` for a whole-page raster.
    ///
    /// **Part of the key, and it has to be.** O24's region tier
    /// rasterizes the viewport rather than the page, so two rasters of the
    /// same page at the same scale can now show *different parts of it*.
    /// Without this field the cache would serve the first one for every
    /// position — the operator pans, the picture does not move, and nothing
    /// reports an error because from the cache's side the request was a hit.
    ///
    /// Bit patterns rather than the floats, for the same reason
    /// `raster_scale_bits` is: `f64` is not `Eq` or `Hash`, and a key that
    /// compared approximately would make "the same view" a matter of
    /// tolerance. Two requests for one view produce identical bits because
    /// `render::strategy::overscanned` is a pure function of the visible
    /// rect — which is exactly the property its own test pins.
    region_bits: Option<[u64; 4]>,
    /// Whether groups under half a device pixel were skipped
    /// (`view.skip_tiny_details`). Discrete, like `stroke_display`: a raster
    /// drawn under the other answer is a different picture.
    skip_tiny: bool,
    /// Whether overprint was simulated (`view.overprint_preview`). Discrete,
    /// like `skip_tiny`.
    overprint: bool,
    /// Whether fillable fields were tinted (`view.highlight_fields`).
    /// Discrete, like `skip_tiny`.
    fields: bool,
    /// The widget look drawn: 0 for none, else [`look_bits`].
    look: u64,
    /// The separation preview drawn: 0 for none, else a hash of the hidden
    /// plates with the low bit set ([`separation_bits`]).
    separations: u64,
}

/// A key component for widget looks: 0 for none, otherwise a hash of them
/// with the low bit set, never 0.
#[must_use]
pub fn look_bits(states: &[(ObjId, AppearanceKind)]) -> u64 {
    use std::hash::{Hash, Hasher};
    if states.is_empty() {
        return 0;
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    states.hash(&mut h);
    h.finish() | 1
}

/// A key component for a separation preview: 0 for none, otherwise a hash of
/// its hidden plates and its soft proof (profile and switches), never 0.
#[must_use]
pub fn separation_bits(preview: Option<&pdfcer_render::SeparationPreview>) -> u64 {
    use std::hash::{Hash, Hasher};
    preview.map_or(0, |p| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        p.hidden.hash(&mut h);
        if let Some(proof) = &p.soft_proof {
            profile_digest(proof.profile()).hash(&mut h);
            proof.simulates_paper_colour().hash(&mut h);
            proof.simulates_black_ink().hash(&mut h);
        }
        h.finish() | 1
    })
}

/// A hash of a proof profile's bytes, computed once per allocation per
/// thread: the key is asked for every frame and a profile runs to megabytes.
/// The memo's `Weak` keeps the allocation's address from being reused.
fn profile_digest(bytes: &std::sync::Arc<[u8]>) -> u64 {
    use std::cell::RefCell;
    use std::hash::{Hash, Hasher};
    use std::sync::{Arc, Weak};
    thread_local! {
        static MEMO: RefCell<Option<(Weak<[u8]>, u64)>> = const { RefCell::new(None) };
    }
    MEMO.with_borrow_mut(|memo| {
        if let Some((weak, digest)) = memo.as_ref()
            && std::ptr::eq(weak.as_ptr(), Arc::as_ptr(bytes))
        {
            return *digest;
        }
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut h);
        let digest = h.finish();
        *memo = Some((Arc::downgrade(bytes), digest));
        digest
    })
}

impl RenderKey {
    /// The key for a render of `page_index` at `raster_scale`, with these
    /// annotation and layer settings.
    ///
    /// **The one place a key is computed from parts.** The shell calls it to
    /// ask what it wants; [`Self::of`] calls it to say what a request is.
    /// Two constructors doing the same arithmetic is how the two sides of the
    /// staleness comparison drift.
    #[must_use]
    pub fn new(
        page_index: usize,
        raster_scale: f32,
        annotations: bool,
        layers_generation: u64,
        stroke_display: pdfcer_render::font::StrokeDisplay,
    ) -> Self {
        Self {
            page_index,
            raster_scale_bits: raster_scale.to_bits(),
            annotations,
            layers_generation,
            stroke_display,
            region_bits: None,
            skip_tiny: false,
            overprint: true,
            fields: false,
            look: 0,
            separations: 0,
        }
    }

    /// Narrow this key to a **region** of the page.
    #[must_use]
    pub fn with_region(mut self, region: Option<pdfcer_model::page_tree::Rect>) -> Self {
        self.region_bits = region.map(|r| {
            [
                r.llx.to_bits(),
                r.lly.to_bits(),
                r.urx.to_bits(),
                r.ury.to_bits(),
            ]
        });
        self
    }

    /// Mark this key as drawn with tiny details skipped, or not.
    #[must_use]
    pub fn with_tiny_details_skipped(mut self, skip: bool) -> Self {
        self.skip_tiny = skip;
        self
    }

    /// Mark this key as drawn with overprint simulated, or not.
    #[must_use]
    pub fn with_overprint(mut self, simulated: bool) -> Self {
        self.overprint = simulated;
        self
    }

    /// Mark this key as drawn with fillable fields tinted, or not.
    #[must_use]
    pub fn with_fields_highlighted(mut self, tinted: bool) -> Self {
        self.fields = tinted;
        self
    }

    /// Whether this key was drawn with fillable fields tinted.
    #[must_use]
    pub fn fields_highlighted(&self) -> bool {
        self.fields
    }

    /// Mark this key as drawn with `states` (the widget under the pointer in
    /// its rollover or down look), or none.
    #[must_use]
    pub fn with_look(mut self, states: &[(ObjId, AppearanceKind)]) -> Self {
        self.look = look_bits(states);
        self
    }

    /// The widget look this key was drawn with, as [`look_bits`].
    #[must_use]
    pub fn look(&self) -> u64 {
        self.look
    }

    /// Mark this key as drawn under `preview`.
    #[must_use]
    pub fn with_separations(mut self, preview: Option<&pdfcer_render::SeparationPreview>) -> Self {
        self.separations = separation_bits(preview);
        self
    }

    /// Whether this key was drawn under `preview` — so a texture's ink list
    /// describes the preview the operator has set now.
    #[must_use]
    pub fn drawn_under(&self, preview: Option<&pdfcer_render::SeparationPreview>) -> bool {
        self.separations == separation_bits(preview)
    }

    /// Whether two keys describe the **same part of the page**.
    #[must_use]
    pub fn same_region(&self, other: &Self) -> bool {
        self.region_bits == other.region_bits
    }

    /// The page-space rectangle this raster was **asked for**, or `None` if it
    /// is a whole-page raster. The picture itself covers [`Self::drawn_region`].
    #[must_use]
    pub fn region(&self) -> Option<pdfcer_model::page_tree::Rect> {
        self.region_bits.map(|b| pdfcer_model::page_tree::Rect {
            llx: f64::from_bits(b[0]),
            lly: f64::from_bits(b[1]),
            urx: f64::from_bits(b[2]),
            ury: f64::from_bits(b[3]),
        })
    }

    /// Which page this is a render of.
    #[must_use]
    pub fn page(&self) -> usize {
        self.page_index
    }

    /// The inputs whose change must re-rasterize **immediately**.
    #[must_use]
    pub fn discrete_inputs(
        &self,
    ) -> (
        usize,
        bool,
        u64,
        pdfcer_render::font::StrokeDisplay,
        bool,
        bool,
        bool,
        u64,
        u64,
    ) {
        (
            self.page_index,
            self.annotations,
            self.layers_generation,
            // Discrete, not debounced: `view.line_weights` is a button press,
            // so there is no intermediate value on the way to the one the
            // operator wanted and nothing to wait out. Waiting would make the
            // toggle feel broken for `ZOOM_SETTLE` milliseconds, which for a
            // control whose whole complaint history is "it never worked" is the
            // worst available latency.
            self.stroke_display,
            self.skip_tiny,
            self.overprint,
            self.fields,
            self.look,
            self.separations,
        )
    }

    /// The one input that is **debounced** rather than committed at once.
    #[must_use]
    pub fn scale_bits(&self) -> u32 {
        self.raster_scale_bits
    }

    /// The raster scale this key names, as the number it was built from.
    #[must_use]
    pub fn raster_scale(&self) -> f32 {
        f32::from_bits(self.raster_scale_bits)
    }

    /// The rectangle this key's picture covers on `page`, in PDF user space:
    /// [`Self::region`] grown to the whole pixels the engine drew. `None` for
    /// a whole-page picture. This is where the picture is placed; `region` is
    /// the identity it was asked for under.
    #[must_use]
    pub fn drawn_region(
        &self,
        page: &pdfcer_model::page_tree::Page,
    ) -> Option<pdfcer_model::page_tree::Rect> {
        self.region()
            .map(|r| crate::rasterregion::rasterised_region(page, self.raster_scale(), r))
    }

    /// The key `request` describes.
    pub fn of(request: &RenderRequest) -> Self {
        Self::new(
            request.page_index,
            request.raster_scale,
            request.annotations,
            request.layers_generation,
            request.stroke_display,
        )
        .with_region(request.region)
        .with_tiny_details_skipped(request.subpixel_culling)
        .with_overprint(request.overprint.simulates())
        .with_fields_highlighted(request.field_highlight.is_some())
        .with_look(&request.appearance_states)
        .with_separations(request.separations.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::separation_bits;
    use pdfcer_render::{SeparationPreview, SoftProof};

    fn proof() -> SoftProof {
        SoftProof::from_bytes(&include_bytes!("../../../../fixtures/output-preview.icc")[..])
            .expect("the fixture is a CMYK output profile")
    }

    #[test]
    fn a_soft_proof_changes_the_key() {
        let plain = SeparationPreview::new();
        let proofed = plain.clone().with_soft_proof(Some(proof()));
        assert_ne!(
            separation_bits(Some(&plain)),
            separation_bits(Some(&proofed))
        );
    }

    /// The picture is placed where the engine drew it, not where it was asked
    /// to draw, and the key's identity stays the asked rectangle.
    #[test]
    fn the_drawn_region_covers_whole_pixels_and_the_identity_does_not_move() {
        use crate::opendoc::fixtures::{FOUR_PAGES, open_fixture};
        use pdfcer_model::page_tree::Rect;
        let page = open_fixture(FOUR_PAGES).pages[0].clone();
        let asked = Rect::from_corners(100.043, 200.071, 180.022, 255.018);
        let key =
            super::RenderKey::new(0, 10.0, true, 0, pdfcer_render::font::StrokeDisplay::Actual)
                .with_region(Some(asked));
        let drawn = key.drawn_region(&page).expect("a region picture");
        assert_eq!(key.region(), Some(asked));
        for (got, want) in [
            (drawn.llx, 100.0),
            (drawn.lly, 200.0),
            (drawn.urx, 180.1),
            (drawn.ury, 255.1),
        ] {
            assert!((got - want).abs() < 1e-3, "drawn at {drawn:?}");
        }
    }

    #[test]
    fn each_proof_switch_changes_the_key() {
        let at = |paper, black| {
            let p = proof().with_paper_colour(paper).with_black_ink(black);
            separation_bits(Some(&SeparationPreview::new().with_soft_proof(Some(p))))
        };
        assert_ne!(at(false, false), at(false, true));
        assert_ne!(at(false, false), at(true, false));
    }

    #[test]
    fn equal_profiles_in_two_allocations_give_one_key() {
        let a = SeparationPreview::new().with_soft_proof(Some(proof()));
        let b = SeparationPreview::new().with_soft_proof(Some(proof()));
        assert_eq!(separation_bits(Some(&a)), separation_bits(Some(&b)));
    }
}
