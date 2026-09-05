//! # `app::status::decline` — the worded decline: saying that a command did
//! *not* run
//!
//! `FEATURES.md`'s Phase 3 row read *"traced and greyed but never worded"*.
//! `crate::canvas::zoom` has always returned
//! [`ZoomOutcome::NoBounds`]/[`ZoomOutcome::NoCanvas`] and always traced them,
//! and `crate::app::dispatch` has always dropped the value on the floor. This
//! module is the half that was missing: a store, a retirement rule, and one
//! line in the status bar's left half.
//!
//! ## ★ The distinction this module exists to hold: a decline is not a
//! disclosure
//!
//! The bar's left half already carries two rule-4 sentences
//! ([`super::fill_disclosure`], [`super::edit_disclosure`]) and they are a
//! different **speech act** from this one:
//!
//! | | says | is true because |
//! |---|---|---|
//! | disclosure | *this happened, and here is the part you cannot see* | a document changed |
//! | decline | *this did not happen* | a document did **not** change |
//!
//! They share the *place* and the *discipline* — the same
//! [`super::disclosure_line`], the same named-region publication, the same
//! R128 fixed row — and they share nothing else. In particular they must not
//! share a store, and the wording must diverge too: *"Nothing to zoom to"* is
//! not *"About your last edit: …"*. One slot and one wording for both would
//! make a completed gesture and a refused one wear the same sentence in the
//! same place, which is **worse than the trace-only state this replaces**.
//!
//! ## ★★ Why this is NOT keyed on [`crate::app::state::OpenDoc::edit_epoch`]
//!
//! The epoch key is what makes the two disclosures safe, and it is exactly
//! what would make this one wrong. Three independent reasons, any one of them
//! sufficient:
//!
//! 1. **A decline changes no document, so the epoch never moves.** The
//!    disclosures retire because the *next edit* bumps the epoch past them,
//!    with no code remembering to clear anything. A decline produces no edit,
//!    so an epoch-keyed decline would never retire — it would still read
//!    "Nothing to zoom to" forty gestures later, which is the precise inverse
//!    of the property that makes the edit disclosure safe.
//! 2. **A decline must be repeatable.** Pressing the chord twice with nothing
//!    selected is **two events**, and the operator needs the second to
//!    register. An epoch key cannot express a repeat, because by construction
//!    nothing changed between the two — the key is identical, so the second
//!    press is indistinguishable from the first never having been retired.
//!    `crate::canvas::zoom::trace_outcome` makes the same ruling on the trace
//!    channel and states it in the same words: *"two identical zoom commands
//!    are two events, and a gate that silenced the second would make a harness
//!    unable to tell a command that ran twice from one that ran once."*
//! 3. **They are different speech acts** — see the table above.
//!
//! ## ★ The precedent that IS right: `page_box`'s clamp note
//!
//! [`super::page_box`] already has a note that is retired **by the operator's
//! next act** rather than by an epoch. Its rule is *"the note is true while
//! you are still where it put you"*, and its test is
//! `page_box::tests::a_clamp_note_is_forgotten_once_the_operator_moves_away`.
//! A decline is that shape, and this module is modelled on it. Two halves,
//! and both are needed:
//!
//! - **[`retire`] at the dispatcher.** `crate::app::dispatch` is the one
//!   choke point every command arrives at, which makes it the one place that
//!   knows *"the operator has just invoked something"*. A decline is retired
//!   there, before the arm for the new command runs — so pressing Ctrl+F, or
//!   clicking Fit page, ends the sentence, and re-pressing the zoom chord ends
//!   it and then raises it again, which is reason 2 above made mechanical.
//! - **[`live`]'s still-true filter at the bar.** Not every act is a command:
//!   *selecting something* is a canvas gesture and reaches no dispatcher. So
//!   the bar draws the sentence only while the reason that produced it is
//!   still true, asked through **the same predicate that produced it**
//!   ([`zoom::can_zoom_to_selection`], [`zoom::last_frame`]) rather than
//!   through a second spelling that could drift. A decline can therefore never
//!   become a lie, only stale — and the dispatcher handles stale.
//!
//! The filter is a *filter* rather than a clear, exactly as
//! [`crate::app::actions::last_edit_disclosure`]'s epoch comparison is: state
//! that must be cleared is state that will one day be shown against the wrong
//! document.
//!
//! ## ★ What this module deliberately does NOT word
//!
//! **The raster-ceiling-clamped region zoom is not a decline — it is a partial
//! grant.** [`ZoomOutcome::Zoomed`] carries both the scale that was asked for
//! and the scale that was pinned, and
//! [`ZoomOutcome::ceiling_changed_the_answer`] reports when they differ. It is
//! tempting to word that here. It would be wrong:
//!
//! - the region **is** framed, centred, at the closest scale the page can go
//!   to — the operator got the honest partial answer, not a refusal;
//! - the clamp **already reports itself**, and does so in the one place an
//!   operator is already looking for a scale: the framing verb raises
//!   `Action::ZoomTo` carrying the *clamped* number, so the zoom readout three
//!   controls to the right states the truth on the same frame.
//!
//! Wording it would word a non-event, and would train the operator to read a
//! decline line that fires when nothing was declined — which is how a surface
//! stops being read. The decision is recorded beside
//! [`ZoomOutcome::ceiling_changed_the_answer`] as well, because that is where
//! the next reader will look.
//!
//! ## Why the store is a thread-local
//!
//! The same answer, for the same reason, as
//! [`crate::app::actions::last_edit_disclosure`]'s `LAST_EDIT` and
//! `crate::panels::forms::edit`'s `LAST_FILL`: it *should* be a field on
//! `OpenDoc`, and `crate::app::state` is not this work's to extend — a
//! **territory boundary rather than a design judgement**, stated here so
//! whoever lifts it knows what the preferred shape is.
//!
//! It is nonetheless sound, and rather more obviously so than its two
//! neighbours: this is not document state at all. It records that a command
//! declined; it cannot change a pixel of the page; nothing reads it except a
//! bar deciding whether to draw a sentence; and `eframe`'s update loop is one
//! thread, so the writer and the reader are the same thread while a test on
//! another thread gets its own empty slot rather than another test's
//! leftovers.
//!
//! One thing it does **not** need that its neighbours do: a document
//! identity. A decline that outlived a document close would be filtered out on
//! the next frame anyway, because a freshly-opened document has drawn no page
//! and has nothing selected — which makes the sentence *true* rather than
//! stale — and the first command the operator invokes retires it.

use std::cell::RefCell;

use crate::app::state::OpenDoc;
use crate::canvas::zoom::{self, ZoomOutcome};
use crate::text::status as t;

/// Named region: the worded decline, when one is live.
///
/// Named for the same reason its two disclosure siblings are: the whole
/// requirement of a decline is that it is **on screen and legible**, and
/// `ui-verify` can only assert that about a rect the application published.
/// Matched literally by `tools/ui-verify`, so renaming it silently un-aims
/// whatever check was measuring it.
const REGION_DECLINE: &str = "status-group:decline"; // ui-text-exempt: trace region name, never displayed

// ---------------------------------------------------------------------------
// What was declined
// ---------------------------------------------------------------------------

