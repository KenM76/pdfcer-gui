//! # `dialogs::textannot` — the words half of a text-bearing annotation
//!
//! The second half of the place-then-type gesture. The canvas has taken a
//! rectangle (or a point); this asks what goes in it, and **nothing reaches
//! the document until Accept.**
//!
//! Design and rationale: `docs/modules/pdfcer-gui-annots/dialogs/textannot.md`.

use egui::Ui;
use pdfcer_forms::annot_author::{StampName, StickyIcon};
use pdfcer_model::page_tree::Rect;

use crate::text::stamps as st;
use crate::text::textannot as t;
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::stamps::lastused::LastStamp;
use pdfcer_gui_base::stamps::library::{CustomStamp, Library};
use pdfcer_gui_base::wordmarkup::{
    DEFAULT_STAMP, DEFAULT_STAMP_SIZE, DEFAULT_STICKY_ICON, MAX_TEXT_CHARS, STICKY_ICONS,
    StampSize, TextAnnotKind,
};

/// The region the whole window publishes.
pub const REGION_BODY: &str = "dialog:text-annot"; // ui-text-exempt: trace region name, never displayed
/// The region the text field publishes, so a driven check can type into it.
pub const REGION_TEXT: &str = "text-annot.text"; // ui-text-exempt: trace region name, never displayed
/// The region the Accept control publishes.
pub const REGION_ACCEPT: &str = "text-annot.accept"; // ui-text-exempt: trace region name, never displayed
/// **Cancel**, and it is declared for exactly the reason Accept is.
///
/// The operator's report of 2026-09-10 named both: *"I can't see the add or
/// cancel button. Those buttons should always be available."* A harness that
/// could see one of the two would report the answer row as reachable on a build
/// where half of it had been clipped away.
// ui-text-exempt: trace region name, never displayed
pub const REGION_CANCEL: &str = "text-annot.cancel";
/// The region the sticky note's icon chooser publishes, so a driven check can
/// find it and press one of the seven.
pub const REGION_ICON: &str = "text-annot.icon"; // ui-text-exempt: trace region name, never displayed
/// The region the stamp's label-size chooser publishes, so a driven check
/// can find it and open it.
///
pub const REGION_STAMP_SIZE: &str = "text-annot.stamp-size"; // ui-text-exempt: trace region name, never displayed

/// The region the **operator's own** stamps publish, one enclosing box for the
/// whole custom half of the gallery.
pub const REGION_CUSTOM_STAMPS: &str = "text-annot.custom-stamps"; // ui-text-exempt: trace region name, never displayed

