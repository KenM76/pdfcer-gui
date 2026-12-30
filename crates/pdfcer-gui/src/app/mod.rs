//! # app — the one owner of state, and the shape of a frame
//!
//! [`PdfcerApp`] is the single owner of everything the shell knows. There is
//! no global, no `thread_local`, no second source of truth: if it is state,
//! it is reachable from here, and if it is reachable from here it has one
//! owner. That is what makes the action funnel in [`actions`] enforceable —
//! a widget cannot mutate a document it has no path to.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/mod.md`.

pub mod actions;
/// **Making Windows open PDFs with pdfcer** (O173) — the registry
/// registration that puts this build in Windows' list of PDF programs, and the
/// deep link to the Windows page where the operator confirms it. Its header
/// carries why the second half cannot be automated on Windows 10/11 and why
/// `reg.exe` was chosen over the registry API under `#![forbid(unsafe_code)]`.
pub use pdfcer_gui_base::assoc;
/// The blank-A4 template `file.new` parses, in `pdfcer-gui-base`.
pub use pdfcer_gui_base::blank;
pub mod cache;
/// The wall clock, in `pdfcer-gui-base`; re-exported so `app::clock` names it.
pub use pdfcer_gui_base::clock;
pub mod conditions;
mod construct;
pub mod dispatch;
/// How a path gets from an operator — or from a scripted harness — to
/// [`actions::Action::Open`]. The picker, the diagnostics seam that answers
/// it without a human, and the dirty-document rule.
/// **Files dragged onto the window.** Nothing in this shell read
/// `dropped_files` until 2026-08-19, so a dropped file did nothing, silently —
/// and a drop that is ignored teaches an operator that the program does not
/// accept drops, which is a conclusion they will not revisit.
pub mod dropped;
/// **Where on the window a file was dropped**, which the toolkit discards.
pub use pdfcer_gui_pages::filedrag;
/// Title bars in the effective light or dark mode.
pub(crate) mod caption;
pub use pdfcer_gui_files as files;
#[cfg(test)]
mod files_tests;
/// The three Format ▸ Font controls the ribbon cannot draw itself — a face
/// chooser, a size field and a colour swatch. See its header for why the
/// greying and the tooltips are this crate's job for a custom item and the
/// shell's for a command.
mod fontband;
/// Turning the operator's font folders into donors an embed can use — the half
/// of font embedding the engine says is the shell's. See its header for why
/// pdfcer never goes looking on its own.
pub use pdfcer_gui_base::fontlibrary as fonts;
/// The face and size the Font controls show for the letters a press acts on.
pub(crate) use pdfcer_gui_textedit::fontlook;
/// The five Format ▸ Markup controls the ribbon cannot draw itself — two colour
/// swatches, a width field, an opacity field and an arrowhead chooser, which
/// restyle a mark that is already on the page. [`fontband`]'s twin, with the
/// same four obligations and the same park-and-report contract; see its header
/// for what differs, and for why R9 makes this group **absent** where the Font
/// group greys.
pub mod markupband;

/// Drawing the Find overlay, with Replace where content may be edited.
mod findbar;
/// The per-frame update — `eframe`'s entry point, and the one order the
/// frame's eleven steps may happen in.
///
pub mod frame;
pub mod gating;
pub mod keyboard;
pub mod keyclaim;
/// The **optional-content override** — `hidden_layers`, `set_hidden_layers`,
/// `set_layer_visible`, `reset_layers`. Split out of [`state`] on 2026-09-01
/// under R2, when that file reached the 1,500-line ceiling. Its header carries
/// the three-state rule that `Option<BTreeSet<ObjId>>` encodes, and why
/// `reset_layers` and `set_hidden_layers(∅)` are different acts.
// Opening a document, closing it, and the three ways an open can fail. Split
// from `state.rs` under R2 along the seam those two subjects already drew:
// that file is *what an open document is*, this one is *the document's lifetime
// on the application*.
mod lastview;
pub mod lifecycle;
pub mod modes;
/// The View ▸ Display blend slider — the one control on that tab the ribbon
/// cannot draw itself. [`fontband`]'s and [`markupband`]'s sibling in shape
/// and their opposite in consequence: this one edits what is on screen and
/// nothing else, so it reports a number instead of a handler token. See its
/// header.
mod ocrband;
/// The sentences a file earns the moment it opens: a wrapper, an action that reaches out.
pub mod opennotes;
/// The overprint default, applied as a document opens.
mod overprintopen;
pub mod pace;
pub mod panels;
pub mod paneltoggles;
/// Edits to a document kept under RC4, on request only.
pub use pdfcer_gui_docprops::rc4;
/// Edits an encrypted document refuses, and reopening it for its owner password.
pub mod unlock;
/// The Edit ▸ Content word-gap slider; reports a ratio on release.
mod wordgapband;
/// The **selection filter**, on disk — where it lives, and why it is written
/// immediately where the dock layout is debounced.
pub use pdfcer_gui_base::pickstore;
pub use pdfcer_gui_chrome::dockpersist as persistence;

