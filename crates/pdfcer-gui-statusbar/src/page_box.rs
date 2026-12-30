//! # `app::status::page_box` — page navigation, and the box you type into
//!
//!
//! - Everything left in the parent answers *"how is the bar laid out, and
//!   what does each group show?"* — a fixed row, a demoted narrator, and two
//!   clusters of stateless buttons that read `doc.view` and push an
//!   [`Action`].
//! - Everything here answers *"what did the operator mean by what they
//!   typed?"* — which is a different question with its own state
//!   ([`PageBox`]), its own vocabulary ([`PageCommit`], [`Note`]), its own
//!   pure decision function ([`resolve`]) and its own hazard (defect D1's
//!   keyboard guard). None of that is shared with anything left behind.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-statusbar/page_box.md`.

use egui::{Align, Id, Key, TextEdit};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::text::status as t;
use pdfcer_gui_icons::{self as icons, Icon};
use pdfcer_gui_prefs::prefs::WheelPaging;

/// How wide the editable page box is.
const PAGE_BOX_WIDTH_PTS: f32 = 44.0;

/// The most characters the page box will hold.
const PAGE_BOX_MAX_CHARS: usize = 9;

/// Named region: `⏴ ⟨n⟩ / ⟨N⟩ ⏵`, plus the clamp/reject note when there is
/// one.
const REGION_PAGE: &str = "status-group:page"; // ui-text-exempt: trace region name, never displayed

/// Named region: the editable box alone.
const REGION_PAGE_BOX: &str = "status-page-box"; // ui-text-exempt: trace region name, never displayed

/// The wheel-paging toggle, so a driven check can find it and assert that it
/// is absent under a continuous display mode as well as present under a
/// single-page one.
const REGION_WHEEL_PAGING: &str = "status-wheel-paging"; // ui-text-exempt: trace region name, never displayed

/// The page box's `egui` id.
pub const PAGE_BOX_ID: &str = "pdfcer-status-page-box"; // ui-text-exempt: widget id, never displayed

/// Where the draft text and the last commit's verdict are kept.
const PAGE_STATE_ID: &str = "pdfcer-status-page-state"; // ui-text-exempt: widget id, never displayed

/// Draw `⏴ ⟨n⟩ / ⟨N⟩ ⏵`, plus the last commit's note when there is one.
pub(super) fn group(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    wheel_paging: &mut WheelPaging,
    actions: &mut Vec<Action>,
) {
    let page_count = doc.pages.len();
    if page_count == 0 {
        return;
    }
    let current = doc.view.page_index;
    let state_id = Id::new(PAGE_STATE_ID);
    let mut state = ui
        .ctx()
        .data_mut(|d| d.get_temp::<PageBox>(state_id))
        .unwrap_or_default();

    // A clamp note describes where the LAST commit landed. The moment the
    // operator is looking at some other page it is describing history, and a
    // stale explanation beside a live control is worse than no explanation:
    // it attaches a reason to a page the operator reached by other means.
    //
    // Expressed as "the note is true while you are still where it put you"
    // rather than as a timer, which keeps it deterministic and testable.
    if let Some(Note::Clamped { landed, .. }) = state.note
        && landed != current
    {
        state.note = None;
    }

    let rect = ui
        .scope(|ui| {
            // The bar's right-hand cluster is laid out RIGHT-TO-LEFT (see
            // `super::show`), so the widget added first is drawn rightmost.
            // The screen reads `[note] ⏴ ⟨n⟩ / ⟨N⟩ ⏵`.
            if ui
                .add(icons::glyph(ui, Icon::ChevronRight))
                .on_hover_text(t::next_page_tooltip())
                .clicked()
            {
                actions.push(Action::NextPage);
            }
            let labels = doc.page_labels();
            let labels = labels.as_deref().map(Vec::as_slice);
            ui.label(match labels {
                Some(_) => t::page_of_total_labelled(current + 1, page_count),
                None => t::page_of_total(page_count),
            });
            field(ui, &mut state, current, labels, page_count, actions);
            if ui
                .add(icons::glyph(ui, Icon::ChevronLeft))
                .on_hover_text(t::prev_page_tooltip())
                .clicked()
            {
                actions.push(Action::PrevPage);
            }
            wheel_toggle(ui, doc, wheel_paging);
            // The note sits at the LEFT end of the group, next to ⏴, so that
            // appearing and disappearing pushes into the empty middle of the
            // bar rather than shifting the buttons the operator is clicking.
            if let Some(note) = state.note {
                let text = match note {
                    Note::Clamped { asked, landed } => {
                        t::page_clamped_note(asked, landed + 1, page_count)
                    }
                    Note::NotANumber if doc.page_labels().is_some() => {
                        t::page_rejected_note_labelled().to_owned()
                    }
                    Note::NotANumber => t::page_rejected_note().to_owned(),
                };
                ui.label(egui::RichText::new(text).small().weak());
            }
        })
        .response
        .rect;

    pdfcer_gui_base::diag::ui_rect(REGION_PAGE, rect);
    ui.ctx().data_mut(|d| d.insert_temp(state_id, state));
}