/// A framing zoom that did not happen, and why.
///
/// A *narrower* type than [`ZoomOutcome`] on purpose: that enum's third
/// variant is a zoom that **did** happen (possibly clamped, which is a partial
/// grant and not a decline — see the module docs), and a store that could hold
/// it would be a store a future edit could word. This one cannot represent a
/// grant at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Declined {
    /// Nothing on the page resolved to a box to frame.
    ///
    /// [`ZoomOutcome::NoBounds`], which `crate::canvas::zoom` raises for three
    /// situations it rules are one from the operator's side — nothing
    /// selected, the selection on another page, or a selection that no longer
    /// resolves after an edit.
    NothingToFrame,
    /// The canvas had not drawn a page, so there was no viewport to frame
    /// anything into. [`ZoomOutcome::NoCanvas`].
    CanvasNotDrawn,
    /// **`file.save_copy` was given a destination and produced no file.**
    ///
    /// The first decline here that is not about zoom, which is why this enum's
    /// two constructors are now [`Declined::of`] (zoom's) and
    /// [`record_save_failure`] (the save's) rather than one. It joins rather
    /// than getting a store of its own for the reason the module header gives
    /// about the two disclosures: a second mechanism beside this one would give
    /// the bar two ways to learn the same *kind* of thing, and the second would
    /// be the one that forgot to retire itself.
    ///
    /// # ★ It is retired by the operator's next act, and by nothing else
    ///
    /// [`Self::still_true`] answers `true` for it unconditionally, and that is a
    /// decision rather than a gap. Its two neighbours have a live predicate to
    /// re-ask — *is something framable now?*, *has the page drawn?* — because
    /// their reasons can stop being true on their own, with the operator doing
    /// nothing. A failed write has no such state: the folder is not going to
    /// reappear on the next frame, and if it did, the sentence would still be a
    /// true report of what happened when the operator pressed Save.
    ///
    /// So it lives exactly as long as [`retire`] lets it — until the next
    /// command — which is `super::page_box`'s clamp-note rule and the one the
    /// module header names as the right precedent. Pressing `Ctrl+S` again
    /// retires it and then records it again, so two failed saves are two events.
    ///
    /// The engine's own reason is **not** carried. It goes to the trace, from
    /// `crate::app::save`; see [`crate::text::status::save_copy_failed`] for why
    /// a `Display` impl's prose is not operator copy.
    SaveFailed,
    /// **A verb was asked to act on something drawn inside a form XObject.**
    ///
    /// # ★ The two states this keeps apart, and why merging them is expensive
    ///
    /// *"Nothing is selected"* and *"the thing you selected cannot be reached
    /// by this verb"* are the operator's mistake and the program's limit. An
    /// interface that reports the second as the first sends them looking for
    /// something they did not do wrong — and here it would contradict the
    /// outline they can see on screen, which is the most confusing shape a
    /// message can have.
    ///
    /// This became reachable on 2026-08-27, when a click started reaching
    /// inside form XObjects. Before that a form-interior object could not be
    /// selected at all, so no verb could be asked about one; now it can be
    /// selected, measured, described and copied *nowhere*, because
    /// `EditSession`'s paint-order verbs write to the **page's** content stream
    /// and a leaf's tokens index the **form's**.
    ///
    /// # Retired by the operator's next act, and by the selection changing
    ///
    /// Unlike [`Self::SaveFailed`], this one has a live predicate worth
    /// re-asking: the moment the operator selects something else, the sentence
    /// stops being about what they are looking at. [`Self::still_true`]
    /// therefore consults `selection_in_form`, gathered from the same
    /// accessor `crate::app::conditions` publishes `selection.in_form` from —
    /// so the greyed control and the sentence in the bar cannot come from
    /// different questions.
    InsideForm,
    /// **A restyle of existing text did not happen** — O37, 2026-08-27.
    ///
    /// The payload is [`crate::text::status::TextStyleRefusal`], which is the
    /// shell's own reading of which refusals an operator can act on. It is a
    /// `Copy` enum rather than a `String` so this whole type stays `Copy` and
    /// [`Declined::line`] stays `&'static str`; the reasoning for keeping the
    /// engine's own prose OFF the status bar is on that enum.
    ///
    /// # ★ It is retired by the operator's next act, and by nothing else
    ///
    /// [`Self::still_true`] answers `true` for it unconditionally, in the same
    /// ruling as `SaveFailed` and the two adopt refusals: a page is not going
    /// to grow a Bold face, and a run is not going to become pinnable, between
    /// one frame and the next. The remedy is always something the operator
    /// *does* — pick a different face, select different text, press the button
    /// again — and every one of those is a command, which [`retire`] catches.
    ///
    /// ★★ It is deliberately NOT keyed on the selection the way `InsideForm`
    /// is. `InsideForm`'s sentence sends the operator to select something else,
    /// so selecting something else is the remedy completing and the sentence
    /// must go. These sentences send the operator to press a *different
    /// control* on the *same* selection — so retiring on a selection change
    /// would be right, and retiring on it alone would let the sentence vanish
    /// while the operator was reading it.
    TextStyle(crate::text::status::TextStyleRefusal),
    /// **A rotation did not happen** — the ninth handle, 2026-08-28.
    ///
    /// The payload is [`crate::text::rotating::RotateRefusal`], modelled on
    /// [`Self::TextStyle`]'s and for the identical reasons: a `Copy` enum keeps
    /// this type `Copy` and [`Declined::line`] `&'static str`, and it keeps the
    /// engine's own prose off the status bar.
    ///
    /// # ★★★ Why this variant exists for a gesture that should never refuse
    ///
    /// Because **this project's founding defect shape is a grip that is
    /// dragged, released, and does nothing with no explanation** — and a rotate
    /// handle is the newest grip on the canvas. Two of the four refusals it can
    /// carry describe routing failures that cannot happen while the routing
    /// holds (`canvas::rotating` matches on `AnnotKind`, and a widget is never
    /// an annotation selection at all). That is the argument for wording them,
    /// not against: a routing bug with a sentence is a bug report, and one
    /// without is a handle that does nothing.
    ///
    /// ★ The genuinely reachable case is a **certified** document, and it is
    /// the one an operator cannot possibly guess at — a signed drawing looks
    /// exactly like an unsigned one on the canvas.
    ///
    /// # ★★ Recorded from three places, which is unusual and is correct
    ///
    /// `canvas::rotating` records [`RotateRefusal::NoDimensionRecord`] before
    /// any verb is called, because that condition is a **query** the shell can
    /// answer itself — the same placement `record_flatten_certified` uses.
    /// `app::actions::annots::{rotate, rotate_dimension}` record the other
    /// three from **inside** the `vector_edit` closure, because whether the
    /// engine will refuse is not knowable before the call — the same placement
    /// `record_resize_not_rebuildable` uses, and for the reason its own docs
    /// give.
    ///
    /// # Retired by the operator's next act
    ///
    /// [`Self::still_true`] answers `true` unconditionally, with `TextStyle`
    /// and the others whose state cannot change between two frames: a document
    /// does not stop being signed, and a sidecar does not grow a record, while
    /// the operator reads the status bar. What retires it is their next
    /// command, which [`retire`] catches.
    Rotate(crate::text::rotating::RotateRefusal),
    /// **"Give this page its own copy" did not happen** — the form-XObject
    /// verb, 2026-08-28.
    ///
    /// The payload is [`crate::text::unshare::UnshareRefusal`], modelled on
    /// [`Self::TextStyle`]'s and [`Self::Rotate`]'s and for the identical
    /// reasons: a `Copy` enum keeps this type `Copy` and [`Declined::line`]
    /// `&'static str`, and it keeps the engine's own diagnostic prose off the
    /// status bar.
    ///
    /// # ★★★ Why this refusal matters more than any other in this enum
    ///
    /// Because **a successful unshare and a refused one look identical on the
    /// canvas**, and no other decline here has that property: the copy is
    /// byte-identical until it is edited, so the page renders pixel-for-pixel
    /// the same either way. Silence therefore does not read as *"nothing
    /// happened"* — it reads as *"it worked"*, and the operator's very next act
    /// is to edit the drawing they believe they have just privatised. On this
    /// operator's documents that is a title block shared by thirty-six sheets.
    /// `crate::text::unshare`'s header carries the full account and is why every
    /// one of the verb's refusals is worded where `resize` words one of six.
    ///
    /// ★★ Recorded from three positions, unlike [`Self::Rotate`]'s two — see
    /// [`record_unshare`] for the split — and retired by the operator's next
    /// act: [`Self::still_true`] answers `true` unconditionally, deliberately
    /// **not** on `selection_in_form` the way [`Self::InsideForm`] does.
    Unshare(crate::text::unshare::UnshareRefusal),
    /// **The Settings window's Save wrote nothing.**
    ///
    /// # ★ Why this is not [`Self::SaveFailed`], although both are failed writes
    ///
    /// Because the two sentences have to say opposite things about what
    /// happened to the operator's work.
    ///
    /// A failed `file.save_copy` produced **no file**: the operator asked for
    /// something and got nothing, and there is no partial state to explain.
    ///
    /// A failed settings save is the opposite shape. The application **adopted
    /// the configuration anyway** — deliberately, because the operator asked
    /// for it and a disk that refuses should not cost them a choice they made —
    /// so what is true is *"this is in force now and will be gone when pdfcer
    /// restarts"*. Reusing the save-a-copy sentence would tell them their
    /// choice did not take, which is false, and they would make it again.
    ///
    /// Sharing a variant would also make the two indistinguishable in the one
    /// place it matters: an operator who pressed Save in two different windows
    /// in one minute.
    ///
    /// # Retired by the operator's next command, like its neighbour
    ///
    /// [`Self::still_true`] answers `true` unconditionally, for the same reason
    /// `SaveFailed` does: the folder is not going to become writable on the
    /// next frame, and if it did, the sentence would still be a true report of
    /// what happened when Save was pressed.
    ///
    /// The engine's own reason is **not** carried — it goes to the trace from
    /// `crate::app::settings_window`, which is where the store location is also
    /// recorded. A `Display` impl's prose is not operator copy.
    SettingsNotSaved,
    /// **`edit.undo` was invoked with an empty command log.**
    ///
    /// # ★ Why this is worded when the control that raises it is greyed
    ///
    /// Because the control is not the only route, and the other route is the
    /// one where greying explains nothing. `edit.undo` is gated on
    /// `undo.available`, so the quick-access button is un-pressable with an
    /// empty log — and it is *also* bound to `Ctrl+Z`, and
    /// [`crate::app::modes::capability::offers_command`] lets it through in
    /// **every** mode because it sits on no tab. So the reachable case is a
    /// chord, fired by an operator whose eyes are on the page rather than on an
    /// 18 pt icon in the title bar.
    ///
    /// That is [`Self::NothingToFrame`]'s *"reached by a chord"* argument with
    /// the reflexes of a whole industry behind it: `Ctrl+Z` is the keystroke an
    /// operator presses without deciding to, and answering the commonest
    /// keystroke in editing with nothing at all is the exact "the button does
    /// nothing" state this project was founded on.
    ///
    /// # It has a live predicate, and it is the one that produced it
    ///
    /// [`Self::still_true`] re-asks `EditSession::can_undo` — the same question
    /// `PdfcerApp::conditions` publishes `undo.available` from and the same one
    /// the apply arm declined on. So authoring anything at all retires the
    /// sentence on the next frame, without the operator invoking a command,
    /// which is [`Self::NothingToFrame`]'s shape exactly: *the remedy happened,
    /// so the sentence is history.*
    /// **A widget could not be registered: another field already has the name.**
    ///
    /// `EditError::FieldNameTaken`, raised by `EditSession::adopt_widget`.
    ///
    /// # ★ Why this is refused rather than auto-renamed, which is the engine's
    /// ruling and this shell agrees with it
    ///
    /// ISO 32000-2 SS12.7.3.1 makes the **fully qualified name the field's
    /// identity**. Two top-level fields called `Address` are not two fields —
    /// they are *one field with two widgets*, so typing in either fills both.
    /// No viewer reports this. The operator discovers it by typing into one box
    /// and watching another change, which is the worst possible way to learn it.
    ///
    /// `pageops::assemble` auto-renames on merge because it has nobody to ask.
    /// This surface **does** have somebody to ask, and the engine put it
    /// plainly: *"`Address_2` is a name nobody chose."* So the edit declines and
    /// the operator retypes, with what they typed still in the box in front of
    /// them.
    ///
    /// The clashing name is **not** carried into the sentence. It is a `Copy`
    /// enum, and more to the point the name is already on screen — the operator
    /// typed it seconds ago and it is still in the field they typed it into.
    FieldNameTaken,
    /// **A widget could not be registered because it carries no name of its
    /// own, and none was supplied.**
    ///
    /// `EditError::WidgetHasNoFieldIdentity`.
    ///
    /// # ★ What this actually means, and why the sentence must not say
    /// "recovered"
    ///
    /// It is a **bare kid**: a widget whose `/Parent` pointed at its field, in a
    /// document where that `/Parent` is gone. The engine measured a real form
    /// and found 2 of 13 in this shape after an insert, and named its own cause
    /// — `insert_pages` drops `/Parent` from every dictionary it copies, which
    /// is correct for a page and destroys a widget's only link to its identity.
    ///
    /// What was lost is not just the name. It was the name **and** the field
    /// type, the radio flags and the value. Nothing in this document holds any
    /// of it, so a name typed here **creates a new field**; it does not recover
    /// the old one. The sentence says so, because an operator told they had
    /// "restored" a radio button would go looking for its group.
    WidgetHasNoName,
    /// ★★★ **A resize was refused because the appearance cannot be rebuilt**
    /// (`OPERATOR_REQUESTS.md` O51, engine `Pass 151.0`).
    ///
    /// The one decline in this enum that names a **remedy the operator can
    /// reach in one click**, and it exists because of a fact about the format
    /// rather than about pdfcer.
    ///
    /// An annotation's artwork is placed through §12.5.5's matrix, which a
    /// resize makes a scale, and that matrix is applied *after* stroking. So
    /// the drawn stroke scales with it whatever `/BS /W` says — and **no
    /// per-axis stroke width exists** in PDF or in SVG. Two states are
    /// therefore unsatisfiable when pdfcer did not author the appearance:
    ///
    /// | scale | *Scale line weight* | why |
    /// |---|---|---|
    /// | uniform | **off** | the matrix scales it anyway, against the request |
    /// | non-uniform | either | the stroke is anisotropic; no scalar describes it |
    ///
    /// ⇒ `uniform` is carried so the sentence can name the remedy that
    /// actually applies. Under a uniform scale, turning *Scale line weight* on
    /// makes the resize **exact**; under a non-uniform one it does not help and
    /// only *Allow the artwork to distort* will proceed.
    ///
    /// ★★ a drawing program hit the identical limit in SVG (Launchpad #1335376) and
    /// closed it **Invalid** — correct spec behaviour — and its response is to
    /// silently produce a distorted stroke. This is the sentence that makes
    /// pdfcer better than the parity reference rather than equal to it, which is
    /// what the engine's own note recommended.
    ResizeNotRebuildable {
        /// Whether the drag was proportional, which decides which remedy the
        /// sentence names.
        uniform: bool,
    },
    /// **`edit.form_flatten` was invoked and the document's certification
    /// forbids it.**
    ///
    /// The ribbon control is `enabled_when("doc.pages")` and is therefore live
    /// on any open document, where the Forms panel's own Flatten button greys
    /// itself from `EditSession::flatten_refusal`. The two disagree on
    /// *appearance* and agree on *behaviour*, which is the intended shape:
    /// publishing a certification condition would cost a query per frame for a
    /// control that is almost never pressed, so the ribbon asks at the moment
    /// of the press and answers in a sentence.
    ///
    /// ★ It asks `flatten_refusal` and **not** `fill_refusal`, which is the
    /// distinction the panel's own comment spent twenty lines earning: flatten
    /// removes the form, so it takes the strict structural gate, and on a
    /// certified fillable form at `/P 2` filling is permitted while flattening
    /// is not. An operator who has just typed into the form and then finds
    /// Flatten refusing is meeting a real rule rather than a broken control,
    /// and the sentence says which.
    FlattenCertified,
    /// **A form field or one of its boxes was asked to be deleted and the
    /// document's structure is frozen** — `EditSession::deletion_refusal`
    /// answered `Some`.
    ///
    /// [`Self::FlattenCertified`]'s sibling with the same gate underneath
    /// (`structural_form_refusal`: `/Encrypt`, then the strict certification
    /// check), asked about a different verb.
    ///
    /// They share a gate and are still different questions — flatten
    /// additionally creates page content and carries a `/Size`-suppression
    /// guard deletion does not — which is why core exposes them as two
    /// functions and why this is a second variant rather than a second caller
    /// of the first.
    ///
    /// # ★★★ Why it exists when all four doors are already gated
    ///
    /// It should be unreachable, and that is exactly why it is worded. Every
    /// route an operator has to `delete_field` / `delete_widget` now consults
    /// `crate::panels::properties::formfield::refuses_delete` before offering
    /// anything: the Properties panel's two buttons, the `canvas.field` menu
    /// item (through `selection.delete_permitted`), the Delete key's rung 0,
    /// and the dispatcher's arm.
    ///
    /// What is left is the residue those four cannot cover, because **a gate
    /// is a forecast of the engine's guard and the guard is the authority**:
    ///
    /// * a **chord** bound to `format.delete` — a chord consults no
    ///   `visible_when`, so no menu or ribbon condition reaches it;
    /// * a condition that went stale inside a frame;
    /// * a refusal `deletion_refusal` does not predict;
    /// * and the case the *panel* cannot cover either — a delete reaching the
    ///   verb with **no field selected**, where there is no properties section
    ///   drawing a sentence at all.
    ///
    /// ⇒ Before 2026-08-29 that residue was **silence**:
    /// `crate::app::actions::apply::vector_edit`'s `Err` arm wrote one line to
    /// the trace and, by its own recorded decision, said nothing to the
    /// operator. (Since O116 it words [`Self::EditRefused`], which names no
    /// field and no gate — the floor, not this sentence.) R83's rule is not
    /// *gate the controls*, it is **a refusal must
    /// be a sentence, never a silence** — so the verb still owes the sentence
    /// for the case the forecast missed.
    ///
    /// ★★ It is deliberately **not** the wording the Properties panel draws.
    /// That one is a standing *description* of the document, drawn from the
    /// moment a field is selected; this is a *decline*, reporting that a
    /// gesture just happened and took no effect. This module's header insists
    /// the two speech acts must not wear the same words in the same place, and
    /// [`crate::text::status::field_delete_declined_structural`] carries the
    /// full argument for every word the two do not share.
    FieldDeleteRefused,
    /// ★★★ **The Points tool was pressed in a mode that cannot author.**
    ///
    /// `OPERATOR_REQUESTS.md` row **O69**. The arm has always declined — an
    /// anchor is selected in order to be *dragged*, and a mode that refuses
    /// the drag must refuse the tool rather than arm it and say no to every
    /// gesture afterwards — but it declined into the trace alone, so the
    /// operator pressed a control and the program did nothing and said
    /// nothing. That silence is half of why he reported the route as
    /// unreliable.
    ///
    /// The ribbon item is now withheld outside Edit, so the only surviving
    /// route to this decline is the bare `A` chord: chords are filtered by
    /// **tab** visibility and View is in every mode, so the key still reaches
    /// the arm. A key that does nothing has no control to hover, which makes
    /// it the case that most needs a sentence rather than the least.
    NodeToolNeedsEditMode,
    /// **The field-group deletion PREVIEW refused**, so the operator was never
    /// offered the confirmation.
    ///
    /// Its own variant rather than folded into [`Self::FieldGroupDeleteRefused`]
    /// because they are different moments with different remedies: this one
    /// means pdfcer could not work out what the deletion would remove, and the
    /// other means it worked that out, showed the operator, and was then
    /// refused. An operator who reads the second after pressing the first
    /// learns nothing about which half failed.
    FieldGroupPreviewRefused,
    /// **The field-group deletion refused**, after the operator confirmed it.
    FieldGroupDeleteRefused,
    /// **A bookmark was dropped on itself, or somewhere inside itself** — the
    /// shell's own forecast of `EditError::OutlineMoveIntoOwnSubtree`,
    /// 2026-08-29.
    ///
    /// # ★★★ Why a drag needs this more than a button does
    ///
    /// A drag that is released and does nothing is **this project's founding
    /// defect shape** — the sentence [`Self::Rotate`] carries about the ninth
    /// handle, and the reason the eight resize grips were the shell's longest
    /// standing complaint. A bookmark drag is worse than a grip, because the
    /// row genuinely leaves the operator's pointer during the gesture: what a
    /// silence looks like from their side is *"it went somewhere"*, and this
    /// very feature can put a bookmark somewhere they cannot see (see
    /// [`crate::text::panels::bookmarks::bookmark_move_into_collapsed`]).
    ///
    /// ⇒ So the two readings a silence invites — *"the drag did not register"*
    /// and *"it moved and I have lost it"* — are both wrong, and one of them is
    /// a state the panel can genuinely produce. R83's rule is not *gate the
    /// control*; it is **a refusal must be a sentence, never a silence.**
    ///
    /// ★ The caret is already dimmed over such a landing before the press,
    /// which is this panel's preferred channel. This is what is owed to the
    /// operator who released anyway — and they will, because the mark is faint
    /// by design and a hand that has committed to a drag finishes it.
    ///
    /// # ★★ Recorded from the VERB, although the shell saw it coming
    ///
    /// The panel forecasts this landing — it is a question about the tree it
    /// has already drawn — and uses the forecast to draw the faintest of its
    /// three carets. It does **not** use it to skip the call.
    ///
    /// The reason is this module's own boundary. `decline` is `pub(super)`
    /// inside `crate::app` on a stated argument — *"a decline is written by the
    /// one dispatcher and read by the one bar"* — and a panel is outside it.
    /// The two ways round are worse than going through: a `record_note` from
    /// the panel would render the sentence under `⚑ About your last edit:`,
    /// which [`crate::text::status`]' own rule forbids for a decline, and
    /// widening this module would trade a real invariant for one call site.
    ///
    /// ⇒ So the move is raised, `EditSession::move_outline_item` refuses it by
    /// name (`EditError::OutlineMoveIntoOwnSubtree`, *"refused unconditionally
    /// … a cycle is a defect whatever Acrobat does"*), and
    /// `crate::app::actions::bookmarks::move_to` records this from inside the
    /// `vector_edit` closure. The guard runs before the verb plans anything, so
    /// nothing is written, no epoch moves and no undo entry appears.
    ///
    /// ★ It also puts the authority in one place. The forecast decides what the
    /// **caret** looks like; the engine decides what **happens**. They cannot
    /// drift into disagreeing about the outcome, because only one of them
    /// produces it.
    BookmarkMoveIntoOwnSubtree,
    /// **The engine refused a bookmark move**, 2026-08-29 — the residue the
    /// shell's forecast cannot cover.
    ///
    /// [`Self::BookmarkMoveIntoOwnSubtree`]'s sibling at the other end of the
    /// call, and its own variant for exactly the reason the two field-group
    /// declines are two: *"they are different moments with different remedies"*.
    /// This one means the shell asked and pdfcer said no; the other means the
    /// shell never asked. An operator who read one after the other would learn
    /// nothing about which half refused.
    ///
    /// What can reach it: `/Encrypt`, the certification gate, and an id that
    /// stopped resolving between the frame that drew the row and the apply that
    /// moved it — which is the ordinary state one frame after an undo. None is
    /// guessable from the screen, which is
    /// [`crate::text::status::field_delete_declined_structural`]'s argument for
    /// its own verb.
    ///
    /// ★ Recorded from **inside** the `vector_edit` closure —
    /// [`record_resize_not_rebuildable`]'s placement, and its stated reason:
    /// whether the engine will refuse is not knowable before the call.
    BookmarkMoveRefused,
    NothingToUndo,
    /// **`edit.redo` was invoked with an empty redo stack.**
    ///
    /// Distinct from [`Self::NothingToUndo`] for the reason the module header
    /// gives about the disclosures and the declines generally — the operator
    /// gets **one** line, and these two describe different states with
    /// different remedies. An empty undo log means nothing has been changed at
    /// all; an empty redo stack is the ordinary state of a document that has
    /// been edited and never undone, and it is *also* what a fresh edit after an
    /// undo produces, because `EditSession::commit` clears the redo stack when a
    /// new command is recorded (*"the redone future no longer exists once
    /// history diverges"*).
    ///
    /// Its live predicate is `EditSession::can_redo`, for
    /// [`Self::NothingToUndo`]'s reason and asked the same way.
    NothingToRedo,
    /// ★★★ **The engine refused an edit and this shell cannot say why** —
    /// `OPERATOR_REQUESTS.md` **O116**, 2026-09-04.
    ///
    /// The **last** variant in this enum in every sense: it is what the
    /// operator is told when no other variant applies, recorded from the one
    /// funnel every document change passes through
    /// ([`super::super::actions::funnel`]) rather than from any verb.
    ///
    /// # ★★★ It is the deferral this file's neighbours kept naming, taken
    ///
    /// Six variants above cite `vector_edit`'s error arm by name and say some
    /// version of *"before this, that residue was a **silence**"* —
    /// [`Self::FieldDeleteRefused`], [`Self::BookmarkMoveRefused`],
    /// [`Self::ResizeNotRebuildable`] among them. Each of them worded **one**
    /// verb's residue. The arm itself stayed silent for every other verb, and
    /// its own comment said so deliberately: *"That is `FEATURES.md`'s 'Worded
    /// decline' row, which wants its own decision about wording and placement;
    /// this arm is where it lands when it is taken."* This is it, taken.
    ///
    /// What made it urgent rather than tidy is that the silence became
    /// reachable on **an ordinary CAD drawing with an ordinary embedded font**:
    /// Edit ▸ Edit text arms, a caret lands, characters are typed, Enter
    /// commits, `EditSession::edit_text` refuses a symbolic font it cannot
    /// re-encode, and nothing whatever appears. That is this project's founding
    /// defect class — *"I did the thing and nothing happened and nothing said
    /// why"* — reproduced by the driven check `text_edit_on_a_real_drawing`.
    ///
    /// # ★★ It carries NO payload, unlike every other refusal variant here
    ///
    /// [`Self::TextStyle`], [`Self::Rotate`] and [`Self::Unshare`] each carry a
    /// `Copy` enum saying *which* refusal, because in those three cases the
    /// shell can tell: the verb has a small, closed set of engine errors and a
    /// hand-written `refusal_for` maps them. This one deliberately has none,
    /// and adding one would be the exact mistake those three narrowly avoid at
    /// scale — a second copy of `pdfcer-core`'s whole taxonomy, in this crate,
    /// drifting from theirs. [`crate::text::status::edit_declined_by_engine`]
    /// carries the full argument, including why the sentence points nowhere.
    ///
    /// ⇒ A payload arrives the day `EditError` exposes a coarse `kind()`. Until
    /// then the honest arity is zero.
    ///
    /// # ★★★ Retirement: the `retire`-only class, and NOT for its usual reason
    ///
    /// [`Self::still_true`] answers `true` unconditionally, joining
    /// [`Self::SaveFailed`], [`Self::FlattenCertified`] and the rest — but the
    /// argument those variants use **does not hold here**, and copying it would
    /// be recording a fact this shell does not have.
    ///
    /// Their argument is *stability*: a document does not stop being certified,
    /// a folder does not become writable, an appearance does not become
    /// rebuildable, between one frame and the next. **This decline cannot claim
    /// that.** Its causes are unknown by construction, and the set certainly
    /// contains conditions that change under the operator — the residue
    /// [`Self::BookmarkMoveRefused`] names is *"an id that stopped resolving
    /// between the frame that drew the row and the apply that moved it, which
    /// is the ordinary state one frame after an undo"*, and that is squarely
    /// inside what an unexplained refusal can be.
    ///
    /// So it is not in the stable class. Nor can it be in the live-predicate
    /// class ([`Self::NothingToFrame`], [`Self::NothingToUndo`],
    /// [`Self::InsideForm`]), and the reason is structural rather than
    /// awkward: **that class's entry requirement is that the sentence be
    /// re-asked through the same predicate that produced it**, and there is no
    /// predicate here to re-ask. Inventing a plausible one would be the
    /// "second spelling that drifts" this module's header forbids, with a
    /// failure mode worse than drift — a guessed predicate that answered
    /// `false` would retire a **true** sentence while the operator was reading
    /// it, which is the silence all over again with an extra step.
    ///
    /// ⇒ What actually earns the `true` is the **tense**. This sentence is a
    /// report of a past moment — *that change was refused, and the document is
    /// unchanged* — and it was true when it was written whatever the frame does
    /// afterwards. That is [`Self::SaveFailed`]'s second clause, the one its
    /// docs add after the stability claim: *"and if it did, the sentence would
    /// still be a true report of what happened when the operator pressed
    /// Save."* Here that clause is not the supporting argument; it is the whole
    /// of it. A sentence in the past tense can go stale, and [`retire`] — the
    /// operator's next command — is what handles stale.
    EditRefused,
    /// ★★★ **A reflow that did not happen, and which of its eight causes it
    /// was** — `OPERATOR_REQUESTS.md` **O127**, defect 3.
    ///
    /// All eight were **already being reported** before O127, and none of them
    /// reached the operator: four went through
    /// `crate::app::actions::record_note`, which draws under `⚑ About your last
    /// edit:` for a press where nothing happened, and four collapsed into
    /// [`Self::EditRefused`]'s nine cause-free words. His verdict was *"I
    /// haven't seen the reflow option actually work with anything when I press
    /// it."* `decline/textedit.rs` carries the whole argument.
    ///
    /// ★ It carries the cause rather than being eight variants, on
    /// [`Self::Rotate`]'s and [`Self::TextStyle`]'s precedent: the catalog owns
    /// the wording and this enum owns only which sentence.
    Reflow(crate::text::textedit::ReflowRefusal),
    /// ★★★ **Enter was pressed in text that is already on the page, where a
    /// line break cannot go** — `OPERATOR_REQUESTS.md` **O127**, defect 2.
    ///
    /// Enter means *a new line* in every draft this shell has; in an existing
    /// show operator the FILE forbids one, so it declines by name instead. It
    /// used to **commit**, silently — the operator asked *"can the enter key
    /// create new lines?"* and was answered by an edit finishing under him.
    /// See `decline/textedit.rs`.
    EnterCannotSplit,
}