pub mod prefs;
/// The documents this operator had open: the capped, persisted list and the
/// ribbon control that draws it.
/// **Closing the program without losing anybody's work** —
/// `OPERATOR_REQUESTS.md` O102. The window's ✕ had no prompt at all: eframe's
/// close request was never read, so one keystroke ended the process with every
/// unsaved document still unsaved. Its header carries why the cycle is derived
/// from the document set each frame rather than remembered as a queue.
pub mod quitting;
/// The shell's OWN preferences — how pdfcer draws, as distinct from how it
/// reads and writes PDFs.
pub use pdfcer_gui_base::reachout;
/// The left rail — the permanent strip down the left dock's outer edge.
/// `OPERATOR_REQUESTS.md` O123 part 7.
pub use pdfcer_gui_chrome::rail;
pub use pdfcer_gui_chrome::recentfiles as recent;
#[cfg(test)]
mod recent_tests;
/// Writing a copy of the open document to a file the operator names — the body
/// of `file.save_copy`. Why the save mode is **incremental**, why nothing on
/// `OpenDoc` moves when one succeeds, and why the picker runs in the apply
/// phase rather than in the dispatcher.
pub mod save;
pub use pdfcer_gui_pages::spinnerdraft;

/// The operator's configuration, and the **funnel** that makes it reach the
/// engine.
pub mod settings;

/// **More than one document open at once** — the tab arithmetic behind the
/// document strip, and what switching between documents forgets.
///
pub mod documents;

/// The **document tab strip** — the surface `documents` is drawn on.
pub mod doctabs;

/// The host half of the Settings window — what pressing Save, Cancel or
/// Restore defaults actually does, and the order the four consequences of a
/// Save happen in.
pub mod settings_window;

/// The per-frame raster decision and the strip's scheduling.
pub mod settle;

/// The live link: verbs a connected program may send.
pub mod remote;
pub mod siblings;

pub mod state;
pub mod status;

mod phone;
mod phonepanels;
/// **The three regions the application draws** — the ribbon band, the docks
/// and the central area.
///
pub mod surfaces;

/// **The windows outside the application window** — one child viewport per
/// floating panel, and the coordinate questions being in another window
/// forces.
pub mod floats;
/// Properties comes forward for the tool or object in hand.
pub mod forward;
/// Which signature boxes the document records as hand-signed.
pub mod handsigned;
/// The sentence that says how to leave a page-only window.
pub(crate) mod pageonly;
/// The signing strip: *Signed N of M* and Next, over the page (O269).
pub mod signstrip;
/// **Which runs a Format command acts on** - one answer, two gestures.
pub(crate) use pdfcer_gui_textedit::operand as textoperand;
/// **The one-line tool status** — `OPERATOR_REQUESTS.md` O123.
pub mod toolstatus;
/// Read mode and full screen — the two View ▸ Window verbs that change the
/// shape of the application rather than anything about the document.
pub use pdfcer_gui_base::windowshape as window;
#[cfg(test)]
mod window_tests;

use state::Status;

/// Named region: the whole central panel, in window logical points.
const REGION_CENTRAL_PANEL: &str = "central-panel"; // ui-text-exempt: trace region name, never displayed

/// Named region: the one-sentence explanation shown when nothing is open, or
/// when the document could not be opened.
const REGION_STATUS_MESSAGE: &str = "status-message"; // ui-text-exempt: trace region name, never displayed

/// Trace slot: what the dock drew this frame.
const DOCK_SLOT: &str = "dock"; // ui-text-exempt: trace slot name, never displayed

/// Trace slot: the drop offer a drag over the dock is being shown.
const DOCK_DROP_SLOT: &str = "dock-drop"; // ui-text-exempt: trace slot name, never displayed