/// One open text-annotation dialog.
pub struct TextAnnotDialog {
    /// The page the annotation will land on, captured when the gesture
    /// completed.
    ///
    /// **Not re-read per frame.** The operator drew a box on the sheet they
    /// were looking at; a page change while this window is open must not
    /// redirect the annotation, which is the same rule the Set-scale dialog
    /// applies to its group.
    page: usize,
    /// Which kind is being authored.
    kind: TextAnnotKind,
    /// The rectangle, in PDF user space, captured with the page.
    rect: Rect,
    /// What the operator has typed.
    text: String,
    /// The stamp selected in the gallery. Meaningless for the other kinds and
    /// carried anyway — see `Action::CommitTextAnnot`'s field of the same name.
    stamp: StampName,
    /// ☑ **The label size selected in the stamp's size chooser** (engine
    /// `Pass 287.0`). Meaningless for the other kinds and carried anyway,
    /// exactly as [`Self::stamp`] and [`Self::icon`] are.
    stamp_size: StampSize,
    /// The icon selected in the sticky note's chooser. Meaningless for the
    /// other kinds and carried anyway, exactly as [`Self::stamp`] is.
    icon: StickyIcon,
    /// **The operator's own stamps, as they were on disk when this window
    /// opened** (`OPERATOR_REQUESTS.md` O172).
    ///
    /// # Why it is scanned per open, and not once per session
    ///
    /// Because Acrobat rewrites that folder. It adds a collection the first
    /// time somebody makes a stamp, replaces one when they edit it, and does
    /// both while pdfcer is running. A list cached at startup would show him a
    /// stamp he deleted an hour ago and hide the one he made two minutes ago,
    /// and the failure would look like pdfcer being broken rather than stale.
    ///
    /// The cost is one `Document::load` per collection file, on the frame the
    /// window opens — on this machine, one file of 78 KB. If that ever becomes
    /// a stall it is a *measurement* that says so, not this comment.
    ///
    /// ⚠ Empty for the sticky note and the text box: [`Self::open`] scans only
    /// for the stamp kind, because the other two kinds cannot reach a gallery
    /// and paying for a filesystem walk to fill a field nothing reads is the
    /// kind of cost that never shows up in a profile attributed to its cause.
    library: Library,
    /// **Which of his own stamps is selected**, or `None` for a standard one.
    ///
    /// This field, rather than a `StampName`-shaped enum with a `Custom`
    /// arm, and the reason is the type: `StampName` is the engine's spelling
    /// of §12.5.6.12's **closed vocabulary**, and a custom stamp is by
    /// definition not in it. Widening that enum here would be this shell
    /// asserting something about the standard that is not true.
    ///
    /// ⇒ So the gallery's selection is *"`custom` is `Some`, or else
    /// [`Self::stamp`]"*, and the two radio groups keep that invariant by
    /// clearing the other on click. The invariant is asserted in this module's
    /// tests, because it is held by two call sites rather than by a type.
    custom: Option<CustomStamp>,
    /// Set by Accept, consumed after the window's closure returns.
    /// **What to remember, once this window has committed** -- `None` until it
    /// does, and `None` forever on any window that is not a stamp.
    ///
    /// Written at the commit, read by the host after [`Self::show`] has
    /// returned `false`, and that ordering is the whole design. The alternative
    /// -- the host reading `self.stamp` / `self.custom` when the window closes
    /// -- cannot tell Add from Cancel, so dismissing a window would set the
    /// memory to a stamp the operator explicitly declined to place. A field
    /// only the accept path writes makes that unrepresentable rather than
    /// merely avoided.
    committed: Option<LastStamp>,
    accept_requested: bool,
    /// Set by Cancel, consumed by [`Self::show`].
    close_requested: bool,
    /// Whether the text field has been **observed holding** focus.
    ///
    /// It exists because a dialog that asks a question should put the caret
    /// where the answer goes. Without it the operator draws a box, a window
    /// appears asking what it should say, and they have to click into the field
    /// before they can type — which is a step the window itself created.
    ///
    /// Note what it records: that the field **has** focus, not that focus
    /// was **requested**. Those were conflated, and the difference is the whole
    /// defect — see [`Self::field`].
    focused_once: bool,
    /// How many frames have asked for focus without getting it.
    ///
    /// Bounds the retry, so a field that can never take focus cannot fight the
    /// operator for the rest of the dialog's life. See
    /// [`FOCUS_ATTEMPT_FRAMES`].
    focus_attempts: u8,
    /// The file and marker icon, for the attach-file kind only.
    attach: Option<attach::Chosen>,
    /// The recording, icon and import choices, for the attach-sound kind only.
    sound: Option<sound::Chosen>,
    /// The clip, its type and its playback choices, for the media-clip kind only.
    screen: Option<screen::Chosen>,
    /// The new-paragraph choice, for the insert-text kind only.
    caret: Option<caret::Choice>,
}

/// **How many frames may ask for the text field's focus before giving up.**
const FOCUS_ATTEMPT_FRAMES: u8 = 8;

/// **What the gallery did with the memory it was handed, in one word a machine
/// can read.**
const fn restored_kind(
    last: Option<&LastStamp>,
    custom: Option<&pdfcer_gui_base::stamps::library::CustomStamp>,
) -> &'static str {
    match (last, custom) {
        (None, _) => "default",
        (Some(_), Some(_)) => "custom",
        (Some(LastStamp::Standard(_)), None) => "standard",
        (Some(LastStamp::Custom { .. }), None) => "gone",
    }
}

/// The operator's stamp library, scanned per open and only for a stamp; the
/// other kinds have no gallery to fill.
fn scan_library(kind: TextAnnotKind) -> Library {
    if !matches!(kind, TextAnnotKind::Stamp) {
        return Library::default();
    }
    let found = pdfcer_gui_base::stamps::library::scan();
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "custom-stamp-library categories={} stamps={} unreadable={} unplaceable={} folder={}",
            found.categories.len(),
            found.len(),
            found.unreadable,
            found.unplaceable,
            found.folder.is_some()
        )
    });
    found
}