impl Declined {
    /// The decline in an outcome, if it is one.
    ///
    /// `None` for [`ZoomOutcome::Zoomed`] **including the clamped case**. See
    /// the module docs: a clamped framing zoom is a partial grant that already
    /// reports itself through the zoom readout, and wording it here would word
    /// a non-event.
    #[must_use]
    pub(crate) fn of(outcome: ZoomOutcome) -> Option<Self> {
        match outcome {
            ZoomOutcome::NoBounds => Some(Self::NothingToFrame),
            ZoomOutcome::NoCanvas => Some(Self::CanvasNotDrawn),
            ZoomOutcome::Zoomed { .. } => None,
        }
    }

    /// Whether this decline still describes the application in front of the
    /// operator.
    ///
    /// **Pure, and that is the point** — the project's standing split
    /// (`crate::viewer`'s header: *"this module is unit-testable and the widget
    /// code is not"*). Every property of the retirement rule that can be wrong
    /// is decided here and asserted headlessly; [`live`] adds only "go and ask
    /// the two questions".
    ///
    /// The facts are named as booleans rather than taken as a `&OpenDoc`
    /// so that the caller is forced to state *which* question it asked. All
    /// are asked through the same predicates that produced the decline in the
    /// first place, which is what stops a second spelling of "is there
    /// anything to frame?" drifting away from the first.
    ///
    /// # ★ Why a fourth parameter rather than a `&OpenDoc`
    ///
    /// [`History`] arrived with the undo wiring and needed a third fact — *is
    /// there anything on the stack now?* — which is where the temptation to
    /// collapse the list into the document it is all read from is strongest.
    /// The list stays, for the reason it was a list to begin with: a
    /// `&OpenDoc` here would make this function able to ask **any** question,
    /// and the one property that makes it worth testing is that every question
    /// it asks was asked by the code that produced the decline. The parameters
    /// are the contract; [`live`] is the only place allowed to go and get them.
    ///
    /// The two history variants take their fact as *one* [`History`] pair
    /// rather than as two more booleans, so a caller cannot transpose them —
    /// and each arm below names the field it reads, so neither can read the
    /// other's stack.
    #[must_use]
    fn still_true(
        self,
        has_bounds: bool,
        canvas_has_drawn: bool,
        history: History,
        selection_in_form: bool,
    ) -> bool {
        match self {
            // The operator has selected something framable: the sentence is
            // now history, and a stale explanation beside a live control is
            // worse than none — it attaches a refusal to a state that would
            // not produce one.
            Self::NothingToFrame => !has_bounds,
            // The page has drawn. The remedy happened on its own, without the
            // operator doing anything, which is exactly what the sentence
            // promised ("…has not finished drawing").
            Self::CanvasNotDrawn => !canvas_has_drawn,
            // ★ Neither fact is about this one, and there is no third fact to
            // add. A write that failed stays failed until the operator does
            // something about it, and what they do about it is a *command* —
            // which `retire` catches. See the variant's own docs; the two
            // parameters are deliberately ignored rather than being joined by a
            // third that would always be `true`.
            // ★ `ResizeNotRebuildable` joins them: whether an appearance can
            // be rebuilt is a property of the FILE, and it does not change
            // while the operator reads the status bar. What retires it is their
            // next act — including, in the good case, ticking the switch the
            // sentence just named.
            Self::SaveFailed | Self::SettingsNotSaved | Self::ResizeNotRebuildable { .. } => true,
            // ★ `true`, with the others whose state cannot change between two
            // frames. A document's certification is a property of the file: it
            // does not lapse while the operator looks at the status bar, and
            // the only thing that would retire this sentence is opening a
            // different document — which retires every sentence.
            //
            // Deliberately NOT re-asked through `flatten_refusal`. It is a
            // certification census over the whole document, and putting it in
            // the per-frame path that decides whether a status line is still
            // true would pay for it sixty times a second to learn an answer
            // that never moves.
            // ★ `FieldDeleteRefused` joins it on the identical argument with
            // `deletion_refusal` substituted for `flatten_refusal`: `/Encrypt`
            // and a certification signature are properties of the FILE, neither
            // lapses while the operator reads the status bar, and the only
            // thing that would retire the sentence is opening a different
            // document — which retires every sentence. Deliberately NOT
            // re-asked through `deletion_refusal`: that is a signature census
            // over the whole document, and putting it in the per-frame path
            // that decides whether a status line is still true would pay for it
            // sixty times a second to learn an answer that never moves.
            // ★★ The two field-group declines are `true` for a DIFFERENT reason
            // from their neighbours above, and the difference is worth the
            // separate arm rather than an extra `|`.
            //
            // Those are true because the FILE cannot change under them. These
            // are true because **nothing happened**: the preview refused or the
            // deletion refused, so the epoch did not move, the form is as it
            // was, and there is no state for a later frame to find the sentence
            // stale against. What retires them is the operator's next act,
            // which is what retires every decline.
            // ★★ The two bookmark declines join the field-group pair on the
            // *second* argument rather than the first, and it is worth saying
            // which: **nothing happened.** The move was never made or was
            // refused, so the epoch did not move, the outline is as it was, and
            // there is no state for a later frame to find the sentence stale
            // against. Deliberately NOT re-asked against the tree: a walk of
            // the outline to decide whether a status line is still true would
            // pay for a `read_outline` sixty times a second to learn an answer
            // that cannot change without a command — and a command is what
            // `retire` catches.
            // ★ The mode is not going to change between one frame and the
            // next without a **command**, and a command is exactly what
            // `retire` catches — so there is no live predicate to re-ask, on
            // the identical argument the five below it make. Note the
            // asymmetry with `NothingToFrame`: a selection can appear while
            // the operator reads, a mode cannot.
            Self::NodeToolNeedsEditMode
            | Self::FlattenCertified
            | Self::FieldDeleteRefused
            | Self::FieldGroupPreviewRefused
            | Self::FieldGroupDeleteRefused
            | Self::BookmarkMoveIntoOwnSubtree
            | Self::BookmarkMoveRefused => true,
            // ★ Same ruling, third and fourth cases. A name is not going to
            // stop being taken, and a widget is not going to grow a `/T`,
            // between one frame and the next. Both are corrected by the
            // operator doing something — typing a different name and pressing
            // Register again — and pressing Register is a command, which
            // `retire` catches.
            Self::FieldNameTaken | Self::WidgetHasNoName => true,
            // ★★ Same ruling, and here the temptation to key on
            // `selection_in_form` is strongest: all but one of the sentences are
            // about the DOCUMENT (encrypted, signed, damaged index, nested
            // drawing, drawn nowhere else), none of which changes while the bar
            // is read, and the last sends the operator to click INSIDE a form —
            // so re-asking would delete the instruction as they began to follow it.
            Self::Unshare(_) => true,
            // ★ The stack filled up. Something was authored — or, for redo,
            // something was undone — and the sentence is now history, exactly
            // as `NothingToFrame` is once something is selected. The operator
            // reaches this without invoking any command, which is why the
            // filter is needed at all: `retire` would not have run.
            Self::NothingToUndo => !history.can_undo,
            Self::NothingToRedo => !history.can_redo,
            // ★ True while the operator is still looking at the selection the
            // sentence is about. Selecting something else — including the
            // containing form, which is the remedy the sentence exists to send
            // them to — ends it, without any command being invoked and so
            // without `retire` running. That is precisely the case the filter
            // exists for, and it is the same shape as `NothingToFrame`.
            Self::InsideForm => selection_in_form,
            // ★ See the variant's docs: nothing on the frame can make a
            // restyle refusal stop being a true report of what happened when
            // the operator pressed the control. `retire` ends it.
            Self::TextStyle(_) => true,
            // ★ Same ruling again, and each of the four refusals earns it
            // separately: a document does not stop being signed, a sidecar does
            // not grow a record, and a routing bug does not fix itself, between
            // one frame and the next. The remedy is always something the
            // operator *does* — and doing it is a command, which `retire`
            // catches.
            Self::Rotate(_) => true,
            // ★★★ `true`, and NOT on the stability argument its neighbours in
            // this arm use — see the variant's own docs, which spend a section
            // refusing to claim it. An unexplained refusal's causes are unknown
            // by construction and some of them do change under the operator.
            //
            // What earns it is that the sentence is in the **past tense**: it
            // reports what happened when the operator pressed, so nothing on a
            // later frame can falsify it — only make it stale, which is
            // `retire`'s job. And there is nothing to re-ask: the live-predicate
            // class exists for declines that can be put back to *the predicate
            // that produced them*, and this one was produced by an error value
            // this shell is not permitted to interpret.
            Self::EditRefused => true,
            // ★ Both on the TENSE argument, not the stability one: several of
            // these causes are live predicates the operator changes in a click,
            // so `EditRefused`'s reasoning applies rather than its neighbours'.
            // The sentence reports the press; `retire` owns stale.
            Self::Reflow(_) | Self::EnterCannotSplit => true,
        }
    }