/// **What the wheel does on a single page**, offered where the operator is
/// already thinking about pages — `OPERATOR_REQUESTS.md` O30.
fn wheel_toggle(ui: &mut egui::Ui, doc: &OpenDoc, wheel_paging: &mut WheelPaging) {
    if doc.view.display.is_continuous() {
        return;
    }
    let flipping = wheel_paging.flips();
    let response = ui
        .selectable_label(flipping, t::wheel_flip_pages())
        .on_hover_text(t::wheel_flip_pages_tooltip());
    if response.clicked() {
        *wheel_paging = if flipping {
            WheelPaging::Scroll
        } else {
            WheelPaging::FlipPages
        };
    }
    pdfcer_gui_base::diag::ui_rect(REGION_WHEEL_PAGING, response.rect);
}

/// The editable field itself: draw it, and commit it when it is committed.
fn field(
    ui: &mut egui::Ui,
    state: &mut PageBox,
    current: usize,
    labels: Option<&[String]>,
    page_count: usize,
    actions: &mut Vec<Action>,
) {
    let id = Id::new(PAGE_BOX_ID);
    let mut text = state.draft.clone().unwrap_or_else(|| {
        labels
            .and_then(|l| l.get(current).cloned())
            .unwrap_or_else(|| t::page_number(current + 1))
    });

    // A real `egui::TextEdit`, with a stable explicit id — defect D1's
    // guard resolves the focused id and looks for a `TextEditState` under
    // it. See the module docs.
    let response = ui
        .add(
            // escape-disposition: not-content — a page number is navigation, not
            // the operator's work, so the branch below drops the draft.
            TextEdit::singleline(&mut text)
                .id(id)
                .desired_width(PAGE_BOX_WIDTH_PTS)
                .horizontal_align(Align::Center)
                .char_limit(PAGE_BOX_MAX_CHARS),
        )
        .on_hover_text(if labels.is_some() {
            t::page_box_tooltip_labelled()
        } else {
            t::page_box_tooltip()
        });
    pdfcer_gui_base::diag::ui_rect(REGION_PAGE_BOX, response.rect);

    if response.changed() {
        // A keystroke starts a NEW attempt, so the previous attempt's
        // verdict stops applying. Clearing it here — rather than on commit —
        // is what stops "Not a page number" sitting beside text the operator
        // has already corrected.
        state.draft = Some(text.clone());
        state.note = None;
    }

    // The commit gate. Everything above runs every frame; nothing below
    // runs until the operator has finished.
    if !response.lost_focus() {
        return;
    }

    if ui.input(|i| i.key_pressed(Key::Escape)) {
        state.draft = None;
        state.note = None;
        return;
    }

    match resolve_labelled(&text, labels, page_count) {
        PageCommit::Go(index) => {
            state.draft = None;
            state.note = None;
            actions.push(Action::GoToPage(index));
            pdfcer_gui_base::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "status-page-commit outcome=go asked={} index={index}",
                    index + 1
                )
            });
        }
        PageCommit::Clamped { asked, landed } => {
            state.draft = None;
            state.note = Some(Note::Clamped { asked, landed });
            actions.push(Action::GoToPage(landed));
            pdfcer_gui_base::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    "status-page-commit outcome=clamped asked={asked} index={landed} pages={page_count}"
                )
            });
        }
        PageCommit::NotANumber => {
            // The text is KEPT. See the module docs.
            state.draft = Some(text);
            state.note = Some(Note::NotANumber);
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "status-page-commit outcome=rejected".to_owned()
            });
        }
        PageCommit::Empty => {
            // An emptied box is not an error and not a request. Forgetting
            // the draft puts the current page back, which is the only
            // sentence a blank field could honestly be read as.
            state.draft = None;
            state.note = None;
        }
    }
}