/// What the gallery did with the memory it was handed. `remembered` is
/// quoted because a category name holds spaces and a check splits on them.
fn trace_restored(last: Option<&LastStamp>, custom: Option<&CustomStamp>) {
    crate::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "stamp-gallery-opens restored={} remembered={}",
            restored_kind(last, custom),
            last.map_or_else(|| "\"none\"".to_owned(), |l| format!("\"{}\"", l.token()))
        )
    });
}

impl TextAnnotDialog {
    /// Open for a placed annotation.
    #[must_use]
    pub fn open(page: usize, kind: TextAnnotKind, rect: Rect, last: Option<&LastStamp>) -> Self {
        crate::diag::trace(|| {
            format!(
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "text-annot-open kind={kind:?} page={page} w={:.2} h={:.2}",
                rect.urx - rect.llx,
                rect.ury - rect.lly
            )
        });
        let library = scan_library(kind);
        // Resolved against the library just scanned, never the one the memory
        // was taken from: an edited collection renumbers its pages
        // (`LastStamp::resolve`). A memory that no longer resolves falls back
        // to the default silently; the trace tells the two apart.
        let (stamp, custom) = last.map_or((DEFAULT_STAMP, None), |l| {
            l.resolve(&library, DEFAULT_STAMP)
        });
        if matches!(kind, TextAnnotKind::Stamp) {
            trace_restored(last, custom.as_ref());
        }
        Self {
            page,
            kind,
            rect,
            text: String::new(),
            stamp,
            // The named constant, never `StampSize::default()`: it carries the
            // argument for the derived size. Not remembered with the stamp,
            // because the size belongs to the box being drawn now (as Acrobat).
            stamp_size: DEFAULT_STAMP_SIZE,
            icon: DEFAULT_STICKY_ICON,
            library,
            custom,
            committed: None,
            accept_requested: false,
            close_requested: false,
            focused_once: false,
            focus_attempts: 0,
            attach: None,
            sound: None,
            screen: None,
            caret: (kind == TextAnnotKind::Caret).then(caret::Choice::default),
        }
    }

    /// Carry the file an attach-file window was opened for.
    #[must_use]
    pub fn with_file(mut self, file: std::path::PathBuf) -> Self {
        self.attach = Some(attach::Chosen::new(file));
        self
    }

    /// Carry the recording an attach-sound window was opened for.
    #[must_use]
    pub fn with_sound(mut self, file: std::path::PathBuf) -> Self {
        self.sound = Some(sound::Chosen::new(file));
        self
    }

    /// Carry the clip a media-clip window was opened for.
    #[must_use]
    pub fn with_screen(mut self, file: std::path::PathBuf) -> Self {
        self.screen = Some(screen::Chosen::new(file));
        self
    }

    /// Draw one frame. Returns `false` when it should close.
    pub fn show(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
        let screen = ctx.input(egui::InputState::content_rect);
        let size = window_size(screen, self.kind, custom_extra_pts(&self.library));
        // Opens where the operator is looking, not in the window's corner: a
        // note is typed about something on the page, and a markup session
        // opens dozens. `Host::opening_near` clamps it onto the window.
        let (frame, ()) = pdfcer_gui_dialoghost::Host::new(
            "text-annot", // ui-text-exempt: a viewport key, never displayed.
            self.title(),
            size,
            MIN_WINDOW_PTS,
        )
        .opening_near(opening_position(screen, size))
        .show(ctx, |ui| {
            crate::diag::ui_rect(REGION_BODY, ui.max_rect());
            // The body scrolls; the buttons do not (`Host::scrolled`).
            pdfcer_gui_dialoghost::Host::scrolled(
                ui,
                self,
                |ui, this| this.body(ui),
                |ui, this| this.footer(ui),
            );
        });
        let open = !frame.closed;

        if self.accept_requested {
            self.commit(actions);
            return false;
        }
        // The window's own close button counts as Cancel, and authors
        // nothing. That is the honest reading: the operator dismissed a
        // question, and a dismissed question is not an answer.
        !(self.close_requested || !open)
    }