/// Trace slot: the window a drag carried outside the dock would open.
const DOCK_TEAR_SLOT: &str = "dock-tear"; // ui-text-exempt: trace slot name, never displayed

/// The whole application state.
pub struct PdfcerApp {
    /// What, if anything, is open — **the document the operator is looking
    /// at**, when several are open.
    ///
    pub status: Status,

    /// **The other open documents**, in tab order with the active one removed.
    ///
    /// Empty for the whole life of a single-document session, which is what
    /// makes the encoding free when it is not being used.
    ///
    /// The invariant, stated once and asserted by
    /// [`PdfcerApp::document_count`]: *if this is non-empty, [`Self::status`] is
    /// not [`Status::Empty`]*. Nothing outside [`documents`] may write it —
    /// the two functions there that flatten and rebuild the pair are the only
    /// code that knows the encoding.
    pub parked: Vec<Status>,

    /// **Which tab position [`Self::status`] occupies.**
    ///
    /// `0` whenever nothing is open, and always `< document_count()`
    /// otherwise. It is a position in the operator's strip, not an index into
    /// [`Self::parked`] — see [`documents`] §1 for the picture.
    pub active_slot: usize,
    /// **Whether a quit is in progress** — `OPERATOR_REQUESTS.md` O102.
    ///
    /// One boolean. The cycle's queue is derived from the document set every
    /// frame rather than remembered, because a remembered queue is a second
    /// model of that set and every answer in the cycle — a save, a discard, a
    /// close — changes it. See [`quitting`].
    pub quitting: quitting::Quitting,

    /// The shell definition — tabs, groups, modes, QAT, keymap — as data.
    ///
    /// Built once at start-up by merging the compiled-in layer with any
    /// operator customization, then never mutated by a frame. It is the
    /// single source of truth for *where a command appears*; the registry
    /// below is the single source of truth for *what exists at all*.
    ///
    /// `None` only if the built-in manifest failed to validate, which is a
    /// programming error rather than an operator-reachable state: the
    /// ribbon then does not render and the status surface says why. It is
    /// deliberately not a `panic!` — a validation bug in one tab should not
    /// cost the operator the ability to open and read a document.
    pub shell: Option<egui_shell::manifest::Shell>,

    /// Every command this build actually has.
    ///
    /// **This is how a removable capability disappears** (`R8`,
    /// `SHELL_FRAMEWORK.md` §5b): a component that is not compiled in
    /// registers nothing, the manifest item naming it resolves to no
    /// command, and the item is dropped. No `#[cfg]` reaches the ribbon,
    /// and a future DLL-loaded module registers through this same call.
    pub commands: egui_shell::commands::CommandRegistry,

    /// Which tab and which mode are showing. Survives frames; does not
    /// survive a restart until layout persistence lands at S3.
    pub ribbon: egui_shell::ribbon::RibbonState,

    /// The phone layout's tool sheet. See [`egui_shell::ribbon::phone`].
    pub phone: egui_shell::ribbon::phone::PhoneState,

    /// The dock panel open as a sheet in the phone layout.
    pub phone_panel: Option<egui_shell::dock::PanelId>,

    /// Which panels exist, and what they are called.
    ///
    /// The dock is generic over an opaque `PanelId`; this is where those
    /// ids acquire a label and a tooltip. It is the panel-side twin of
    /// [`Self::commands`], and it disappears the same way: a panel whose
    /// capability is not compiled in is never registered, so the dock
    /// drops the tab that named it and reports why.
    pub panel_registry: egui_shell::dock::PanelRegistry,

    /// Where the panels are, and which of them is on top of each stack.
    ///
    /// Owned by the operator, not by the application — it is the thing
    /// layout persistence saves and a named workspace restores.
    pub dock: egui_shell::dock::DockState,

    /// **The panel a `dock.tab` menu row was chosen on**, parked for
    /// exactly one dispatch.
    ///
    /// A command id is a verb with no noun, and three of the four panel
    /// layout verbs (`view.panel_float`, `_dock`, `_close`) act on *the
    /// panel the operator right-clicked*. This is the noun.
    ///
    /// It is written on the line before `dispatch_token` and **taken**, not
    /// read, by the arm that uses it — see
    /// [`crate::app::dispatch::panels`], whose header carries the two
    /// alternatives that were rejected (thirty-six suffixed commands, or a
    /// `HandlerToken` that carries data and thereby breaks saved key
    /// bindings) and why the pairing is exact rather than nearly right.
    ///
    /// `None` between dispatches, always. A parked operand that survived
    /// its dispatch would be handed to whatever command ran next, which is
    /// how a Close meant for one panel comes to act on another.
    pub dock_menu_panel: Option<egui_shell::dock::PanelId>,

