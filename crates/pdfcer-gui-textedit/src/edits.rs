//! # `canvas::textedit::edits` — one keystroke's effect on the open draft
//!
//! [`Keys::event`] takes one `egui::Event` and changes the draft, pushes the
//! action it finishes in, or ignores it. It answers [`Flow::Done`] when the
//! draft has been committed or handed on, so the caller must not store it
//! again. Every change to the text records the draft's state first
//! ([`super::history`]), so `Ctrl+Z` takes back keystrokes before it reaches
//! the document.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/keys.md`.

use crate::text::draftnote::DraftNote;
use egui::{Event, Key, Modifiers};
use pdfcer_gui_base::editmodel::history::{EditKind, tab_spaces};

use super::caret::{self, backspace, delete_forward, insert, word_left, word_right};
use super::history::{self, Step};
use super::keys::{EnterMeans, copy_selection, enter_means, take_selection};
use super::{Anchor, Draft, abandon, blocks, commit_into, note};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::opendoc::OpenDoc;

/// Tab stops are every half inch, in PDF points.
const TAB_STOP_PT: f32 = 36.0;

/// What [`claim_tab`] turns a Tab press into.
const TAB: &str = "\t";

/// **Take Tab away from egui's focus walk while a draft is open.** A bare Tab
/// press becomes a typed [`TAB`], which [`Keys::event`] turns into spaces;
/// Shift+Tab and every release are dropped. Nothing happens unless a draft is
/// open on the root viewport with no text field focused.
pub fn claim_tab(ctx: &egui::Context, input: &mut egui::RawInput) {
    if input.viewport_id != egui::ViewportId::ROOT
        // typing-guard-exempt: this asks whether an egui text field holds the
        // keyboard, which keeps its own Tab; the draft is asked on the next line.
        || ctx.text_edit_focused()
        || super::read(ctx).is_none()
    {
        return;
    }
    input.events = std::mem::take(&mut input.events)
        .into_iter()
        .filter_map(|ev| match ev {
            Event::Key {
                key: Key::Tab,
                pressed,
                modifiers,
                ..
            } if !modifiers.command && !modifiers.alt => {
                (pressed && !modifiers.shift).then(|| Event::Text(TAB.to_owned()))
            }
            other => Some(other),
        })
        .collect();
}

/// Where [`hold_arrows`] remembers the widget whose arrows it holds.
const HELD_KEY: &str = "pdfcer-draft-held-arrows"; // ui-text-exempt: an `egui::Id` source string, never displayed

/// **Keep the arrow keys from walking egui's focus while a draft is open.**
/// The draft reads arrows as caret moves, but `Focus::begin_pass` also turns
/// an unmodified arrow into a directional focus move from whatever widget
/// holds focus — the page clicked to place the caret — onto the next page
/// (scrolling to it) or a ribbon button. While a draft is open on the root
/// viewport with no text field focused, the focused widget is given a lock
/// filter that keeps both arrow axes; the first frame without a draft hands
/// the default filter back.
pub fn hold_arrows(ctx: &egui::Context, input: &egui::RawInput) {
    // typing-guard-exempt: a focused text field locks its own arrows.
    if input.viewport_id != egui::ViewportId::ROOT || ctx.text_edit_focused() {
        return;
    }
    let held_id = egui::Id::new(HELD_KEY);
    let drafting = super::read(ctx).is_some();
    ctx.memory_mut(|m| {
        let focused = m.focused();
        let held: Option<egui::Id> = m.data.get_temp(held_id).flatten();
        if drafting && let Some(id) = focused {
            let filter = egui::EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            };
            m.set_focus_lock_filter(id, filter);
            m.data.insert_temp(held_id, Some(id));
        } else if !drafting && let Some(id) = held {
            if focused == Some(id) {
                m.set_focus_lock_filter(id, egui::EventFilter::default());
            }
            m.data.insert_temp::<Option<egui::Id>>(held_id, None);
        }
    });
}

/// Whether the draft is still the caller's to store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Done,
}

