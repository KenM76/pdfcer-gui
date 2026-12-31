//! # `pdfcer_gui_textprops::refusedchar` — the refusal, the character it names,
//! and the face that can type it
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textprops/refusedchar.md`.

use std::cell::RefCell;

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::panels::face as t;
use pdfcer_gui_properties::face::shorten;
use pdfcer_gui_textedit::textstyle::StyleChange;

/// The block itself, published on the frames it draws.
pub const REGION: &str = "properties.refusedchar"; // ui-text-exempt: trace region name, never displayed

/// The chooser's combo — the control that opens the face list.
pub const FACE_REGION: &str = "properties.refusedchar.face"; // ui-text-exempt: trace region name, never displayed

/// The rule-4 disclosure, drawn above the chooser.
pub const DISCLOSURE_REGION: &str = "properties.refusedchar.disclosure"; // ui-text-exempt: trace region name, never displayed

/// What the engine refused, and what pdfcer did about it.
///
/// `character` and `base_font` are the engine's own — `Refusal::character` and
/// `Refusal::base_font`, read verbatim. Nothing here re-derives either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedCharacter {
    /// The page the refused edit named.
    page: usize,
    /// The run the caret was pinned in.
    run: usize,
    /// **The character the engine could not encode.** `Refusal::character`.
    character: char,
    /// The `/BaseFont` the edit was refused against, subset tag and all.
    /// `Refusal::base_font`.
    base_font: String,
    /// The font maps the character from two codes, rather than lacking it.
    two_ways: bool,
    /// **The words the operator typed, which the refusal threw away.**
    typed: Option<pdfcer_gui_textedit::Committing>,
}

thread_local! {
    /// The refusal waiting to be adopted by the panel, written by the
    /// dispatcher and taken by the first body that draws after it.
    static PENDING: RefCell<Option<RefusedCharacter>> = const { RefCell::new(None) };
}

/// **Record that an edit was refused because the run's font has no code for one
/// character** — the one entry point, called from
/// `pdfcer-gui`'s `pdfcer_gui_decline::textedit::record_edit_text_refusal`.
pub fn record(
    page: usize,
    run: usize,
    character: char,
    base_font: String,
    two_ways: bool,
    typed: Option<pdfcer_gui_textedit::Committing>,
) {
    PENDING.with_borrow_mut(|slot| {
        *slot = Some(RefusedCharacter {
            page,
            run,
            character,
            base_font,
            two_ways,
            typed,
        });
    });
}

/// **Drop a refusal that has not been adopted yet**, called by
/// `PanelsState::forget_document`.
pub fn forget_document() {
    PENDING.with_borrow_mut(|slot| *slot = None);
}

/// The panel-side state: which refusal is live, the revision it was live for,
/// and whether the operator has taken the offer.
#[derive(Default)]
pub struct RefusedCharUi {
    /// The refusal being reported, or `None` when there is nothing to say.
    shown: Option<RefusedCharacter>,
    /// The `doc.edit_epoch` [`Self::shown`] was adopted at, or last advanced to.
    epoch: u64,
    /// The face the operator picked **from this block**, held from the frame
    /// they clicked until the edit lands.
    ///
    /// It is what tells the *offer's* retirement from the *swap's*. Both look
    /// identical from the outside — the epoch moved — and only this block knows
    /// which of the two it caused.
    taken: Option<String>,
    /// The face now in force, once the swap has landed. `Some` is the `Swapped`
    /// state; see the module header's table.
    swapped_to: Option<String>,
    /// **Whether the operator's own edit has been re-applied since the swap.**
    ///
    /// The one bit that tells the `Swapped` state from the `Blocked` one,
    /// and it does so **without reading the engine's refusal**. The retype is
    /// raised on the frame the swap is detected; from the next frame on there
    /// are only two possibilities, and `advance` has already sorted them: if the
    /// retype landed, the epoch moved a second time with nothing `taken`, the
    /// block cleared, and this state does not exist. So a block that is still
    /// drawing with this set is a block whose retype was refused — arithmetic
    /// over `doc.edit_epoch`, not a `Display` string matched against a substring.
    retried: bool,
    /// The `(page, run, epoch)` [`Self::faces`] was read at.
    ///
    /// The stamp is not an optimisation here, it is the difference between a
    /// usable application and an unusable one. Filling the list costs
    /// `pin::inspect` plus `preview_font_resources` — **392 ms** for the first
    /// alone on the operator's benchmark sheet — and a block that re-read it
    /// every frame would hold the whole program under three frames a second for
    /// as long as the refusal was on screen.
    faces_stamp: Option<(usize, usize, u64)>,
    /// The faces `set_font` would accept for this run, plus the fourteen pdfcer
    /// would author. [`pdfcer_gui_properties::face::choices`] builds it; nothing here filters it.
    faces: Vec<pdfcer_gui_properties::face::FaceChoice>,
}

impl RefusedCharUi {
    /// The refused character the offer is about, if one is live.
    #[must_use]
    pub fn showing(&self) -> Option<char> {
        self.shown.as_ref().map(|r| r.character)
    }

    /// Advance the state machine for this frame, and answer what to draw.
    ///
    fn advance(&mut self, epoch: u64) -> bool {
        if let Some(next) = PENDING.with_borrow_mut(Option::take) {
            self.shown = Some(next);
            self.epoch = epoch;
            self.taken = None;
            self.swapped_to = None;
            self.retried = false;
            self.faces_stamp = None;
            return true;
        }
        if self.shown.is_none() {
            return false;
        }
        if self.epoch == epoch {
            return true;
        }
        // The document changed under a live block. Exactly one such change is
        // ours — the face swap this block offered — and every other one ends the
        // report, because a refusal two gestures ago is not a fact about what
        // the operator just did.
        match self.taken.take() {
            Some(face) => {
                self.epoch = epoch;
                self.swapped_to = Some(face);
                true
            }
            None => {
                self.clear();
                false
            }
        }
    }

    /// Forget the whole report.
    fn clear(&mut self) {
        self.shown = None;
        self.taken = None;
        self.swapped_to = None;
        self.retried = false;
        self.faces_stamp = None;
        self.faces.clear();
    }
}

/// Draw the offer, and say whether it drew.
pub fn section(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    state: &mut RefusedCharUi,
    actions: &mut Vec<Action>,
) -> bool {
    if !state.advance(doc.edit_epoch) {
        return false;
    }
    let Some(refused) = state.shown.clone() else {
        return false;
    };
    let font = shorten(&refused.base_font).to_owned();

    ui.label(t::refused_char_heading());
    pdfcer_gui_foundation::diag::ui_rect_visible(REGION, ui.min_rect(), ui.clip_rect());

    // The face list is filled before the trace: on the adopting frame a trace
    // written first would report `faces=0`, the same line a build whose
    // pre-flight returned nothing prints on every frame.
    if state.swapped_to.is_none() {
        sync_faces(doc, state, &refused);
    }
    trace(state, &refused, &font);

    if let Some(face) = state.swapped_to.clone() {
        swapped(ui, state, &refused, &face, actions);
    } else {
        offer(ui, doc, state, &refused, &font, actions);
    }
    ui.separator();
    true
}

/// The trace line: the harness cannot read rendered text, so this says what the
/// block drew about. `state` is `offer`, `swapped` (the face landed and the
/// edit was re-raised) or `blocked` (a later frame with the block still
/// drawing: the retype was refused, see [`RefusedCharUi::retried`]).
fn trace(state: &RefusedCharUi, refused: &RefusedCharacter, font: &str) {
    pdfcer_gui_foundation::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!(
            "refused-char page={} run={} character={:?} font={font} faces={} state={} two_ways={}",
            refused.page,
            refused.run,
            refused.character,
            state.faces.len(),
            match (state.swapped_to.is_some(), state.retried) {
                (true, true) => "blocked",
                (true, false) => "swapped",
                (false, _) => "offer",
            },
            u8::from(refused.two_ways)
        )
    });
}

/// After the face changed: no chooser, only the one thing left to do.
fn swapped(
    ui: &mut egui::Ui,
    state: &mut RefusedCharUi,
    refused: &RefusedCharacter,
    face: &str,
    actions: &mut Vec<Action>,
) {
    // No carried words: nothing to put back, so the operator types it again.
    // It does not enter the retry states, which would claim a refused retype
    // that was never made.
    let Some(typed) = refused.typed.clone() else {
        ui.label(t::refused_char_swapped_type_again(refused.character, face));
        return;
    };
    if state.retried {
        ui.label(t::refused_char_blocked(refused.character, face));
        return;
    }
    ui.label(t::refused_char_swapped(refused.character, face));
    // The offer finishes the job (O141): the typed edit is re-raised as the
    // same `Action::CommitTextEdit` `Ctrl+Enter` raises, so the plan re-derives
    // the pin from the page as it is now (`DEFECTS.md` D4b). `retried` is set
    // with it: from the next frame on, a block still drawing is a refused
    // retype.
    state.retried = true;
    actions.push(Action::CommitTextEdit {
        page: typed.page,
        run: typed.run,
        original: typed.original,
        replacement: typed.replacement,
        reface: None,
        workarounds: false,
    });
}

/// The refusal named, the rule-4 disclosure, and the face chooser; or, when
/// no standard-14 face can encode the character, the sentence saying so (R9).
fn offer(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    state: &mut RefusedCharUi,
    refused: &RefusedCharacter,
    font: &str,
    actions: &mut Vec<Action>,
) {
    ui.label(if refused.two_ways {
        t::refused_char_drawn_two_ways(refused.character, font)
    } else {
        t::refused_char_named(refused.character, font)
    });
    // Every listed face is coverage-tested against the character, so an empty
    // list means none can take it: an instruction to pick one would be one the
    // operator cannot follow.
    if !state
        .faces
        .iter()
        .any(|f| f.origin == pdfcer_gui_properties::face::FaceOrigin::PdfcerWouldAdd)
    {
        let dead = ui
            .label(egui::RichText::new(t::refused_char_no_face(refused.character)).small())
            .rect;
        pdfcer_gui_foundation::diag::ui_rect_visible(DISCLOSURE_REGION, dead, ui.clip_rect());
        installed_letter(ui, doc, refused, actions);
        return;
    }
    // Rule 4's off-canvas report, above the control it qualifies and always
    // drawn: here the fourteen are the answer in every case.
    let note = ui.label(egui::RichText::new(t::face_addable_disclosure()).small());
    pdfcer_gui_foundation::diag::ui_rect_visible(DISCLOSURE_REGION, note.rect, ui.clip_rect());

    ui.label(t::refused_char_offer(refused.character));
    let mut chosen = None;
    let combo = egui::ComboBox::from_id_salt("properties-refusedchar-face")
        .selected_text(font.to_owned())
        .show_ui(ui, |ui| {
            // The same popup body every other font surface draws.
            chosen = pdfcer_gui_properties::face::popup_body(ui, FACE_REGION, &state.faces, font);
        });
    pdfcer_gui_foundation::diag::ui_rect_visible(FACE_REGION, combo.response.rect, ui.clip_rect());

    if let Some(selector) = chosen {
        // The run the refusal named, not the selection: the caret is gone by
        // the time this block draws.
        state.taken = Some(shorten(&selector).to_owned());
        actions.push(Action::TextStyle {
            page: refused.page,
            runs: vec![refused.run],
            change: StyleChange::Face(selector),
        });
    }
    installed_letter(ui, doc, refused, actions);
}

/// The installed-font offer, for a letter refused at the keystroke only: a
/// commit-time refusal has no live draft to type it into.
fn installed_letter(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    refused: &RefusedCharacter,
    actions: &mut Vec<Action>,
) {
    if refused.typed.is_none() {
        super::installedletter::offer(
            ui,
            doc,
            refused.page,
            refused.run,
            refused.character,
            actions,
        );
    }
}

/// Fill [`RefusedCharUi::faces`] when the stamp has moved, and otherwise keep
/// what is there.
fn sync_faces(doc: &OpenDoc, state: &mut RefusedCharUi, refused: &RefusedCharacter) {
    let stamp = (refused.page, refused.run, doc.edit_epoch);
    if state.faces_stamp == Some(stamp) {
        return;
    }
    state.faces_stamp = Some(stamp);
    state.faces = pdfcer_gui_textedit::pin::inspect(doc, refused.page, refused.run)
        .and_then(|read| {
            // THE REFUSED CHARACTER IS THE CANDIDATE.
            //
            // This surface exists to answer one question: *"this character will
            // not go in; which face WILL take it?"* Coverage-testing the run's
            // EXISTING characters answers a different one, and answers it
            // confidently — every face that can hold the words already there,
            // including the ones that cannot hold the character the operator is
            // trying to type.
            //
            // ⇒ So the offer carries no caveat about untested rows: there are
            // none to admit to. Every row here has been tested against the
            // character it is being offered for.
            pdfcer_gui_textedit::pin::font_preflight(
                doc,
                refused.page,
                &read,
                Some(&refused.character.to_string()),
            )
        })
        .as_ref()
        .map_or_else(Vec::new, |preflight| {
            pdfcer_gui_properties::face::choices(Some(preflight))
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words the operator typed, as `plan` would have recorded them for the
    /// refusal [`refusal`] describes.
    fn typed() -> pdfcer_gui_textedit::Committing {
        pdfcer_gui_textedit::Committing {
            page: 1,
            run: 4,
            original: "Interior Door".to_owned(),
            replacement: "Interior Door €".to_owned(),
        }
    }

    /// The fixture's one font, as the engine spells it in its own refusal.
    ///
    /// A constant rather than two string literals, because the name carries the
    /// engine's pre-rename resource prefix and each literal would need its own
    /// exemption marker on `tools/gates/check-old-name-absent.sh`. One marked
    /// line is better than several, and the gate's own guidance is that a
    /// reference which cannot be explained in one sentence is a miss.
    const FIXTURE_FONT: &str = "SUBSET+pdfceSubsetDemo"; // old-name-exempt: a PDF resource / BaseFont name the ENGINE writes into the file, quoted verbatim from its own output. It is data in the file format, not prose about this project, and the engine deliberately stopped the rename at that boundary because changing it would alter the bytes of every document pdfcer has ever produced. Same ruling as O141's.

    fn refusal() -> RefusedCharacter {
        RefusedCharacter {
            page: 1,
            run: 4,
            character: '€',
            base_font: "AAAAAA+Arimo-Bold".to_owned(),
            two_ways: false,
            typed: Some(typed()),
        }
    }

    /// Clear the thread-local between cases, so one test's leftover is never
    /// another's subject.
    fn drain() {
        PENDING.with_borrow_mut(|slot| *slot = None);
    }

    /// **A recorded refusal is adopted once and stamped against the
    /// revision on screen.**
    #[test]
    fn a_recorded_refusal_is_adopted_exactly_once() {
        drain();
        record(
            1,
            4,
            '€',
            "AAAAAA+Arimo-Bold".to_owned(),
            false,
            Some(typed()),
        );
        let mut ui = RefusedCharUi::default();
        assert!(ui.advance(7), "the refusal must be adopted");
        assert_eq!(ui.shown, Some(refusal()));
        assert_eq!(ui.epoch, 7);
        assert!(
            PENDING.with_borrow(Option::is_none),
            "the slot must be emptied, or the next edit re-adopts it"
        );
    }

    /// **An edit the operator makes INSTEAD of taking the offer ends the
    /// offer.**
    #[test]
    fn an_unrelated_edit_retires_the_offer() {
        drain();
        record(
            1,
            4,
            '€',
            "AAAAAA+Arimo-Bold".to_owned(),
            false,
            Some(typed()),
        );
        let mut ui = RefusedCharUi::default();
        assert!(ui.advance(7));
        assert!(!ui.advance(8), "the epoch moved and nothing here caused it");
        assert_eq!(ui.shown, None);
    }

    /// **Taking the offer moves to the follow-up rather than retiring**,
    /// and this is the transition the whole route rests on.
    #[test]
    fn taking_the_offer_leaves_the_follow_up_behind() {
        drain();
        record(
            1,
            4,
            '€',
            "AAAAAA+Arimo-Bold".to_owned(),
            false,
            Some(typed()),
        );
        let mut ui = RefusedCharUi::default();
        assert!(ui.advance(7));
        ui.taken = Some("Helvetica-Bold".to_owned());
        assert!(ui.advance(8), "the swap must leave the block on screen");
        assert_eq!(ui.swapped_to.as_deref(), Some("Helvetica-Bold"));
        assert_eq!(ui.epoch, 8);
        assert!(
            ui.taken.is_none(),
            "the swap is consumed, so the NEXT edit retires the block"
        );
    }

    /// **And the successful re-type retires it** — the second half of the
    /// same property, and the one that gives the block dynamic range.
    #[test]
    fn the_edit_that_lands_retires_the_follow_up() {
        drain();
        record(
            1,
            4,
            '€',
            "AAAAAA+Arimo-Bold".to_owned(),
            false,
            Some(typed()),
        );
        let mut ui = RefusedCharUi::default();
        assert!(ui.advance(7));
        ui.taken = Some("Helvetica-Bold".to_owned());
        assert!(ui.advance(8));
        assert!(
            !ui.advance(9),
            "the character went in; there is nothing left to say"
        );
        assert_eq!(ui.shown, None);
        assert_eq!(ui.swapped_to, None);
    }

    /// **A second refusal replaces the first**, rather than queuing behind it.
    #[test]
    fn a_second_refusal_replaces_the_first() {
        drain();
        record(
            1,
            4,
            '€',
            "AAAAAA+Arimo-Bold".to_owned(),
            false,
            Some(typed()),
        );
        let mut ui = RefusedCharUi::default();
        assert!(ui.advance(7));
        record(2, 9, 'q', "AAAAAA+Arimo-Bold".to_owned(), false, None);
        assert!(ui.advance(7));
        let shown = ui.shown.clone().expect("the second refusal is live");
        assert_eq!(shown.character, 'q');
        assert_eq!((shown.page, shown.run), (2, 9));
        assert!(
            ui.faces_stamp.is_none(),
            "the face list belongs to the run it was read for, and this is a different run"
        );
    }

    /// **Nothing recorded, nothing drawn.** R9 and [`pdfcer_gui_properties::disclose`]'s rule:
    /// no heading, no empty state, no region.
    #[test]
    fn nothing_is_shown_when_nothing_was_refused() {
        drain();
        let mut ui = RefusedCharUi::default();
        assert!(!ui.advance(0));
        assert!(!ui.advance(1));
    }

    /// **THE WHOLE CHAIN, DRAWN** — the refusal recorded, the panel run for
    /// real, and a face that can type the character offered at the end of it.
    #[test]
    fn the_offer_reaches_the_panel_and_carries_faces_the_page_does_not_have() {
        drain();
        let doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("subset-font-floor.pdf");
        let mut state = RefusedCharUi::default();
        let mut actions = Vec::new();
        // The refusal the engine raises for this exact fixture, measured with
        // `pdfcer.exe` before this test was written and recorded in
        // `fixtures/subset-font-floor.PROVENANCE.md`: `R-INV-1 (embedded-subset
        // floor): character U+0071 'q' … which font [`FIXTURE_FONT`] (an
        // embedded SUBSET) does not already carry on this page`.
        record(0, 0, 'q', FIXTURE_FONT.to_owned(), false, None);

        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 900.0),
            )),
            ..Default::default()
        };
        for _ in 0..2 {
            let _ = ctx.run_ui(input.clone(), |ui| {
                let _ = section(ui, &doc, &mut state, &mut actions);
            });
        }

        let ui = &mut state;
        let shown = ui
            .shown
            .clone()
            .expect("the section drew and did not adopt the refusal");
        assert_eq!(shown.character, 'q');
        assert!(
            !ui.faces.is_empty(),
            "the offer named the character and had no face to offer, so the route ends in a \
             sentence: `sync_faces` asked `preview_font_resources` and got nothing"
        );
        let addable: Vec<&str> = ui
            .faces
            .iter()
            .filter(|face| face.origin == pdfcer_gui_properties::face::FaceOrigin::PdfcerWouldAdd)
            .map(|face| face.label.as_str())
            .collect();
        assert!(
            addable.len() >= 12,
            "the offer holds {} face(s) pdfcer would ADD, and this page carries none of \
             the standard fourteen — so a list built from the page's own resources is a list \
             whose every row already refused this character. Rows: {:?}",
            addable.len(),
            ui.faces
        );

        // **12, NOT 14 — and the two that are missing are the point of the
        // bound rather than a shortfall in it.**
        //
        // `panels::properties::face::choices` reads the engine's `standard_14`
        // survey, so a face whose own encoding cannot hold the character never
        // reaches the list. A `>= 14` bound here would assert the opposite.
        //
        // ⇒ `Symbol` and `ZapfDingbats` carry built-in font-specific encodings
        // that map codes to symbol glyphs; **neither can hold a `q`**. Offering
        // them here was offering the operator a fix that would refuse — on the
        // one surface whose entire job is *"this character will not go in; here
        // is a face that will"*. That is the O141 surface, and a wrong row on it
        // is worse than a short list.
        //
        // ⚠ Asserted by NAME, not by an exact count. `assert_eq!(len, 12)`
        // would catch the same regression today and would break for the wrong
        // reason the day the standard 14 gains a member — and it would not say
        // which face came back.
        for cannot_hold_a_q in ["Symbol", "ZapfDingbats"] {
            assert!(
                !addable.contains(&cannot_hold_a_q),
                "{cannot_hold_a_q} cannot encode {:?} under its built-in font-specific encoding, \
                 so `set_font` would refuse it — offering it on the very panel that exists to \
                 name a face that WORKS is the defect this surface is about. Offered: {addable:?}",
                shown.character
            );
        }
    }

    /// **THE OFFER IS TESTED AGAINST THE CHARACTER THAT WAS REFUSED, NOT
    /// AGAINST THE WORDS ALREADY IN THE RUN.**
    #[test]
    fn the_offer_is_coverage_tested_for_the_refused_character_not_the_runs_own_text() {
        drain();
        let doc = pdfcer_gui_base::opendoc::fixtures::open_local_fixture("subset-font-floor.pdf");
        let mut state = RefusedCharUi::default();
        let mut actions = Vec::new();

        // Same run, same fixture, same route as the sibling test — only the
        // character differs, which is what makes the comparison meaningful.
        record(0, 0, '中', FIXTURE_FONT.to_owned(), false, None);

        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 900.0),
            )),
            ..Default::default()
        };
        for _ in 0..2 {
            let _ = ctx.run_ui(input.clone(), |ui| {
                let _ = section(ui, &doc, &mut state, &mut actions);
            });
        }

        let ui = &mut state;
        let shown = ui
            .shown
            .clone()
            .expect("the panel must adopt the refusal exactly as it does for 'q'");
        assert_eq!(shown.character, '中');

        let addable: Vec<&str> = ui
            .faces
            .iter()
            .filter(|face| face.origin == pdfcer_gui_properties::face::FaceOrigin::PdfcerWouldAdd)
            .map(|face| face.label.as_str())
            .collect();

        assert!(
            addable.is_empty(),
            "no face pdfcer can author encodes {:?}, so every one of these rows would refuse if \
             the operator pressed it. A non-empty list here means `sync_faces` is still asking \
             the pre-flight about the RUN'S OWN characters — the `candidate` argument is not \
             reaching `preview_font_resources_for`. Offered: {addable:?}",
            shown.character
        );
    }

    /// **Taking the offer swaps the face AND re-applies the operator's own
    /// edit** — O141's second half, asserted without a frame.
    #[test]
    fn taking_the_offer_re_applies_the_edit_the_operator_already_typed() {
        drain();
        // The document is opened FIRST and its own `edit_epoch` drives the
        // state machine, because `section` re-runs `advance` against that field.
        // A test that stepped the epoch with numbers of its own would have the
        // block retired on the frame it drew, which is not the state under test.
        let mut doc =
            pdfcer_gui_base::opendoc::fixtures::open_local_fixture("subset-font-floor.pdf");
        let mut ui = RefusedCharUi::default();
        PENDING.with_borrow_mut(|slot| *slot = Some(refusal()));
        assert!(ui.advance(doc.edit_epoch), "the refusal is adopted");
        // The operator picks a face. `section` does this inside the popup's
        // caller; here it is the one line of it that matters to the transition.
        ui.taken = Some("Helvetica-Bold".to_owned());

        // The swap lands: one edit-epoch step, caused by this block.
        doc.edit_epoch += 1;
        assert!(
            ui.advance(doc.edit_epoch),
            "the block survives the swap it asked for"
        );
        assert_eq!(ui.swapped_to.as_deref(), Some("Helvetica-Bold"));
        assert!(
            !ui.retried,
            "nothing has been re-applied yet — `section` raises it on the frame it \
             draws the swapped sentence, and a state that claimed otherwise before \
             drawing would skip the retype entirely"
        );

        let mut actions = Vec::new();
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 900.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |egui_ui| {
            section(egui_ui, &doc, &mut ui, &mut actions);
        });

        assert!(
            ui.retried,
            "the block has done everything it can and must say so"
        );
        let typed = typed();
        let raised = actions
            .iter()
            .find_map(|a| match a {
                Action::CommitTextEdit {
                    page,
                    run,
                    original,
                    replacement,
                    ..
                } => Some((*page, *run, original.clone(), replacement.clone())),
                _ => None,
            })
            .expect(
                "★★★ THE OFFER DID NOT FINISH THE JOB: the face was swapped and no \
                 `Action::CommitTextEdit` was raised, so the operator's edit was thrown \
                 away by the refusal and never put back",
            );
        assert_eq!(raised.0, typed.page);
        assert_eq!(raised.1, typed.run);
        assert_eq!(raised.2, typed.original, "the `find` operand");
        assert_eq!(
            raised.3, typed.replacement,
            "★ THE OPERAND THAT EXISTS NOWHERE ELSE — what he typed, not what the page \
             already says"
        );
    }

    /// **A refusal that arrived without the operator's words still swaps the
    /// face, and still leaves the block able to move on.**
    #[test]
    fn a_refusal_with_no_carried_words_still_leaves_the_swapped_state() {
        drain();
        let mut doc =
            pdfcer_gui_base::opendoc::fixtures::open_local_fixture("subset-font-floor.pdf");
        let mut ui = RefusedCharUi::default();
        PENDING.with_borrow_mut(|slot| {
            *slot = Some(RefusedCharacter {
                typed: None,
                ..refusal()
            });
        });
        assert!(ui.advance(doc.edit_epoch));
        ui.taken = Some("Helvetica".to_owned());
        doc.edit_epoch += 1;
        assert!(ui.advance(doc.edit_epoch));

        let mut actions = Vec::new();
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360.0, 900.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |egui_ui| {
            section(egui_ui, &doc, &mut ui, &mut actions);
        });

        assert!(
            !ui.retried,
            "with nothing to retype the block must NOT enter the retry states: \
             `retried` set with no action sent makes the next frame report an engine \
             refusal of a retype that was never made"
        );
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::CommitTextEdit { .. })),
            "and it must NOT invent words to retype: a rebuilt replacement would be the \
             page's own text, so the 'retype' would land the ORIGINAL and report success"
        );
    }

    /// **The three regions are distinct and none of them is another
    /// surface's.**
    #[test]
    fn the_regions_name_this_block_and_not_the_text_section() {
        assert_eq!(REGION, "properties.refusedchar");
        assert!(FACE_REGION.starts_with(REGION));
        assert!(DISCLOSURE_REGION.starts_with(REGION));
        assert_ne!(FACE_REGION, crate::selected::FACE_REGION);
        assert!(!FACE_REGION.starts_with("properties.text"));
    }
}