    /// Raise the action Add asks for. The stamp memory is taken first, so it
    /// describes the choice actually committed.
    fn commit(&mut self, actions: &mut Vec<Action>) {
        self.accept_requested = false;
        if self.kind.uses_gallery() {
            self.committed = Some(LastStamp::taken(self.stamp, self.custom.as_ref()));
        }
        let page = self.page;
        let rect = self.rect;
        let action = if self.kind == TextAnnotKind::Attachment {
            self.attach
                .as_ref()
                .map(|c| c.action(page, rect, &self.text))
        } else if let Some(chosen) = &self.sound {
            Some(chosen.action(page, rect, &self.text))
        } else if let Some(chosen) = &self.screen {
            Some(chosen.action(page, rect, &self.text))
        } else if let Some(choice) = &self.caret {
            Some(choice.action(page, rect, &self.text))
        } else {
            Some(Action::CommitTextAnnot {
                page,
                kind: self.kind,
                rect,
                text: std::mem::take(&mut self.text),
                stamp: self.stamp,
                stamp_size: self.stamp_size,
                icon: self.icon.clone(),
                callout: None,
                custom: self.custom.clone(),
            })
        };
        actions.extend(action);
    }

    /// **The memory this window earned**, or `None` if it was cancelled, was
    /// not a stamp, or has not committed yet.
    pub fn remembered(&mut self) -> Option<LastStamp> {
        self.committed.take()
    }

    /// The field or the gallery — everything above the button row, and the
    /// only part of this window that scrolls.
    fn body(&mut self, ui: &mut Ui) {
        ui.label(self.intro());
        ui.add_space(8.0);

        if self.kind.uses_gallery() {
            self.gallery(ui);
        } else {
            self.field(ui);
        }
        // **The icon chooser — the sticky note's own gallery**, and it sits
        // BELOW the text field rather than above it.
        //
        // The field is the question the window opened to ask (*"what is the
        // note?"*), and it is the control that takes focus on the first frame.
        // A chooser above it would put seven radio buttons between the title and
        // the caret, so the operator's eye and the keyboard would start in
        // different places — which is the same defect
        // `TextAnnotDialog::field`'s retry exists to prevent, arrived at from
        // the layout instead of from the focus race.
        //
        // It is drawn for the sticky kind alone, and absent — not greyed —
        // for the other two. R9, and the engine agrees in writing: an `icon` on
        // anything but a `/Text` is `EditError::StylePropertyNotApplicable`,
        // refused by name rather than swallowed, because a `/Stamp`'s face
        // comes from its own `/Name` vocabulary and a `/FreeText` has no icon
        // at all.
        self.icons(ui);
        if let Some(chosen) = &mut self.attach {
            chosen.show(ui);
        }
        if let Some(chosen) = &mut self.sound {
            chosen.show(ui);
        }
        if let Some(chosen) = &mut self.screen {
            chosen.show(ui);
        }
        if let Some(choice) = &mut self.caret {
            choice.show(ui);
        }
    }