/// One frame's keystrokes against the open draft.
pub struct Keys<'a> {
    pub ctx: &'a egui::Context,
    pub doc: &'a OpenDoc,
    pub draft: &'a mut Draft,
    pub actions: &'a mut Vec<Action>,
    /// The frame's own Shift state; see [`caret::shifted`].
    pub frame_shift: bool,
    /// Whether the draft changed and must be stored.
    pub changed: bool,
}

impl Keys<'_> {
    /// Apply `ev` to the draft.
    pub fn event(&mut self, ev: Event) -> Flow {
        match ev {
            Event::Text(t) if t == TAB => self.tab(),
            Event::Text(t) if !t.is_empty() => self.type_text(&t, EditKind::Typing),
            // `Event::Copy`/`Cut`/`Paste`, never `Key::C`/`X`/`V`: egui-winit
            // turns the three chords into these and pushes no key event.
            Event::Copy => {
                copy_selection(self.ctx, self.draft);
            }
            Event::Cut => {
                if copy_selection(self.ctx, self.draft) {
                    self.record(EditKind::Other);
                    self.draft.caret = take_selection(self.draft);
                    self.changed = true;
                }
            }
            Event::Paste(p) if !p.is_empty() => self.paste(&p),
            Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                super::ime::set_preedit(self.ctx, &text)
            }
            // A commit ends the composition and is typed as a keystroke is.
            Event::Ime(egui::ImeEvent::Commit(t)) => {
                super::ime::set_preedit(self.ctx, "");
                if !t.is_empty() {
                    self.type_text(&t, EditKind::Typing);
                }
            }
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => return self.key(key, modifiers),
            _ => {}
        }
        Flow::Continue
    }

    fn key(&mut self, key: Key, m: Modifiers) -> Flow {
        // The global chords yield while a draft is open, so the draft routes
        // the commands it shares with the ribbon itself, on the live keys.
        if let Some(id) = super::draftkeys::bound(self.ctx, key, m) {
            return self.command(id);
        }
        match key {
            Key::Backspace | Key::Delete => self.remove(key == Key::Delete, m.command),
            Key::Tab if !m.command && !m.alt => self.tab(),
            Key::ArrowLeft | Key::ArrowRight => self.horizontal(key == Key::ArrowRight, m),
            Key::ArrowUp | Key::ArrowDown => return self.vertical(key == Key::ArrowUp, m),
            Key::Home | Key::End => return self.home_end(key == Key::End, m),
            Key::PageUp | Key::PageDown => self.page(key == Key::PageUp, m),
            Key::Enter => return self.enter(m),
            _ => {}
        }
        Flow::Continue
    }

    /// Run one of `draftkeys::TYPING`.
    fn command(&mut self, id: &'static str) -> Flow {
        // ui-text-exempt: registered command ids, never displayed.
        match id {
            "edit.select_all" => {
                self.draft.mark = Some(0);
                self.draft.caret = self.draft.text.chars().count();
                self.moved();
                Flow::Continue
            }
            "edit.undo" => self.step(Step::Undo),
            "edit.redo" => self.step(Step::Redo),
            "file.save" => self.save(),
            _ => {
                self.actions.push(Action::Command(id.into()));
                Flow::Continue
            }
        }
    }

    fn record(&self, kind: EditKind) {
        history::record(self.ctx, self.draft, kind);
        note::forget(self.ctx);
    }

    /// A caret movement: the draft is stored, and the next edit is its own
    /// undo entry.
    fn moved(&mut self) {
        history::break_run(self.ctx);
        self.changed = true;
    }

    /// Insert `t` at the caret, replacing the selection. On an existing run
    /// the run's font sieves it first; keys it lacks are named by the
    /// refused-keys notice, and a keystroke refused whole leaves the selection
    /// standing.
    fn type_text(&mut self, t: &str, kind: EditKind) {
        let draft = &*self.draft;
        let (kept, refused, two_ways) = match &draft.anchor {
            Anchor::Run { run, .. } => {
                let s = super::repertoire::sieve(self.ctx, self.doc, draft.page, *run, t);
                (s.kept, s.refused, s.two_ways)
            }
            Anchor::Origin { .. }
            | Anchor::Box { .. }
            | Anchor::Block { .. }
            | Anchor::FreeText { .. } => (t.to_owned(), None, Vec::new()),
        };
        if let (Anchor::Run { run, .. }, Some((missing, base_font))) = (&draft.anchor, &refused) {
            if let Some(face) = super::reface::plan(self.ctx, self.doc, draft, missing, base_font) {
                self.record(kind);
                self.draft.caret = take_selection(self.draft);
                self.draft.caret = insert_lines(&mut self.draft.text, self.draft.caret, t);
                self.changed = true;
                super::refused::planned(self.ctx, self.draft, missing, &two_ways, base_font, &face);
                return;
            }
            let doubled = two_ways.contains(&missing[0]);
            self.key_refused(*run, missing[0], doubled, base_font.clone());
        }
        if !kept.is_empty() {
            self.record(kind);
            self.draft.caret = take_selection(self.draft);
            self.draft.caret = insert_lines(&mut self.draft.text, self.draft.caret, &kept);
            self.changed = true;
        }
        if let Some((missing, base_font)) = &refused {
            super::refused::note(
                self.ctx,
                self.draft,
                missing,
                &two_ways,
                base_font,
                !kept.is_empty(),
            );
        }
    }

    fn key_refused(&mut self, run: usize, character: char, two_ways: bool, base_font: String) {
        let page = self.draft.page;
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "text-edit-key-refused page={page} run={run} character='{character}' \
                 two_ways={} character_font={base_font}",
                u8::from(two_ways)
            )
        });
        self.actions.push(Action::Text(
            pdfcer_gui_base::textverbs::TextAction::KeyRefused {
                page,
                run,
                character,
                two_ways,
                base_font,
            },
        ));
    }

    /// Paste through the same sieve as typing. Pasted lines into a line
    /// already on the page open its paragraph, as Enter does, and keep their
    /// breaks; where the paragraph cannot be opened they join with spaces
    /// and say so. New text keeps them.
    fn paste(&mut self, pasted: &str) {
        let text = pdfcer_gui_clipboard::clippaste::textbox::normalise(pasted);
        if text.contains('\n') && matches!(self.draft.anchor, Anchor::Run { .. }) {
            self.open_paragraph();
        }
        let joined = matches!(self.draft.anchor, Anchor::Run { .. }) && text.contains('\n');
        let text = if joined {
            text.replace('\n', " ") // ui-text-exempt: a typed character, not prose
        } else {
            text
        };
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "text-edit-paste chars={} joined={}",
                text.chars().count(),
                u8::from(joined)
            )
        });
        self.type_text(&text, EditKind::Other);
        if joined {
            note::raise(self.ctx, DraftNote::LinesJoined);
        }
    }

    /// Backspace or Delete; with `word`, to the word boundary. A selection is
    /// removed instead, by either key. At a line's start (Backspace) or end
    /// (Delete) the line's paragraph is opened first, so the key joins the
    /// line to its neighbour.
    fn remove(&mut self, forward: bool, word: bool) {
        let d = &*self.draft;
        let edge = if forward {
            d.caret >= d.text.chars().count()
        } else {
            d.caret == 0
        };
        if edge && caret::range(d.mark, d.caret).is_none() && matches!(d.anchor, Anchor::Run { .. })
        {
            self.open_paragraph();
        }
        self.record(EditKind::Deleting);
        let d = &mut *self.draft;
        d.caret = if caret::range(d.mark, d.caret).is_some() {
            take_selection(d)
        } else if word {
            let other = if forward {
                word_right(&d.text, d.caret)
            } else {
                word_left(&d.text, d.caret)
            };
            caret::delete_range(&mut d.text, d.caret.min(other), d.caret.max(other))
        } else if forward {
            delete_forward(&mut d.text, d.caret)
        } else {
            backspace(&mut d.text, d.caret)
        };
        self.changed = true;
    }

    /// Undo or redo inside the draft; with nothing there to step, the draft is
    /// committed and the document's own history steps instead.
    fn step(&mut self, way: Step) -> Flow {
        let in_draft = history::step(self.ctx, self.draft, way)
            || (way == Step::Redo && history::has_edits(self.ctx));
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                "text-edit-history step={} owner={} len={}",
                if way == Step::Undo { "undo" } else { "redo" },
                if in_draft { "draft" } else { "document" },
                self.draft.text.chars().count()
            )
        });
        if in_draft {
            note::forget(self.ctx);
            self.changed = true;
            return Flow::Continue;
        }
        commit_into(self.ctx, self.draft, self.actions);
        abandon(self.ctx);
        self.actions.push(match way {
            Step::Undo => Action::Undo,
            Step::Redo => Action::Redo,
        });
        Flow::Done
    }

    /// Commit the draft, then save: in place when the document has a file,
    /// otherwise as a copy, as the Save command does.
    fn save(&mut self) -> Flow {
        commit_into(self.ctx, self.draft, self.actions);
        abandon(self.ctx);
        let in_place = crate::hooks::has_file(self.doc);
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("text-edit-save in_place={}", u8::from(in_place))
        });
        self.actions.push(if in_place {
            Action::Save
        } else {
            Action::SaveCopy
        });
        Flow::Done
    }

    /// Tab: spaces to the next half-inch stop from the start of the draft's
    /// text, measured on the editor box as last drawn.
    fn tab(&mut self) {
        let n = super::hit::read(self.ctx).map_or(1, |l| {
            let pt_per_px = l.body_canvas.narrowed().width() / l.body.width().max(f32::EPSILON);
            let x = l.x_at(self.draft.caret) - l.x_at(0);
            let space = space_px(&l, &self.draft.text);
            tab_spaces(x * pt_per_px, space * pt_per_px, TAB_STOP_PT)
        });
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("text-edit-tab spaces={n}")
        });
        self.type_text(&" ".repeat(n), EditKind::Other); // ui-text-exempt: typed spaces, not prose
        note::raise(self.ctx, DraftNote::TabAsSpaces(n));
    }

    fn horizontal(&mut self, right: bool, m: Modifiers) {
        let d = &mut *self.draft;
        d.mark = caret::moved(d.mark, d.caret, caret::shifted(m.shift, self.frame_shift));
        d.caret = match (right, m.command) {
            (false, true) => word_left(&d.text, d.caret),
            (false, false) => d.caret.saturating_sub(1),
            (true, true) => word_right(&d.text, d.caret),
            (true, false) => (d.caret + 1).min(d.text.chars().count()),
        };
        self.moved();
    }

    /// Up and Down: the draft's own lines first, then the page's lines, which
    /// commit this draft and open the next ([`blocks::step`]). Shifted past
    /// the draft's first or last line, they extend the selection to its start
    /// or end and the draft stays open.
    fn vertical(&mut self, up: bool, m: Modifiers) -> Flow {
        let shift = caret::shifted(m.shift, self.frame_shift);
        let d = &mut *self.draft;
        let to = if up {
            super::lines::up(&d.text, d.caret)
        } else {
            super::lines::down(&d.text, d.caret)
        };
        let to = to.or_else(|| shift.then(|| if up { 0 } else { d.text.chars().count() }));
        if let Some(to) = to {
            d.mark = caret::moved(d.mark, d.caret, shift);
            d.caret = to;
            self.moved();
            return Flow::Continue;
        }
        let dir = if up {
            blocks::Vertical::Up
        } else {
            blocks::Vertical::Down
        };
        if blocks::step(self.ctx, self.doc, self.draft, dir, self.actions) {
            return Flow::Done;
        }
        Flow::Continue
    }

    /// PageUp and PageDown: [`super::lines::page`]; Shift selects to there.
    fn page(&mut self, up: bool, m: Modifiers) {
        let shift = caret::shifted(m.shift, self.frame_shift);
        let d = &mut *self.draft;
        let to = super::lines::page(&d.text, d.caret, up);
        d.mark = caret::moved(d.mark, d.caret, shift);
        d.caret = to;
        self.moved();
    }

    /// Home and End: the draft's own line when it has several, else the line
    /// the operator sees, which may be several runs wide ([`blocks::line`]).
    /// Shifted, they stay inside the draft.
    fn home_end(&mut self, end: bool, m: Modifiers) -> Flow {
        let shift = caret::shifted(m.shift, self.frame_shift);
        let d = &mut *self.draft;
        // Ctrl+Home and Ctrl+End take the whole draft's ends.
        let to = if m.command {
            if end { d.text.chars().count() } else { 0 }
        } else if super::lines::is_multi_line(&d.text) {
            if end {
                super::lines::end_of_line(&d.text, d.caret)
            } else {
                super::lines::start_of_line(&d.text, d.caret)
            }
        } else {
            if !shift && blocks::line(self.ctx, self.doc, d, end, self.actions) {
                return Flow::Done;
            }
            if end { d.text.chars().count() } else { 0 }
        };
        d.mark = caret::moved(d.mark, d.caret, shift);
        d.caret = to;
        self.moved();
        Flow::Continue
    }

    /// Enter: see [`enter_means`].
    fn enter(&mut self, m: Modifiers) -> Flow {
        let means = enter_means(&self.draft.anchor, m.command);
        // ui-text-exempt: diagnostic trace, never displayed.
        crate::diag::trace(|| format!("text-edit-enter means={means:?}"));
        match means {
            EnterMeans::Commit => {
                commit_into(self.ctx, self.draft, self.actions);
                abandon(self.ctx);
                return Flow::Done;
            }
            // A line cannot hold a break; its paragraph can. Open the
            // paragraph, then break it like any other multi-line draft.
            EnterMeans::CannotSplit => match super::promote::open(self.ctx, self.doc, self.draft) {
                Ok(source) => {
                    self.new_line();
                    if source == pdfcer_core::text_edit::LineEndSource::Inferred {
                        note::raise(self.ctx, DraftNote::BreaksInferred);
                    }
                }
                Err(why) => self.actions.push(Action::Text(
                    pdfcer_gui_base::textverbs::TextAction::EnterCannotSplit(why),
                )),
            },
            EnterMeans::NewLine => self.new_line(),
        }
        Flow::Continue
    }

    /// Open a run draft's paragraph for a key that crosses the line's edge.
    /// A refusal leaves the run draft; the key then does what it does in a
    /// line, so nothing is reported.
    fn open_paragraph(&mut self) {
        if matches!(
            super::promote::open(self.ctx, self.doc, self.draft),
            Ok(pdfcer_core::text_edit::LineEndSource::Inferred)
        ) {
            note::raise(self.ctx, DraftNote::BreaksInferred);
        }
    }

    /// Replace the selection with a line break.
    fn new_line(&mut self) {
        self.record(EditKind::Other);
        self.draft.caret = take_selection(self.draft);
        self.draft.caret = caret::newline(&mut self.draft.text, self.draft.caret);
        self.changed = true;
    }
}

/// `caret::insert` for text that may hold line breaks: each break goes in by
/// `caret::newline`, as `insert` drops control characters.
fn insert_lines(text: &mut String, mut at: usize, s: &str) -> usize {
    for (i, piece) in s.split('\n').enumerate() {
        if i > 0 {
            at = caret::newline(text, at);
        }
        at = insert(text, at, piece);
    }
    at
}

/// A space's width on screen in the drawn box: measured at a space in `text`
/// when there is one, else a quarter of the box's height.
fn space_px(l: &super::hit::Layout, text: &str) -> f32 {
    text.chars()
        .position(|c| c == ' ')
        .map(|i| l.x_at(i + 1) - l.x_at(i))
        .filter(|w| *w > 0.0)
        .unwrap_or(l.body.height() * 0.25)
}

/// The ribbon command Ctrl plus `key` stands for inside a draft.
#[cfg(test)]
mod tests {
    use super::insert_lines;

    #[test]
    fn pasted_lines_keep_their_breaks_in_new_text() {
        let mut t = String::from("ab");
        let at = insert_lines(&mut t, 1, "x\ny");
        assert_eq!(t, "ax\nyb");
        assert_eq!(at, 4);
    }
}