    /// The sentence, from the catalog.
    ///
    /// The mapping is the whole of this module's contribution to the copy;
    /// every word an operator reads is [`crate::text::status`]'s, under rule
    /// R1.
    #[must_use]
    fn line(self) -> &'static str {
        match self {
            Self::NothingToFrame => t::zoom_declined_no_selection(),
            Self::CanvasNotDrawn => t::zoom_declined_not_drawn(),
            Self::InsideForm => t::selection_inside_form_declined(),
            Self::SaveFailed => t::save_copy_failed(),
            Self::SettingsNotSaved => t::settings_not_saved(),
            Self::NothingToUndo => t::undo_declined_empty(),
            Self::NothingToRedo => t::redo_declined_empty(),
            Self::FieldNameTaken => t::adopt_declined_name_taken(),
            Self::WidgetHasNoName => t::adopt_declined_no_name(),
            Self::ResizeNotRebuildable { uniform } => t::resize_not_rebuildable(uniform),
            Self::FlattenCertified => t::flatten_declined_certified(),
            Self::FieldDeleteRefused => t::field_delete_declined_structural(),
            // ★ Stays in `crate::text::status` rather than reaching across the
            // way the five arms below do, and the reach-across rule is what
            // decides it rather than what is bent for it: *a string lives with
            // the surface that owns its subject*, and this sentence's subject
            // is not a tool, a panel or a verb — it is any edit at all,
            // arriving from ~78 call sites through one funnel. The only surface
            // that owns it is this bar's `⊗` slot, whose catalog area is
            // `text::status`. It is in a FILE of its own there for the reason
            // `field_delete_declined_structural` above is: `text::status`'
            // `mod.rs` stands two dozen lines from R2's ceiling.
            Self::EditRefused => t::edit_declined_by_engine(),
            // ★ Reaches across to `crate::text::textedit` on the same rule the
            // arms below use: a string lives with the surface that owns its
            // subject, and every one of these eight sentences is about the text
            // caret and the paragraph under it. `ReflowRefusal::line` is the
            // one mapping, so the shell-side causes and the engine-side ones
            // cannot drift into two voices.
            Self::Reflow(why) => why.line(),
            // ★ Same catalog and same subject as the reflow family above: the
            // text caret and what the page under it will accept.
            Self::EnterCannotSplit => crate::text::textedit::enter_cannot_split_existing_text(),
            // ★ Reaches across to `crate::text::tool` rather than adding an
            // entry to `crate::text::status`, on the precedent the two field
            // -group sentences below already set: a string lives with the
            // surface that owns its subject, and `text::status` is at 1,482
            // lines against R2's 1,500.
            Self::NodeToolNeedsEditMode => crate::text::tool::node_tool_needs_edit_mode(),
            // ★ These two reach across to `text::forms::groups` rather than
            // adding entries here, and that is the catalog rule honoured rather
            // than bent: a string lives in `crate::text::…`, and the module
            // that owns this surface's other twenty sentences is the one that
            // owns these. `crate::text::status` is also two dozen lines from
            // R2's ceiling, which is a reason to notice the seam and not a
            // reason to choose it.
            Self::FieldGroupPreviewRefused => {
                crate::text::forms::groups::field_group_preview_declined()
            }
            Self::FieldGroupDeleteRefused => {
                crate::text::forms::groups::field_group_delete_declined()
            }
            // ★ These two reach across to `text::panels::bookmarks` on the
            // identical argument the field-group pair above records: a string
            // lives in `crate::text::…`, and the module that owns this
            // surface's other sentences owns these. `crate::text::status` is
            // two dozen lines from R2's ceiling, which is a reason to notice
            // the seam and not a reason to choose it.
            Self::BookmarkMoveIntoOwnSubtree => {
                crate::text::panels::bookmarks::bookmark_move_declined_own_subtree()
            }
            Self::BookmarkMoveRefused => {
                crate::text::panels::bookmarks::bookmark_move_declined_engine()
            }
            Self::TextStyle(why) => why.line(),
            Self::Rotate(why) => why.line(),
            Self::Unshare(why) => why.line(),
        }
    }
}