    /// Which mode is active, and each mode's remembered arrangement.
    pub modes: crate::app::modes::Modes,

    /// Where the arrangement is written, and when.
    ///
    /// Beside `settings.txt` in the same directory `pdfcer-core` resolves,
    /// never a location computed here — so it inherits the portable-first
    /// ordering and the writability probe. Debounced: one splitter drag is
    /// one write, and a continuous drag cannot starve the write out.
    pub layout: crate::app::persistence::LayoutStore,

    /// **The documents this operator had open**, newest first, persisted
    /// beside the layout in the directory `pdfcer-core` resolves.
    ///
    /// On [`Self`] rather than on [`state::OpenDoc`] by the rule this struct's
    /// own header states: state that dies with the document lives on the
    /// document, state that outlives it lives here. A recent list that died
    /// with the document would be a list of one.
    ///
    /// Written by exactly one call site — [`PdfcerApp::open_path`], on a
    /// successful open — and read by the `recent_files` ribbon item and by
    /// the `file.recent` dispatch arm.
    pub recent: crate::app::recent::RecentFiles,

    /// **The document tab a context menu was opened on**, for the length of
    /// one dispatch.
    ///
    /// `window.close_document` and `window.close_other_documents` act on the
    /// tab that was **right-clicked**, not on the one on screen — which is what
    /// every tab context menu on this desktop does, and what makes them
    /// different commands from `file.close`.
    ///
    /// Parked rather than carried, in the same shape and for the same reason
    /// as [`Self::recent_choice`]: `egui_shell`'s menu reports the operator's
    /// intent as a `HandlerToken` and nothing else, so it has no channel for an
    /// operand. Set immediately before the dispatch and cleared immediately
    /// after, so it can never be read by a command that did not come from a
    /// tab.
    pub tab_menu_target: Option<usize>,

    /// **A `Close others` sequence waiting on an unsaved-edits answer**, and
    /// the tab it is keeping.
    ///
    /// `None` for all but the handful of frames between one document's
    /// question and the operator's answer. See
    /// [`PdfcerApp::apply_close_other_documents`], which parks it, and
    /// [`PdfcerApp::resume_after_unsaved`], which picks it up.
    ///
    /// A **slot**, kept in step by the loop that parks it, rather than a
    /// path or an identity. The alternative was tried on paper and does not
    /// work: a created document's path is a *name*, so an identity keyed on it
    /// cannot find an `Untitled 2.pdf`, and *"close the others and keep my
    /// unsaved scratch document"* is precisely the case that must not close the
    /// wrong thing.
    ///
    /// Cleared at the top of every close arm, so a cancelled sequence cannot
    /// be picked up later by an unrelated question. A cancel produces no
    /// answer, so it never resumes on its own; the clear is what stops it
    /// waiting around for one that belongs to somebody else.
    pub closing_others: Option<usize>,

    /// **The window title as it was last set**, so it is set again only when
    /// it changes.
    ///
    /// A viewport command is a message to the windowing system; sending one
    /// sixty times a second to assert a string that has not moved is waste
    /// that shows up as work on the platform's own thread rather than in this
    /// process's profile, which makes it the kind of waste nobody finds. One
    /// `String` comparison per frame is the price of not doing that.
    ///
    /// Empty at start-up, which is not a title anything sets — so the first
    /// frame always sends one, and the static title from the viewport builder
    /// is replaced by the derived one immediately.
    pub last_window_title: String,

    /// **How many documents `file.new` has made this session.**
    ///
    /// The ordinal in `Untitled 1.pdf`, `Untitled 2.pdf`, … — see
    /// [`crate::text::files::untitled`] for why they are numbered at all
    /// (a drawing program and SolidWorks number theirs; Acrobat does not) and
    /// [`PdfcerApp::new_document`] for where it is incremented.
    ///
    /// On [`Self`] rather than on [`state::OpenDoc`] by this struct's own
    /// rule: state that dies with the document lives on the document, state
    /// that outlives it lives here. A counter that died with the document
    /// would count to one forever.
    ///
    /// Deliberately **not persisted**, unlike [`Self::recent`] and
    /// [`Self::layout`]. It exists so that two documents created in one run
    /// are distinguishable — on screen and, more usefully, in the trace of a
    /// driven run — and an operator returning tomorrow has no use for
    /// yesterday's numbering. Restarting starts again at one, which is what
    /// a drawing program and SolidWorks both do.
    pub created_documents: u32,