// ---------------------------------------------------------------------------
// The box's state and its one decision
// ---------------------------------------------------------------------------

/// Everything the page box remembers between frames.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct PageBox {
    /// What the operator has typed and not yet successfully committed.
    ///
    /// `None` means "show the current page". A draft outlives a **failed**
    /// commit on purpose, and never outlives a successful one.
    draft: Option<String>,
    /// The last commit's verdict, when it was worth saying out loud.
    note: Option<Note>,
}

/// What the last commit did, when it did something the operator should be
/// told about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Note {
    /// The number was outside the document. `asked` is the 1-based number
    /// typed; `landed` is the **0-based** index it clamped to, so it can be
    /// compared directly against `view.page_index` to decide whether the
    /// note still describes where the operator is.
    Clamped { asked: usize, landed: usize },
    /// The text was not a page number at all.
    NotANumber,
}

/// What a committed string resolves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageCommit {
    /// Go to this 0-based page index.
    Go(usize),
    /// The number was out of range. Go to `landed` (0-based) and say so.
    Clamped { asked: usize, landed: usize },
    /// Not a page number. Change nothing, keep the text, say so.
    NotANumber,
    /// Nothing was typed. Change nothing, say nothing.
    Empty,
}

/// Decide what a committed page-box string means.
#[must_use]
/// [`resolve`], but a page's label goes to that page first: on a document
/// labelled i–iv then 1–, "3" is the page labelled 3, as a reader would mean.
fn resolve_labelled(text: &str, labels: Option<&[String]>, page_count: usize) -> PageCommit {
    let trimmed = text.trim();
    if let Some(index) = labels
        .filter(|_| !trimmed.is_empty())
        .and_then(|l| l.iter().position(|label| label == trimmed))
        .filter(|index| *index < page_count)
    {
        return PageCommit::Go(index);
    }
    resolve(text, page_count)
}