/// **What the command log says right now** — the fact
/// [`Declined::NothingToUndo`] and [`Declined::NothingToRedo`] are retired by.
///
/// A pair rather than two parameters because they are read together, from one
/// borrow of one session, and because a caller that had to pass two loose
/// booleans in the right order would eventually pass them in the wrong one —
/// and the symptom would be a sentence that retires when the *other* stack
/// fills, which reads exactly like a sentence that retires correctly.
///
/// Both are asked through `EditSession`'s own predicates, which is the same
/// pair `crate::app::conditions` publishes `undo.available`/`redo.available`
/// from and the same pair `crate::app::actions`' history arm declines on. Three
/// readers, one derivation: the control cannot be greyed while the sentence
/// says the opposite.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct History {
    /// `EditSession::can_undo` — something has been changed and not taken back.
    pub(crate) can_undo: bool,
    /// `EditSession::can_redo` — something has been taken back and not
    /// re-applied, and no command has been recorded since.
    pub(crate) can_redo: bool,
}

impl History {
    /// What the open document's session currently says.
    ///
    /// The one derivation, so the bar cannot learn this from a different
    /// question than the one that produced the sentence.
    #[must_use]
    fn of(doc: &OpenDoc) -> Self {
        Self {
            can_undo: doc.session.can_undo(),
            can_redo: doc.session.can_redo(),
        }
    }
}