    /// The recent document the operator picked **this frame**, waiting for
    /// the command that acts on it.
    ///
    /// # Why a field and not a direct action
    ///
    /// The Recent menu is drawn inside the ribbon's custom-item renderer,
    /// which the shell requires to report intent as an
    /// `egui_shell::HandlerToken` and nothing else — it has no channel for an
    /// operand. So the operand is parked here for the length of one frame and
    /// the token is returned, which sends the choice through
    /// [`Self::dispatch_command`] — the same choke point a ribbon click, a
    /// chord and a context-menu row reach.
    ///
    /// That is the same shape as `file.open`, deliberately: the dialog picks
    /// the operand, the command is the verb. It is emphatically *not* a
    /// half-finished intent living across frames — [`Self::ribbon_band`] sets
    /// it and dispatches in the same statement pair, and the `file.recent`
    /// arm `take`s it, so it is `None` again before the frame ends.
    pub recent_choice: Option<std::path::PathBuf>,

    /// **The text-style change the operator made in the Format ▸ Font group
    /// this frame**, waiting for the command that acts on it.
    ///
    /// # Why a second parking slot rather than a direct action
    ///
    /// [`Self::recent_choice`]'s reasoning, applied to three more controls and
    /// for exactly the same structural reason: the face chooser, the size
    /// field and the colour swatch are `Item::Custom`s, drawn inside the
    /// ribbon's custom-item renderer, and the shell requires that renderer to
    /// report intent as an `egui_shell::HandlerToken` and nothing else. A
    /// token has no room for an operand, and "Helvetica-Bold" is an operand.
    ///
    /// So the change is parked here for the length of one frame and the
    /// command's token is returned, which sends it through
    /// [`Self::dispatch_command`] — the same choke point a ribbon click, a
    /// chord and a context-menu row reach, and therefore the same place the
    /// operand is turned into an `Action::TextStyle` for `format.bold` and
    /// `format.italic`, which need no parking because their operand is the
    /// button they are.
    ///
    /// **The page and the runs are deliberately NOT parked with it.** They
    /// are re-read from `doc.text_selection` in the dispatch arm, so all five
    /// Font commands derive their operand the same way and a chord route that
    /// never touched the ribbon gets the same answer as a click. Parking the
    /// runs as well would make the custom controls the only ones that could
    /// work, which is the shape of *"two routes, two implementations"* that
    /// `Action::Command` exists to prevent.
    ///
    /// **One slot, not three.** Two of these controls cannot be operated in
    /// one frame: each commits on a discrete, exclusive gesture — a click in a
    /// combo popup, a drag release, a colour accepted — and the pointer is in
    /// exactly one of them. `Vec` here would be a container whose second
    /// element is unreachable, which reads as a case that was handled and was
    /// not.
    ///
    /// Emphatically not a half-finished intent living across frames:
    /// [`Self::ribbon_band`] sets it and dispatches in the same statement
    /// pair, and the arm `take`s it, so it is `None` again before the frame
    /// ends.
    pub font_change: Option<crate::app::actions::textstyle::StyleChange>,