    /// **The two buttons, pinned to the bottom of the window.**
    ///
    fn footer(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Accept is greyed when there is nothing to author, with the
            // reason on hover. That is the one place this shell greys rather
            // than hides: the control is *temporarily* unavailable — a
            // keystroke makes it live — which is exactly what greying is
            // reserved for.
            // The attach-file, attach-sound and media-clip kinds' words are an
            // optional description.
            let ready = match &self.caret {
                Some(choice) => choice.ready(&self.text),
                None => {
                    self.kind.uses_gallery()
                        || matches!(
                            self.kind,
                            TextAnnotKind::Attachment
                                | TextAnnotKind::Sound
                                | TextAnnotKind::Screen
                        )
                        || !self.text.trim().is_empty()
                }
            };
            let accept = ui.add_enabled(ready, egui::Button::new(t::accept()));
            //
            // `ui_rect` publishes a rectangle whether or not it is on the
            // screen, so a check that read it would have found Accept
            // "declared" on the very build where he could not see it, and would
            // then have clicked a point below the window's own bottom edge —
            // a plausible number, no error anywhere, and a defect reported as
            // working. `ui_rect_visible` stays SILENT when the rect is outside
            // its clip rect, which turns "was it declared?" into "was it on the
            // screen?" and removes the last size anybody has to guess at.
            crate::diag::ui_rect_visible(REGION_ACCEPT, accept.rect, ui.clip_rect());
            if accept.clicked() {
                self.accept_requested = true;
            }
            if !ready {
                accept.on_disabled_hover_text(self.accept_disabled());
            }
            let cancel = ui.button(t::cancel());
            crate::diag::ui_rect_visible(REGION_CANCEL, cancel.rect, ui.clip_rect());
            if cancel.clicked() {
                self.close_requested = true;
            }
        });
    }

    /// The free-text field, for the two kinds whose words the operator writes.
    fn field(&mut self, ui: &mut Ui) {
        let hint = self.hint();
        let response = ui.add(
            // escape-disposition: dialog-cancels — the one surface where the key
            // still reaches a discard, and it is a dialog, so Cancel is the point.
            // `pdfcer_gui_dialoghost`'s two-press rung is the protection: the first press
            // leaves the field, the second closes the window.
            egui::TextEdit::multiline(&mut self.text)
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .hint_text(hint)
                .char_limit(MAX_TEXT_CHARS),
        );
        crate::diag::ui_rect(REGION_TEXT, response.rect);
        // Ask until the field HOLDS focus, not once: the first frame races the
        // pointer release that opened the window. Bounded by
        // [`FOCUS_ATTEMPT_FRAMES`] so it never fights the operator's own click
        // (Cancel included), and counted only while the OS window has focus,
        // which the platform may grant late or never.
        let window_focused = pdfcer_gui_dialoghost::pointerscripted::window_takes_keys(ui.ctx());
        // The focus state machine, published: a field that never takes focus
        // looks normal from outside, and these four numbers tell "never
        // asked", "lost the race" and "the window lost focus" apart.
        crate::diag::trace_on_change("text-annot-field", || {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!(
                // ui-text-exempt: diagnostic trace, never displayed.
                "has_focus={} once={} attempts={} window_focused={window_focused}",
                response.has_focus(),
                self.focused_once,
                self.focus_attempts
            )
        });
        if !self.focused_once {
            if response.has_focus() {
                self.focused_once = true;
            } else if window_focused && self.focus_attempts < FOCUS_ATTEMPT_FRAMES {
                self.focus_attempts += 1;
                response.request_focus();
            }
        }
        ui.label(egui::RichText::new(t::bound(self.kind)).small().weak());
    }

    /// **The sticky note's icon chooser**, for the one kind that has a `/Name`
    /// picture.
    fn icons(&mut self, ui: &mut Ui) {
        if self.kind != TextAnnotKind::Sticky {
            return;
        }
        ui.add_space(8.0);
        ui.label(t::sticky_icon_heading());
        let top = ui.cursor().min;
        for icon in STICKY_ICONS {
            ui.radio_value(&mut self.icon, icon.clone(), t::sticky_icon_label(icon));
        }
        crate::diag::ui_rect(REGION_ICON, egui::Rect::from_min_max(top, ui.cursor().min));
        ui.label(egui::RichText::new(t::sticky_icon_bound()).small().weak());
    }
}

#[path = "textannot_attach.rs"]
mod attach;
pub use attach::REGION_ATTACH_ICON;

#[path = "textannot_sound.rs"]
mod sound;
pub use sound::{REGION_SOUND_DOWNMIX, REGION_SOUND_ICON, REGION_SOUND_RESAMPLE};

#[path = "textannot_screen.rs"]
mod screen;
pub use screen::{REGION_SCREEN_TEMP, REGION_SCREEN_TRIGGER, REGION_SCREEN_TYPE};

#[path = "textannot_caret.rs"]
mod caret;
pub use caret::REGION_CARET_PARAGRAPH;

#[path = "textannot_stamps.rs"]
mod stamps;

#[path = "textannot_size.rs"]
mod size;
use size::{MIN_WINDOW_PTS, custom_extra_pts, opening_position, window_size};

#[cfg(test)]
#[path = "textannot_tests.rs"]
mod tests;