thread_local! {
    /// The most recent declined command, waiting to be read by the status
    /// bar. See the module docs for why a thread-local, and why that is sound
    /// rather than smuggled.
    static LAST: RefCell<Option<Declined>> = const { RefCell::new(None) };
}

// ---------------------------------------------------------------------------
// The store — written by the dispatcher, read by the bar
// ---------------------------------------------------------------------------

/// Record what a framing zoom did, so the bar can say so if it declined.
///
/// **Written unconditionally**, including for a grant, which stores `None`.
/// That mirrors `crate::app::actions::record_edit_disclosure`'s discipline:
/// the slot never holds a sentence whose only defence against being shown is a
/// filter somewhere else. A zoom that *worked* silences a decline immediately,
/// on the same call, rather than relying on [`retire`] having been reached.
///
/// Called from `crate::app::dispatch`'s `view.zoom_selection` arm — which is
/// still routing rather than computing: it hands over the value the verb
/// returned and decides nothing about it.
pub(crate) fn record(outcome: ZoomOutcome) {
    let declined = Declined::of(outcome);
    LAST.with_borrow_mut(|slot| *slot = declined);
}

/// Record that `file.save_copy` was given a destination and produced no file.
///
/// Called from `crate::app::save::write_and_report`, which is in the **apply**
/// phase rather than in the dispatcher — the one difference from [`record`]'s
/// call site, and it is why this is a separate entry point rather than a second
/// argument to that one. [`retire`] runs at the top of `dispatch_command`, so a
/// sentence recorded during the apply of the *same* frame survives it: the
/// order is dispatch (retire, raise the action) → apply (write, record) → next
/// frame (the bar draws it) → the operator's next command (retire).
///
/// Unconditional, and there is deliberately no matching "the save worked" call
/// that stores `None`. A successful save-a-copy produces a file at a path the
/// operator typed into a dialog they were looking at, which is the most visible
/// confirmation this application has; adding a sentence for it would narrate
/// what they just did. Two saves in a row, one failing and one succeeding, are
/// still handled — the second press retires the first's sentence through
/// [`retire`] before its own arm runs.
/// Record that a push button was asked for and pdfcer cannot make a working one.
///
/// Called from `crate::app::dispatch`'s form arm, in the **dispatch** phase
/// like [`record`] rather than in apply — the command never reaches a document,
/// so there is no apply to decline in.
///
/// ★ It exists as its own function rather than joining [`record`] for the
/// reason that one's neighbours already show: [`record`] converts a
/// `ZoomOutcome`, and this has no outcome to convert. A constructor per source
/// of truth is what keeps the enum from acquiring a `From` impl for every type
/// in the crate.
/// Record that a restyle of existing text refused, and why.
///
/// Called from `crate::app::actions::textstyle`, in the **apply** phase like
/// [`record_save_failure`] rather than in the dispatcher — the refusal comes
/// from the engine, which is only reached once the action is being applied.
///
/// ★ A constructor of its own rather than a second argument to [`record`], for
/// the reason [`record_push_button_inert`]'s docs give: [`record`] converts a
/// `ZoomOutcome` and this has no outcome to convert. One constructor per source
/// of truth is what keeps this enum from acquiring a `From` impl for every type
/// in the crate.
pub(crate) fn record_text_style(why: crate::text::status::TextStyleRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::TextStyle(why)));
}