    /// **The Format ▸ Markup control the operator just used, and the mark it is
    /// about**, parked for the length of one frame.
    ///
    /// [`Self::font_change`]'s twin in every respect but one, and that one is
    /// the reason it carries a second value. See that field's note for the
    /// whole argument — a `HandlerToken` has no room for an operand, the
    /// control reports and the command acts, and a `Vec` here would be a
    /// container whose second element is unreachable because the pointer is in
    /// exactly one control per frame.
    ///
    /// # Why the TARGET is parked here and the Font group's page and runs
    /// are not
    ///
    /// `font_change`'s own note is explicit that the page and the runs are
    /// deliberately re-read in the dispatch arm, so that all five Font commands
    /// derive one operand one way and a chord gets the same answer as a click.
    /// That argument holds there because the operand — *which runs does a
    /// restyle act on* — is a **rule** with a stated definition
    /// (`selection.runs(edit_epoch)`), and a rule stated twice is a rule that
    /// diverges.
    ///
    /// Here the operand is not a rule. It is *the annotation the swatch was
    /// showing the colour of*, and the control has already read it out of the
    /// session to draw itself. Re-deriving it in the dispatch arm would open a
    /// gap this surface cannot afford: `app::markupband` reads
    /// `doc.selection.annot()` while drawing, the dispatcher would read it
    /// again after the frame's input has been applied, and a click that landed
    /// on the canvas in the same frame — deselecting, or selecting a different
    /// mark — would send the operator's colour to a mark they were no longer
    /// looking at. `MarkupStyleChange` is not undoable in halves; a restyle
    /// applied to the wrong annotation is a wrong document.
    ///
    /// ⇒ The dispatch arm re-derives nothing and **verifies** instead: it takes
    /// this pair and checks the parked target is still what the selection
    /// names, declining to the trace if it is not. One operand, read once, at
    /// the moment the operator chose it.
    ///
    /// Not a half-finished intent living across frames: `Self::ribbon_band`
    /// sets it and dispatches in the same statement pair, and the arm `take`s
    /// it, so it is `None` again before the frame ends.
    pub markup_change: Option<(
        pdfcer_gui_base::annotselection::AnnotTarget,
        crate::app::markupband::MarkupEdit,
    )>,

    /// The panels' own working state: the page decomposition and the font
    /// inventory, both of which are caches with no equivalent in
    /// `pdfcer-core`.
    ///
    /// **The caches moved onto `OpenDoc` at S4, and `DocKey` was deleted
    /// rather than repaired** — an identity key exists only because a cache
    /// outlives the thing it describes, and inside `OpenDoc` the document's
    /// own lifetime bounds it. What is left here is genuinely panel-view
    /// state: scroll positions, expansion, focus. `open_path` forgets it,
    /// which is why it needs no key of any kind.
    pub panels: crate::panels::PanelsState,
    /// What Properties last had to show and the tab it covers.
    pub forward: forward::Forward,

    /// **The Find bar's state** — the query, the search options, whether the
    /// bar is on screen, and the last search's hits.
    ///
    /// Here rather than on [`state::OpenDoc`] by this struct's own rule, and
    /// the rule cuts *through* the subject rather than around it: the query
    /// and the options outlive a document (closing one file and opening
    /// another is the likeliest moment to search for the same term again),
    /// while the hits do not. So the state lives here beside
    /// [`Self::panels`], with the same `forget_document` seam for the half
    /// that dies — and the one piece that is genuinely per-document, the
    /// pending scroll-to-a-hit, lives on `OpenDoc` as `find_reveal`.
    ///
    /// See `crate::find`'s header for the wildcard trap this module exists to
    /// avoid, for why the bar is docked rather than floating over the canvas,
    /// and for what an edit does to a hit list.
    pub find: crate::find::FindState,

    /// **What a click on the page is allowed to land on** — the operator's
    /// selection filter (`OPERATOR_REQUESTS.md` O17).
    ///
    /// Here rather than on [`state::OpenDoc`], by this struct's own rule and
    /// for the same reason [`Self::find`] is: it is a statement about **how
    /// the operator works**, not about a document. Somebody who has switched
    /// the drawing's line work off to reach a buried label wants it still off
    /// when they open the next sheet — closing a file is not a reason to
    /// undo a decision about how you point at things. It is persisted across
    /// sessions for the same reason, and by the same argument
    /// `crate::app::persistence` makes about the dock layout: *a
    /// rearrangeable thing that forgets itself each restart is worse than a
    /// fixed one*, because it charges the rearrangement every session and
    /// teaches the operator not to bother.
    ///
    /// There is therefore **no `forget_document` seam** for this field, and
    /// its absence is deliberate rather than an omission.
    ///
    /// See [`pdfcer_gui_base::pick`] for why the filter is subtractive, why
    /// that makes its default a guarantee rather than a choice, and why it
    /// composes with the mode's capabilities as an `AND`.
    pub pick_filter: pdfcer_gui_base::pick::PickFilter,

