//! # `viewer::seed` — what the opening preferences and View ▸ Display set on a view
//!
//! Design and rationale for the chrome toggles: `docs/modules/pdfcer-gui-prefs/viewchrome.md`.

use pdfcer_gui_prefs::viewchrome::ViewChrome;

impl super::ViewState {
    /// **Apply the opening preferences to a freshly assembled self.** Rulers
    /// and grid follow the preference; guides are OR-ed so a document's
    /// remembered guides survive a preference that hides them.
    pub fn seed_from_prefs(&mut self, prefs: &pdfcer_gui_prefs::prefs::Prefs) {
        let (fit, zoom) = prefs.opening_fit.to_view();
        self.fit = fit;
        self.zoom = zoom;
        self.rulers = prefs.chrome.rulers;
        self.grid = prefs.chrome.grid;
        self.guides = self.guides || prefs.chrome.guides;
    }

    /// Whether View ▸ Display piece `chrome` is on.
    #[must_use]
    pub fn chrome_on(&self, chrome: ViewChrome) -> bool {
        match chrome {
            ViewChrome::Rulers => self.rulers,
            ViewChrome::Grid => self.grid,
            ViewChrome::Guides => self.guides,
            ViewChrome::ShowPoints => self.show_points,
            ViewChrome::LineWeights => self.line_weights,
            ViewChrome::SkipTinyDetails => self.skip_tiny_details,
            ViewChrome::HighlightFields => self.highlight_fields,
            ViewChrome::OverprintPreview => self.overprint_preview,
            ViewChrome::PageBoxes => self.page_boxes,
            ViewChrome::OffPage => self.off_page,
            // The one variant whose field is not a `bool`. *Is the mode on?*
            // is `.is_some()`, and where the slider sits inside the mode is a
            // question this enum does not ask — `None` and `Some(0.0)` are
            // genuinely different states and the field's own note says why.
            ViewChrome::OcrLayer => self.ocr_overlay.is_some(),
        }
    }

    /// Turn View ▸ Display piece `chrome` on or off.
    pub fn set_chrome(&mut self, chrome: ViewChrome, on: bool) {
        match chrome {
            ViewChrome::Rulers => self.rulers = on,
            ViewChrome::Grid => self.grid = on,
            ViewChrome::Guides => self.guides = on,
            ViewChrome::ShowPoints => self.show_points = on,
            ViewChrome::LineWeights => self.line_weights = on,
            ViewChrome::SkipTinyDetails => self.skip_tiny_details = on,
            ViewChrome::HighlightFields => self.highlight_fields = on,
            ViewChrome::OverprintPreview => self.overprint_preview = on,
            ViewChrome::PageBoxes => self.page_boxes = on,
            ViewChrome::OffPage => self.off_page = on,
            // Turning it on lands the slider at the default rather than at
            // the position it last held, and that is deliberate: the previous
            // position may have been either stop, and arriving at a stop makes
            // the first gesture *find the slider* instead of *read the page*.
            // See `viewer::OCR_OVERLAY_DEFAULT`.
            ViewChrome::OcrLayer => {
                self.ocr_overlay = on.then_some(crate::viewer::OCR_OVERLAY_DEFAULT);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::viewer::ViewState;
    use pdfcer_gui_prefs::fit::FitMode;
    use pdfcer_gui_prefs::prefs::{OpeningFit, PageChrome, Prefs};

    /// **The shipped preferences change nothing about a freshly opened view.**
    #[test]
    fn seeding_from_the_shipped_preferences_changes_nothing() {
        let mut view = ViewState::default();
        view.seed_from_prefs(&Prefs::default());
        assert_eq!(
            view,
            ViewState::default(),
            "the shipped preferences moved a freshly opened view"
        );
    }

    /// Each opening fit reaches the view it names.
    #[test]
    fn the_opening_fit_reaches_the_view() {
        for (fit, expected) in [
            (OpeningFit::Page, FitMode::Page),
            (OpeningFit::Width, FitMode::Width),
            (OpeningFit::Height, FitMode::Height),
            (OpeningFit::ActualSize, FitMode::None),
        ] {
            let mut view = ViewState::default();
            let prefs = Prefs {
                opening_fit: fit,
                ..Prefs::default()
            };
            view.seed_from_prefs(&prefs);
            assert_eq!(view.fit, expected, "{fit:?}");
            assert!(view.zoom > 0.0, "{fit:?} seeded a zoom of {}", view.zoom);
        }
    }

    /// **A document's remembered guides survive a preference that hides them.**
    #[test]
    fn a_preference_that_hides_guides_does_not_hide_remembered_ones() {
        // What `OpenDoc::assemble` hands over for a document with saved guides.
        let mut view = ViewState {
            guides: true,
            ..ViewState::default()
        };
        let prefs = Prefs {
            chrome: PageChrome {
                guides: false,
                ..PageChrome::default()
            },
            ..Prefs::default()
        };
        view.seed_from_prefs(&prefs);
        assert!(
            view.guides,
            "a document's own remembered guides were hidden by a global default"
        );
    }

    /// …and rulers and grid do NOT get that treatment.
    #[test]
    fn rulers_and_grid_follow_the_preference_in_both_directions() {
        let mut view = ViewState {
            rulers: true,
            grid: true,
            ..ViewState::default()
        };
        view.seed_from_prefs(&Prefs::default());
        assert!(
            !view.rulers,
            "the rulers preference could not turn them off"
        );
        assert!(!view.grid, "the grid preference could not turn it off");
    }
}