/// Record that a flatten was refused by the document's certification.
///
/// Called from the dispatch arm rather than from the apply phase, unlike
/// [`record_save_failure`], because the refusal is knowable **before** the
/// action is raised — `flatten_refusal` is a query — and raising an action the
/// apply arm would then have to refuse would put the same rule in two places.
pub(crate) fn record_flatten_certified() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::FlattenCertified));
}

/// Record that a **form-field or widget delete** was refused by the document's
/// structure gate.
///
/// Called from `crate::app::actions::forms::delete`, in the **apply** phase —
/// which is unusual for a refusal that is knowable from a query, and is the
/// honest place for it here. [`record_flatten_certified`] is called from the
/// dispatch arm precisely so that no action is raised for a refusal already
/// known; these two verbs have **four** doors instead of one, every one of
/// which already asks `formfield::refuses_delete` before offering anything.
/// What is left for the verb to say is the residue those four cannot cover — a
/// chord, a stale frame, an engine guard the query does not forecast, and a
/// delete arriving with no field selected — and the verb is the one place all
/// of it passes through.
///
/// ★★★ Without it that residue was a **silence**, because
/// `crate::app::actions::apply::vector_edit`'s `Err` arm wrote a trace line and
/// said nothing to the operator by its own recorded decision. It now words
/// [`Declined::EditRefused`] (O116), which is a floor rather than a
/// replacement: it cannot say *form fields* or *certification*. R83's rule is
/// not *gate the controls*; it is *a refusal must be a sentence*. See
/// [`Declined::FieldDeleteRefused`].
/// Record that a field-group deletion **preview** was refused.
///
/// ★★★ These two replace `record_note` calls, and the swap is the point.
/// `record_note` renders under **`⚑ About your last edit:`**, which
/// `crate::text::status`' own rule forbids for a decline — *"an operator who
/// reads 'About your last edit' after a gesture that did nothing has been told
/// a small lie confidently."* Nothing happened; the slot that says so is this
/// one, and it wears `⊗`.
///
/// The sibling verb in the same commit — `unshare_form` — used the right
/// channel from the start, which is what made the mismatch findable: two verbs
/// shipped together, one wording its refusal as a disclosure and one not.
pub(crate) fn record_field_group_preview_refused() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::FieldGroupPreviewRefused));
}

/// Record that a field-group deletion was refused after confirmation.
/// See [`record_field_group_preview_refused`].
pub(crate) fn record_field_group_delete_refused() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::FieldGroupDeleteRefused));
}

/// Record that the **Points tool** was asked for in a mode that cannot change
/// page content — [`Declined::NodeToolNeedsEditMode`].
///
/// Called from `PdfcerApp::dispatch_command`'s `view.tool_node` arm, beside the
/// trace it already wrote. The trace stays: it names the id and the reason for
/// a reader of a machine they cannot see, and this names the remedy for the
/// operator in front of it. Two audiences, two lines, one event.
pub(crate) fn record_node_tool_needs_edit_mode() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::NodeToolNeedsEditMode));
}

pub(crate) fn record_field_delete_refused() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::FieldDeleteRefused));
}

/// Record that a **bookmark move** did not happen, and which of the two
/// sentences it owes.
///
/// ★★★ The whole point of the function, stated for whoever adds the next
/// refusal to this gesture: **a refusal must be a sentence, never a silence.**
/// A drag that is released and does nothing is this project's founding defect
/// shape, and a bookmark drag is the worst instance of it — the row leaves the
/// operator's pointer during the gesture, so a silence reads as *"it moved and
/// I cannot find it"*, which is a state this very feature can genuinely
/// produce.
///
/// ★★ Called from **inside** the `vector_edit` closure, one position rather
/// than [`record_rotate`]'s two, and the difference is worth stating: the
/// shell-side condition that gesture words from the canvas — *"this landing is
/// inside the thing you are dragging"* — is one the **engine** also refuses by
/// name, so there is nothing left for the panel to say and nothing gained by a
/// second door. The panel's forecast of it drives the caret and stops there.
/// See [`Declined::BookmarkMoveIntoOwnSubtree`].
///
/// `own_subtree` chooses between the two variants. A `bool` rather than the
/// `EditError` itself, so this module stays free of the engine's error type —
/// the same shape [`record_resize_not_rebuildable`] takes, and for the same
/// reason: what reaches the bar is a sentence, and which sentence is the only
/// fact that has to cross the boundary.
pub(crate) fn record_bookmark_move_refused(own_subtree: bool) {
    LAST.with_borrow_mut(|slot| {
        *slot = Some(if own_subtree {
            Declined::BookmarkMoveIntoOwnSubtree
        } else {
            Declined::BookmarkMoveRefused
        });
    });
}

/// Record that a resize was refused because the artwork cannot be rebuilt.
///
/// ★★ Called from **inside** the `vector_edit` closure, which is unusual and is
/// the honest place for it: whether an appearance is pdfcer's own is not
/// knowable before the call, so — unlike [`record_flatten_certified`], whose
/// refusal is a query — this one can only be recognised from the error the verb
/// returns. `record_save_failure` is called from the apply phase for the same
/// reason.
pub(crate) fn record_resize_not_rebuildable(uniform: bool) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::ResizeNotRebuildable { uniform }));
}

/// Record that a **rotation** did not happen, and why.
///
/// ★★★ The whole point of the function, stated for whoever adds the next
/// refusal to `RotateRefusal`: **a refusal must be a sentence, never a
/// silence.** A rotate handle that is dragged, released, and does nothing with
/// no explanation is this project's founding defect shape, and it is exactly
/// what the eight resize grips did for the whole life of this shell.
///
/// ★★ Called from **two positions**, deliberately, and the split is the same
/// one this module already draws twice:
///
/// | caller | when | precedent |
/// |---|---|---|
/// | `canvas::rotating` | before any verb, for `NoDimensionRecord` — a condition the shell can **query** | [`record_flatten_certified`] |
/// | `app::actions::annots` | inside the `vector_edit` closure, for what the **engine** returns | [`record_resize_not_rebuildable`] |
///
/// A shell-side condition raised from the apply phase would put the same rule
/// in two places; an engine-side one raised from the dispatcher would be a
/// guess about a call that has not happened yet.
pub(crate) fn record_rotate(why: crate::text::rotating::RotateRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::Rotate(why)));
}

/// Record that *"give this page its own copy"* did not happen.
///
/// ★★ Called from **three positions**, extending [`record_rotate`]'s split:
/// `app::dispatch::format` records `NothingInAForm` from the **selection**
/// ([`record_inside_form`]'s placement); `app::actions::xobject::fanout`
/// records `NotShared` from the **document**, after one page walk on the press
/// and before `vector_edit`; and `xobject::unshare` records what the **engine**
/// returns from inside the closure ([`record_resize_not_rebuildable`]'s).
///
/// ★★★ **There is deliberately no matching "it worked" call**, unlike
/// [`record`], which writes `None` on a grant. This verb's success is narrated
/// instead — `crate::text::unshare::unshared`, carried out through
/// `vector_edit`'s **disclosure** list rather than through this store, because
/// a disclosure and a decline are different speech acts and this module's
/// header forbids sharing a slot between them.
pub(crate) fn record_unshare(why: crate::text::unshare::UnshareRefusal) {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::Unshare(why)));
}

pub(crate) fn record_save_failure() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::SaveFailed));
}

/// Record that the Settings window's Save reached no disk.
///
/// Called from `crate::app::settings_window::save_settings`, and **only** on
/// the failure path — there is deliberately no matching "the settings saved"
/// call. A successful settings save is not narrated for the same reason a
/// successful save-a-copy is not: the operator pressed a button in a window
/// they were looking at, the window closed, and a sentence telling them so
/// would narrate what they just did.
///
/// # ★ What must be true at the call site before this is reached
///
/// The configuration has **already been adopted**. That ordering is the whole
/// meaning of [`Declined::SettingsNotSaved`]'s sentence, and calling this
/// before the adoption — or instead of it — would make the sentence a lie in
/// the more damaging direction: the operator would be told their choice is
/// in force for this session when it is not.
pub(crate) fn record_settings_not_saved() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::SettingsNotSaved));
}