    /// The modal dialogs — currently Print, and the place any other lands.
    ///
    /// Held on the application rather than inside the command arm that
    /// opens it because a dialog outlives the click: it is shown once per
    /// frame from [`Self::update`], **after** the canvas and the docks, so
    /// that it draws over them rather than under.
    ///
    /// That ordering is the one thing about this field worth remembering.
    /// It is also the single exception to the "nothing floats over the
    /// canvas" stance, and an intentional one: a *modal* is not a floating
    /// panel — it takes the frame, does one job, and leaves. The stance is
    /// about surfaces that hover over a document you are still working in.
    pub dialogs: crate::dialogs::DialogsState,

    /// The operator's answers to the thirteen questions the PDF standard
    /// declines to answer, live.
    ///
    /// # This is the LIVE configuration, not what is on disk
    ///
    /// The distinction is load-bearing in one direction: when a save to disk
    /// fails, the session still adopts the choice and says it will not survive
    /// a restart. So this field can be ahead of the file, never behind it, and
    /// the Settings window opens a draft from **this** rather than from a
    /// re-read — an operator whose last save failed must be shown what pdfcer is
    /// actually doing, not what it wished it had written.
    ///
    /// Nothing reads these fields directly. Every consumer goes through
    /// [`crate::app::settings::SettingsExt`], which is enforced by a `syn`
    /// check rather than by convention — see that module's header for the nine
    /// settings the old shell persisted and never honoured.
    pub settings: pdfcer_settings::Settings,

    /// Where [`Self::settings`] is written, resolved once at start-up.
    ///
    pub settings_store: pdfcer_settings::StoreLocation,

    /// **The colour and width the next markup is authored with.**
    ///
    /// `RIBBON_IA.md` §5.5's Style group, which this shell shipped without: the
    /// pen was two hard-coded constants and the manifest's `colour_swatch` item
    /// was declared and never built, so the group rendered an empty caption.
    /// §5.5 named the consequence in advance — *"which is why a placed markup
    /// feels final"* — and it is half of what the operator reported.
    ///
    /// **On the application, not on `OpenDoc`.** A pen is a tool setting, and
    /// an operator who picks green expects the next rectangle to be green in
    /// whatever file they draw it in, exactly as a pencil does not change
    /// colour when you turn the page. See `canvas::markup::pen`'s header for
    /// why it is also not in the settings file.
    pub pen: pdfcer_gui_annots::markup::pen::Pen,

    /// **The last form-field settings the operator accepted**, for the next
    /// placement — their *"remember last settings"* of 2026-08-26.
    ///
    /// Beside the pen and for the same reason: this is a **tool setting**, so
    /// it belongs to the operator and their session, not to a document. Someone
    /// who turns the border off expects the next field to have no border
    /// whatever file they place it in, exactly as a pen does not change colour
    /// when you turn the page.
    ///
    /// …and, like the pen, deliberately **not** written to `userdata`. See
    /// `pdfcer_gui_base::formdraft::Remembered`: a remembered setting that
    /// survived a restart would silently govern a different document days
    /// later, which is the shape of a setting nobody can find the source of.
    pub form_defaults: pdfcer_gui_base::formdraft::Remembered,

    /// **The shell's own preferences** — render quality and the zoom settle
    /// delay. See [`prefs`] for why these are not in the engine's settings
    /// store, and for the five commissioned neighbours that turned out to have
    /// nothing behind them.
    pub prefs: prefs::Prefs,

    /// The live link to another program; see [`remote`].
    pub remote: remote::Link,
    /// The other pdfcer-gui windows, and documents moving between them.
    pub siblings: siblings::Siblings,

    /// **The Acrobat this machine has, resolved once** —
    /// `OPERATOR_REQUESTS.md` **O122**.
    ///
    /// `None` means the button beside the mode selector is not drawn at all.
    /// See [`crate::acrobat`] for how it is found, and
    /// [`crate::shell::manifest::ACROBAT_AVAILABLE`] for why absence is a
    /// `visible_when` rather than a greying.
    ///
    /// # Cached, not asked per frame, and recomputed on exactly one event
    ///
    /// Resolving spawns `reg.exe` up to five times — three `App Paths` roots
    /// and two class lookups. At sixty frames a second that is not a cost, it
    /// is a fault. So it is answered once at start-up and again when the
    /// operator saves Settings, which is the only thing that can change the
    /// answer from inside pdfcer. See [`Self::refresh_acrobat`].
    ///
    /// The one thing it deliberately does NOT notice is Acrobat being
    /// installed while pdfcer is running. That is a real gap and a small one:
    /// the remedy is restarting pdfcer, which somebody who has just run an
    /// Adobe installer is being asked to do anyway. Watching the registry for
    /// it would be a background thread and a file-system notification for an
    /// event that happens once in the life of a machine.
    ///
    /// It is **one** value rather than two — a condition and a path —
    /// because those two must never disagree. A build where the condition said
    /// *available* and the launch path said something else would draw a button
    /// that starts the wrong program, and the two would be edited in different
    /// files by different people.
    pub acrobat: Option<crate::acrobat::Viewer>,