fn resolve(text: &str, page_count: usize) -> PageCommit {
    let trimmed = text.trim();
    if trimmed.is_empty() || page_count == 0 {
        return PageCommit::Empty;
    }
    let digits = trimmed.strip_prefix('+').unwrap_or(trimmed);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return PageCommit::NotANumber;
    }
    // Saturating rather than propagating the overflow: see the docs above.
    let asked: usize = digits.parse().unwrap_or(usize::MAX);
    if (1..=page_count).contains(&asked) {
        return PageCommit::Go(asked - 1);
    }
    PageCommit::Clamped {
        asked,
        landed: pdfcer_gui_base::viewer::clamp_page_index(asked.saturating_sub(1), page_count),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{frame, key_press, opened};
    use egui::{Context, Modifiers, RawInput};

    // =======================================================================
    // The commit decision — pure, so every property is pinned without a window
    // =======================================================================

    /// An in-range number goes exactly where it says.
    #[test]
    fn an_in_range_number_goes_to_that_page() {
        assert_eq!(resolve("1", 42), PageCommit::Go(0));
        assert_eq!(resolve("37", 42), PageCommit::Go(36));
        assert_eq!(resolve("42", 42), PageCommit::Go(41));
    }

    /// **The box is 1-based and the action is 0-based**, and the
    /// conversion happens exactly once.
    #[test]
    fn the_displayed_number_and_the_action_index_differ_by_exactly_one() {
        for page in 1..=42usize {
            assert_eq!(resolve(&t::page_number(page), 42), PageCommit::Go(page - 1));
        }
    }

    /// On a labelled document a label goes to its page before a number is
    /// read as a position, and a number no page is labelled falls back to
    /// the position.
    #[test]
    fn a_label_goes_to_its_page_before_a_position() {
        let labels: Vec<String> = ["i", "ii", "1", "2", "3"].map(str::to_owned).into();
        let labels = Some(labels.as_slice());
        assert_eq!(resolve_labelled("ii", labels, 5), PageCommit::Go(1));
        assert_eq!(resolve_labelled(" 3 ", labels, 5), PageCommit::Go(4));
        assert_eq!(resolve_labelled("4", labels, 5), PageCommit::Go(3));
        assert_eq!(resolve_labelled("iii", labels, 5), PageCommit::NotANumber);
        assert_eq!(resolve_labelled("3", None, 5), PageCommit::Go(2));
    }

    /// Whitespace around a pasted number is ignored.
    #[test]
    fn surrounding_whitespace_is_ignored() {
        assert_eq!(resolve("  7  ", 42), PageCommit::Go(6));
        assert_eq!(resolve("\t7\n", 42), PageCommit::Go(6));
    }

    /// **Out of range clamps into the document, at both ends, and is
    /// reported.**
    #[test]
    fn an_out_of_range_number_clamps_and_says_what_it_asked_for() {
        assert_eq!(
            resolve("99", 42),
            PageCommit::Clamped {
                asked: 99,
                landed: 41
            }
        );
        // Page zero does not exist: out of range at the NEAR end.
        assert_eq!(
            resolve("0", 42),
            PageCommit::Clamped {
                asked: 0,
                landed: 0
            }
        );
        // A one-page document clamps everything onto its one page.
        assert_eq!(
            resolve("5", 1),
            PageCommit::Clamped {
                asked: 5,
                landed: 0
            }
        );
    }

    /// A number too large for `usize` is still a number.
    #[test]
    fn an_absurdly_large_number_clamps_rather_than_being_refused() {
        assert_eq!(
            resolve("99999999999999999999999999", 42),
            PageCommit::Clamped {
                asked: usize::MAX,
                landed: 41
            }
        );
    }

    /// **Non-numeric input is refused.**
    #[test]
    fn non_numeric_input_is_refused() {
        for text in ["abc", "3.5", "37a", "-1", "3 7", "٣", "３", "+"] {
            assert_eq!(
                resolve(text, 42),
                PageCommit::NotANumber,
                "{text:?} must not be read as a page number"
            );
        }
    }

    /// A leading `+` is a number; a leading `-` is not.
    #[test]
    fn a_leading_plus_is_accepted_and_a_leading_minus_is_not() {
        assert_eq!(resolve("+7", 42), PageCommit::Go(6));
        assert_eq!(resolve("-7", 42), PageCommit::NotANumber);
    }

    /// An empty box asks for nothing and is told nothing.
    #[test]
    fn an_empty_box_is_not_an_error() {
        assert_eq!(resolve("", 42), PageCommit::Empty);
        assert_eq!(resolve("   ", 42), PageCommit::Empty);
    }

    /// A document with no pages has nowhere to go.
    #[test]
    fn a_document_with_no_pages_resolves_to_nothing() {
        assert_eq!(resolve("1", 0), PageCommit::Empty);
    }

    // =======================================================================
    // The widget — driven through a real `egui::Context`
    // =======================================================================

    /// Take keyboard focus on the page box, the way a click on it would.
    ///
    /// Requested *after* a frame has drawn the box, so the `TextEditState`
    /// the D1 guard looks for already exists under the same id.
    fn focus_page_box(ctx: &Context) {
        ctx.memory_mut(|m| m.request_focus(Id::new(PAGE_BOX_ID)));
    }

    /// Read the page box's stored state back out.
    fn page_state(ctx: &Context) -> PageBox {
        ctx.data_mut(|d| d.get_temp::<PageBox>(Id::new(PAGE_STATE_ID)))
            .unwrap_or_default()
    }

    /// Seed the page box's draft, as though the operator had typed it.
    fn set_draft(ctx: &Context, draft: &str) {
        ctx.data_mut(|d| {
            d.insert_temp(
                Id::new(PAGE_STATE_ID),
                PageBox {
                    draft: Some(draft.to_owned()),
                    note: None,
                },
            );
        });
    }

    /// **Enter commits.**
    #[test]
    fn enter_commits_the_typed_page() {
        let ctx = Context::default();
        let status = opened();
        let _ = frame(&ctx, &status, RawInput::default());
        focus_page_box(&ctx);
        set_draft(&ctx, "3");

        let actions = frame(&ctx, &status, key_press(Key::Enter, Modifiers::NONE));
        assert_eq!(
            actions,
            vec![Action::GoToPage(2)],
            "page 3 of a four-page document is index 2"
        );
        assert_eq!(
            page_state(&ctx).draft,
            None,
            "a successful commit hands the box back to the document"
        );
    }

    /// **Focus loss commits too**, with no Enter anywhere.
    ///
    /// Clicking away from a half-typed field and having it silently discard
    /// the number is the behaviour operators describe as "it didn't take".
    #[test]
    fn losing_focus_commits_the_typed_page() {
        let ctx = Context::default();
        let status = opened();
        let _ = frame(&ctx, &status, RawInput::default());
        focus_page_box(&ctx);
        set_draft(&ctx, "4");

        // The box is focused and draws; focus is then taken away, the way a
        // click on the canvas would take it.
        let _ = frame(&ctx, &status, RawInput::default());
        ctx.memory_mut(|m| m.surrender_focus(Id::new(PAGE_BOX_ID)));

        let actions = frame(&ctx, &status, RawInput::default());
        assert_eq!(actions, vec![Action::GoToPage(3)]);
    }

    /// **An out-of-range commit clamps, navigates, and leaves a note.**
    #[test]
    fn an_out_of_range_commit_clamps_and_reports_it() {
        let ctx = Context::default();
        let status = opened();
        let _ = frame(&ctx, &status, RawInput::default());
        focus_page_box(&ctx);
        set_draft(&ctx, "99");

        let actions = frame(&ctx, &status, key_press(Key::Enter, Modifiers::NONE));
        assert_eq!(
            actions,
            vec![Action::GoToPage(3)],
            "a four-page document ends at index 3"
        );
        let state = page_state(&ctx);
        assert_eq!(
            state.note,
            Some(Note::Clamped {
                asked: 99,
                landed: 3
            }),
            "the clamp must be reported, or it is indistinguishable from the \
             box ignoring what was typed"
        );
        assert_eq!(state.draft, None, "the commit succeeded; 99 is not held");
    }

    /// **A refused commit keeps what the operator typed.**
    #[test]
    fn a_refused_commit_keeps_what_the_operator_typed() {
        let ctx = Context::default();
        let status = opened();
        let _ = frame(&ctx, &status, RawInput::default());
        focus_page_box(&ctx);
        set_draft(&ctx, "thirty-seven");

        let actions = frame(&ctx, &status, key_press(Key::Enter, Modifiers::NONE));
        assert!(actions.is_empty(), "nothing to navigate to: {actions:?}");
        let state = page_state(&ctx);
        assert_eq!(state.draft.as_deref(), Some("thirty-seven"));
        assert_eq!(state.note, Some(Note::NotANumber));
    }

    /// A clamp note stops being shown once the operator is somewhere else.
    #[test]
    fn a_clamp_note_is_forgotten_once_the_operator_moves_away() {
        let ctx = Context::default();
        let status = opened();
        let _ = frame(&ctx, &status, RawInput::default());

        ctx.data_mut(|d| {
            d.insert_temp(
                Id::new(PAGE_STATE_ID),
                PageBox {
                    draft: None,
                    // The fixture is open at page 0; a note claiming to have
                    // landed on page 3 is therefore stale by construction.
                    note: Some(Note::Clamped {
                        asked: 99,
                        landed: 3,
                    }),
                },
            );
        });

        let _ = frame(&ctx, &status, RawInput::default());
        assert_eq!(
            page_state(&ctx).note,
            None,
            "a note about page 4 must not sit beside a box reading 1"
        );
    }
}