/// Record that `edit.undo` or `edit.redo` arrived with an empty stack.
///
/// Called from `crate::app::actions::apply`'s history arm — the **apply**
/// phase, exactly as [`record_save_failure`] is, and for the same reason: the
/// arm that can tell is the one holding the session, and [`retire`] runs at the
/// top of `dispatch_command`, so a sentence recorded during the apply of the
/// same frame survives it.
///
/// # ★ Why the dispatcher does not decide this
///
/// It could: `PdfcerApp` has the session, and `view.zoom_selection` sets the
/// precedent of a dispatch arm recording an outcome. It must not, because the
/// dispatcher's arms **route** (`HANDOFF.md` §6), and "is there anything to
/// undo?" is a question about the document that the apply phase has to ask
/// anyway before it touches the session. Asking it in both places is how the
/// greyed control and the sentence come to disagree.
///
/// **`Declined` is the parameter rather than a `bool`**, so the call site reads
/// as the state it is reporting and a third stack would not silently become a
/// fourth meaning of `true`. Only the two history variants are constructible
/// here in practice; passing anything else records a decline the arm did not
/// mean, which is why the two callers are one arm apart in one function.
pub(crate) fn record_history_empty(declined: Declined) {
    LAST.with_borrow_mut(|slot| *slot = Some(declined));
}

/// Record that `adopt_widget` refused, and which of its two correctable
/// refusals it was.
///
/// Called from `crate::app::actions::forms`, the apply phase, exactly as
/// [`record_history_empty`] is and for the same reason: the arm holding the
/// session is the one that can tell.
///
/// # ★ Why only two of the engine's five refusals reach here
///
/// `adopt_widget` refuses five ways. Three of them cannot happen from this
/// surface and wording them would be wording states the operator cannot be in:
///
/// | refusal | why it is unreachable here |
/// |---|---|
/// | `NotAWidget` | the ids come from `page_annotations(..).is_widget()`, in this document |
/// | `WidgetAlreadyOwned` | the ids are exactly the ones no field claimed, from the same walk |
/// | `FieldNameEmpty` | the box is trimmed and an empty one sends `None`, not `Some("")` |
///
/// They still reach the trace through [`super::super::actions::apply::vector_edit`]'s
/// error branch, which is where an impossible refusal's *reason* belongs:
/// visible to whoever is debugging, and never on the status bar in the engine's
/// own words.
///
/// ★ **Corrected 2026-09-04 (O116):** this used to end *"absent from the status
/// bar an operator reads"*, and that is no longer true. Those three now reach
/// the bar as [`Declined::EditRefused`] — *"That change was refused, and the
/// document is unchanged."* — because the funnel's floor words every refusal no
/// verb claimed. That is the right outcome rather than a leak: an unreachable
/// refusal that somehow happened is still a gesture that did nothing, and the
/// operator is owed a sentence about it. What stays off the bar is the engine's
/// *prose*, which was always the property this paragraph was defending.
pub(crate) fn record_adopt_refusal(declined: Declined) {
    LAST.with_borrow_mut(|slot| *slot = Some(declined));
}

/// Forget any live decline — **the operator's next act**.
///
/// Called at the top of `crate::app::dispatch::PdfcerApp::dispatch_command`,
/// before the arm for the new command runs. That placement is the whole
/// retirement rule and it is deliberate on both counts:
///
/// - **the dispatcher**, because it is the one choke point that knows an
///   operator has invoked *something*, and "the next thing you did" is the
///   only honest lifetime for a sentence about a gesture. See the module docs
///   for why an epoch cannot serve here;
/// - **before the arm**, so that re-pressing the declining chord retires the
///   old sentence and then [`record`]s a new one. Two presses are two events
///   (module docs, reason 2), and this is where that becomes mechanical rather
///   than aspirational.
///
/// Idempotent and free: one `Option` write per *invoked command*, which is an
/// operator click, not a frame.
pub(crate) fn retire() {
    LAST.with_borrow_mut(|slot| *slot = None);
}

/// The live decline, if there is one and it still describes what the operator
/// is looking at.
///
/// The bar's read. Both facts are gathered from the modules that own them —
/// [`zoom::can_zoom_to_selection`] is the same predicate `view.zoom_selection`
/// is gated on and the same one [`zoom::zoom_to_selection`] declines from, and
/// [`zoom::last_frame`] is the same record the framing verbs check for
/// [`ZoomOutcome::NoCanvas`]. Asking the producing predicate rather than an
/// equivalent-looking one (`doc.page_texture.is_some()`, say, which is a
/// *different* question by one frame) is what keeps the retirement rule from
/// drifting away from the decline it retires.
///
/// Filters rather than clears; see the module docs.
#[must_use]
pub(super) fn live(ctx: &egui::Context, doc: &OpenDoc) -> Option<Declined> {
    let has_bounds = zoom::can_zoom_to_selection(doc);
    let canvas_has_drawn = zoom::last_frame(ctx).is_some();
    let history = History::of(doc);
    // ★ The same accessor `crate::app::conditions` publishes `selection.in_form`
    // from, asked here in the same words, so that the greyed control and the
    // sentence explaining why it is greyed cannot come from two questions that
    // drift apart.
    let selection_in_form = !doc
        .selection
        .leaf_indices_on(doc.view.page_index)
        .is_empty();
    LAST.with_borrow(|slot| {
        slot.filter(|d| d.still_true(has_bounds, canvas_has_drawn, history, selection_in_form))
            .to_owned()
    })
}

/// Record that a verb refused because what is selected lives inside a form
/// XObject.
///
/// # ★ Recorded by the DISPATCHER, not by an apply arm
///
/// [`record_history_empty`]'s docs argue the opposite placement for undo, and
/// the argument holds there: *"is there anything to undo?"* is a question about
/// the document that the apply phase has to ask anyway, so asking it twice is
/// how the greyed control and the sentence come to disagree.
///
/// This one is different in the way that matters. *"Is this selection inside a
/// form?"* is answered from the **selection**, which the dispatcher holds, and
/// there is no apply phase to reach: the refusal is that no `Action` is raised
/// at all. An arm that raised a doomed action so that the apply phase could
/// decline it would be manufacturing an edit in order to have somewhere to
/// refuse it.
pub(crate) fn record_inside_form() {
    LAST.with_borrow_mut(|slot| *slot = Some(Declined::InsideForm));
}

/// **The raw store, for tests only.**
///
/// [`live`] is the bar's read and applies the retirement filter, which needs a
/// document and a context. A test asserting that a *dispatcher* recorded a
/// decline is asking a narrower question — did the sentence get written down? —
/// and routing it through the filter would make the assertion depend on zoom
/// bounds and canvas state that have nothing to do with what it is testing.
///
/// ★ `cfg(test)` rather than `pub(crate)` unconditionally, so nothing in the
/// shipped build can read the store without the retirement rule.
#[cfg(test)]
#[must_use]
pub(crate) fn recorded_for_test() -> Option<Declined> {
    LAST.with_borrow(|slot| *slot)
}

// ---------------------------------------------------------------------------
// The line
// ---------------------------------------------------------------------------

/// Draw the worded decline into the bar's single row, if one is live.
///
/// Drawn through [`super::disclosure_line`] rather than by hand, which is the
/// point of that function existing: the R128 defence is four small rules that
/// only work together — a bounded sub-region, a fixed row height,
/// `truncate()` rather than wrapping, and the full text on hover — and a third
/// hand-written copy would be a third chance to omit one of them.
///
/// **It does not make the bar taller**, and that matters more here than for
/// its neighbours rather than less. A decline arrives from a *keyboard chord*,
/// which is the gesture during which the operator's hands are furthest from
/// the thing they are looking at; if this line grew the bar, an active
/// `FitMode` would recompute its zoom from a smaller viewport on the very next
/// frame and the page would shrink under a gesture that, by construction,
/// changed nothing. "The page moved when the command did nothing" is the
/// worst-reading symptom on this surface.
/// [`tests::a_worded_decline_does_not_change_the_bar_height`] pins it.
pub(super) fn show(ui: &mut egui::Ui, doc: &OpenDoc) {
    let Some(declined) = live(ui.ctx(), doc) else {
        return;
    };
    super::disclosure::disclosure_line(ui, REGION_DECLINE, declined.line());
}

/// ★ **The funnel's floor**, split out under R2 when this file reached 1,530
/// lines. See `decline/floor.rs`'s header for why that particular seam: it is
/// the one part of this module that answers a question about somebody else's
/// protocol rather than about what a decline is.
mod floor;
/// Re-exported so that the one caller — `crate::app::actions::funnel` — still
/// says `decline::before_the_verb()`. The split is about where the code lives; a
/// call site should not have to learn that a submodule exists.
pub(crate) use floor::before_the_verb;

/// ★★★ **The two declines the text caret raises**, split out under R2 on
/// 2026-09-04 when `OPERATOR_REQUESTS.md` O127 took this file past 1,500 lines
/// for the second time. See `decline/textedit.rs`'s header for the seam and for
/// the argument both of them share — that a sentence in the wrong slot is
/// indistinguishable, from the operator's chair, from no sentence at all.
mod textedit;
/// Re-exported so the four call sites still say `decline::record_reflow(..)`
/// and `decline::record_enter_cannot_split()`. `floor`'s rule: the split is
/// about where the code lives, and a call site should not have to learn that a
/// submodule exists.
pub(crate) use textedit::{record_enter_cannot_split, record_reflow};

/// See `decline/tests.rs`.
#[cfg(test)]
mod tests;