    /// The draft the Settings window is editing, if it is open.
    ///
    /// `None` is the normal state and the window renders nothing. `Some` is
    /// both "the window is open" and "here is the working copy" — one field,
    /// because two would admit the state where a window is open with no draft
    /// behind it.
    pub settings_draft: Option<crate::dialogs::settings::Draft>,

    /// A dynamic XFA form has just opened, so Form preview opens on the next
    /// frame, where there is a context to open it with.
    pub form_preview_due: bool,

    /// This application's own top-level window, as a raw `HWND` cast to
    /// `isize`. `None` when the platform did not report one.
    ///
    /// # Why the shell holds a platform handle at all
    ///
    /// For exactly one purpose: to **own** the driver's printer-properties
    /// dialog, which is a modal window Windows creates on our behalf when
    /// `pdfcer-print` calls `DocumentProperties` with `DM_IN_PROMPT`.
    ///
    /// An unowned modal is not a cosmetic problem. It can fall behind the
    /// application's own window, at which point the operator sees a frozen
    /// pdfcer with no visible dialog and no way to dismiss the thing blocking
    /// it. The handle is what tells Windows to keep it in front.
    ///
    /// # Why it is captured once, at start-up
    ///
    /// `eframe::Frame` also carries it and is available every frame, which
    /// would mean threading a `&Frame` down through the dialog stack to the
    /// one button that needs it. Captured here it is a plain `isize` — `Copy`,
    /// `'static`, nothing borrowed — and the window it names is created before
    /// the first frame and lives as long as the process.
    ///
    /// # Why `isize` and not a handle type
    ///
    /// Because `pdfcer-print` takes an `isize`, deliberately: *"no windowing
    /// dependency is added — `parent` is a raw window handle the caller
    /// already owns, passed as an integer, and this crate never creates a
    /// window."* A crate that must stay free of a windowing dependency cannot
    /// name a windowing type in its signature, and this is the shell holding
    /// up its end of that.
    pub window: Option<isize>,
}

/// The raw `HWND` behind an eframe window, as an `isize`.
#[must_use]
pub fn window_handle(source: &impl raw_window_handle::HasWindowHandle) -> Option<isize> {
    match source.window_handle().ok()?.as_raw() {
        raw_window_handle::RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
        _ => None,
    }
}

impl PdfcerApp {
    /// **Ask the machine about Acrobat again.**
    pub fn refresh_acrobat(&mut self) {
        self.acrobat = crate::acrobat::resolve(
            &crate::acrobat::windows::Windows,
            Some(&self.prefs.acrobat_path),
        );
        crate::diag::trace(|| match &self.acrobat {
            // ui-text-exempt: diagnostic trace, never displayed.
            Some(viewer) => format!(
                "acrobat-resolved edition={:?} source={:?} path={:?}",
                viewer.edition, viewer.source, viewer.path
            ),
            // ui-text-exempt: diagnostic trace, never displayed.
            None => "acrobat-resolved none".to_owned(),
        });
    }
}

/// One-time egui configuration that must happen before the first frame.
pub fn configure_context(ctx: &egui::Context) {
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    if let Some(script) = pdfcer_gui_base::pointerscripted::PointerScript::from_env() {
        ctx.add_plugin(script);
    }
    // Dialogs drawn inside the main window, so a driven screenshot of it
    // shows them: eframe screenshots no immediate viewport.
    if std::env::var_os("PDFCER_DIAG_EMBED").is_some() {
        ctx.set_embed_viewports(true);
        crate::diag::trace(|| "diag-embed-viewports".to_owned()); // ui-text-exempt: diagnostic trace
    }
    // After the script, so a driven Tab is claimed exactly as an OS one is.
    ctx.add_plugin(keyclaim::KeyClaim::default());
}

/// The application's own tests, including the `test_support` fixtures three
/// other modules build on — which is why the module is `pub(crate)` rather
/// than private.
///
#[cfg(test)]
pub(crate) mod tests;
