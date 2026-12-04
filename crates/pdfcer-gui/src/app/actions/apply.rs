//! # `app::actions::apply` — the other end of the funnel: what an [`Action`]
//! actually does
//!
//! Design and rationale: `docs/modules/pdfcer-gui/app/actions/apply.md`.

use super::RedactAction;

use super::forms::FieldAction;

use super::Action;
use crate::app::PdfcerApp;
use crate::app::prefs::offpage;
use crate::app::state::Status;
use crate::viewer;
use pdfcer_gui_base::formpreview::FormPreviewAction;

impl PdfcerApp {
    /// Apply every action raised during the frame just drawn.
    pub fn apply_actions(&mut self, actions: Vec<Action>, pixels_per_point: f32) {
        for action in actions {
            self.apply(action, pixels_per_point);
        }
    }

    /// Apply a single action.
    fn apply(&mut self, action: Action, pixels_per_point: f32) {
        // The three actions that are about WHICH document is open, matched
        // BEFORE the guard below.
        //
        // Every other arm acts on the open document, so the guard's "no
        // document: silently drop" is the right answer for all of them. It is
        // the wrong answer for these three, and in opposite directions: an Open
        // or a New with nothing open is the *ordinary* case — it is how the
        // operator gets their first document after launching with no argument —
        // and a Close with nothing open is a no-op that must still not be
        // reached through a path that assumes a document.
        //
        // All three consult `save_pending` first. See its own docs for the
        // rule; the short version is that an Open must not run out from under a
        // save, and that the one save this build has — `file.save_copy`, applied
        // two arms down — is **synchronous**, so it is never in flight across a
        // frame and there is nothing for these three to run out from under. It
        // is emphatically not "are there unsaved edits?"; see
        // `crate::app::save` section 3.
        //
        // Two more arms follow them for different reasons — `SaveCopy` because
        // the guard's silence is wrong for a chord, `Find` because of a borrow —
        // and each says so at its own site.
        //
        // The `_ => {}` arm moves nothing, and every arm that moves `action`
        // returns, so the value is still whole below. That is a property of the
        // control flow rather than a coincidence: adding an arm here that fell
        // through would be a use-after-move and the compiler would say so.
        match action {
            // The four arms that replace the open document live in
            // `super::document`, one function each, with the two guards they
            // share and the table that orders them.
            //
            // Moved there on 2026-08-19 when this file crossed R2's 1,500-line
            // gate. The seam was already drawn in prose above — *"the actions
            // that are about WHICH document is open"* — and it is a real one:
            // everything below acts ON the open document, and these four decide
            // WHICH document is open, or whether there is one. Different
            // subject, different failure mode. An arm below can be wrong about
            // a page; one of these can be wrong about an afternoon's work.
            //
            // They stay listed here, by name, rather than behind a single
            // catch-all, because this `match` is the one place a reader can see
            // the whole action vocabulary in order.
            Action::Open(path) => {
                self.apply_open(path);
                return;
            }
            // Beside `Open`, and returning like it: both replace what is on
            // screen with a freshly loaded document, so neither may fall through
            // to the edit-epoch bookkeeping below — there is no edit here.
            Action::OpenWithPassword { path, password } => {
                self.apply_open_with_password(path, &password);
                return;
            }
            Action::New => {
                self.apply_new();
                return;
            }
            // The FIFTH arm that replaces the open document, and the first
            // one that replaces it with *the same file read differently*.
            //
            // It returns like its four neighbours and for their reason: what
            // follows below is edit-epoch bookkeeping, and a re-load is not an
            // edit. The document that comes back has a brand-new `EditSession`
            // with an empty undo stack, because it is a new parse of the bytes
            // on disk — which is exactly why `apply_reread_with_duplicate_keys`
            // carries both of `super::document`'s guards.
            Action::RereadWithDuplicateKeys { policy } => {
                self.apply_reread_with_duplicate_keys(policy);
                return;
            }
            Action::NewSized {
                width_pt,
                height_pt,
            } => {
                self.apply_new_sized(width_pt, height_pt);
                return;
            }
            Action::Close => {
                self.apply_close();
                return;
            }
            // Beside `Close` and returning like it, for `Close`'s own
            // reason: nothing here is an edit, so it must not fall through to
            // the edit-epoch bookkeeping below. It raises a question and
            // returns; the acts it leads to happen in the drain.
            Action::OpenInAcrobat => {
                self.apply_open_in_acrobat();
                return;
            }
            // Not an edit, for `OpenInAcrobat`'s reason.
            Action::Outward(action) => {
                self.apply_outward(action, pixels_per_point);
                return;
            }
            // Beside the four above rather than below the document guard,
            // and for a third reason again: this arm needs `&mut self`, not
            // `&mut OpenDoc`. It reads a **parked** document's session while
            // it writes the active one's, which is a borrow the guard below
            // cannot express — everything past it has already narrowed `self`
            // to one document.
            Action::CloseDocument(slot) => {
                self.apply_close_document(slot);
                return;
            }
            Action::CloseOtherDocuments(keep) => {
                self.apply_close_other_documents(keep);
                return;
            }
            Action::InsertPagesFromOpenDocument {
                source_slot,
                pages,
                position,
                take,
            } => {
                self.apply_insert_from_open_document(source_slot, &pages, position, take);
                return;
            }
            // Save a copy — matched here for the guard's own reason rather
            // than for a borrow one, and it is the third kind of case this
            // pre-guard block holds.
            //
            // It needs `&self.status` and nothing else, so it could have sat
            // below with the rest. It is here because the guard's answer for
            // "no document" is a **silent** drop, and that is the wrong answer
            // for a command bound to `Ctrl+S`: a keymap reaches any command
            // from any state, and an operator who presses the save chord over
            // an empty shell must not be indistinguishable, in the trace, from
            // one whose keystroke never arrived. `Action::Find` is here for the
            // same half of the same argument.
            //
            // The arm routes and does not compute. Everything about what a save
            // IS — the suggested name, the picker, the incremental mode, the
            // `SaveOptions`, the write, what happens to the epoch (nothing) —
            // lives in `crate::app::save`, which is also where the reason this
            // runs in the apply phase rather than in the dispatcher is written
            // down. Note what it does NOT do: `vector_edit`. A save reads the
            // session (`to_incremental_bytes(&self)`), so there is no worker to
            // cancel, no `Arc::get_mut` to fail, no epoch to bump and no texture
            // to drop — see `save`'s section 2.
            // Save-in-place. A blank document with no file behind it never
            // reaches here: `dispatch` routes it to `file.save_copy` first,
            // because *"where does this go?"* is only the operator's to answer.
            // **The three saves**, all matched here for the same two
            // reasons: each asks a signature question that must run before the
            // document guard, and each returns rather than falling through.
            //
            Action::Save | Action::SaveCopy | Action::SaveAs => {
                super::saving::apply(self, &action);
                return;
            }
            // The third arm matched before the document guard, and it is
            // here for a **borrow** reason rather than for the guard's.
            //
            // Applying a find request needs two of this struct's fields at
            // once — `self.find` and the open document inside `self.status` —
            // and the guard below takes `&mut self.status` for the rest of the
            // function, after which `self.find` is unreachable. Splitting the
            // borrow has to happen while `self` is still whole, which is here.
            //
            // It is *also* correct on the guard's own terms: with nothing
            // open there is nothing to search, and saying so on the trace is
            // more useful than the guard's silent drop, because a keymap can
            // reach `edit.find` from any state and "the chord did nothing" and
            // "the chord did nothing because no document is open" need
            // different responses from whoever is reading the trace.
            // Signing, matched here for `Action::Find`'s BORROW reason
            // rather than for the guard's: it needs the open document and
            // `self.dialogs` at once, and the guard below takes
            // `&mut self.status` for the rest of the function. Its own module
            // carries the four steps, why it does not go through
            // `vector_edit`, and why the private key is not in this enum.
            #[cfg(feature = "signing")]
            Action::SignDocument { .. } => {
                super::sign::apply(self, &action);
                return;
            }
            Action::Find(request) => {
                let editable = self.capabilities().edit_content;
                match (&mut self.status, request) {
                    (Status::Open(doc), crate::find::FindRequest::Replace { all }) if editable => {
                        super::replace::apply(&mut self.find, doc, all);
                    }
                    (Status::Open(doc), _) => crate::find::apply(&mut self.find, doc, request),
                    _ => crate::diag::trace(|| {
                        // ui-text-exempt: diagnostic trace, never displayed in the UI
                        format!("find-declined request={request:?} reason=no-document")
                    }),
                }
                return;
            }
            // Matched HERE — above the `Status::Open` guard below —
            // because a **preference** is not a document action.
            //
            //
            // ⚠ The arm hands over `&mut self.prefs` and nothing else. That
            // is the enforcement of the seam rather than a courtesy: a future
            // member that needed the document could not be written against
            // this signature, and would be telling you it does not belong in
            // the family.
            Action::Pref(pref) => {
                super::prefs::apply(pref, &mut self.prefs);
                return;
            }
            Action::OneUndoStep(steps) => {
                let mark = self.undo_mark();
                for step in steps {
                    self.apply(step, pixels_per_point);
                }
                self.fold_since(mark);
                return;
            }
            _ => {}
        }

        let Status::Open(doc) = &mut self.status else {
            // No document: nothing to zoom, nothing to navigate. Silently
            // dropping the action is correct rather than lax — the controls
            // that raise these do not exist without a document, so reaching
            // here at all would mean a keyboard binding was installed
            // without its guard.
            return;
        };

        // The per-page raster ceiling, recomputed here rather than cached
        // because it depends on BOTH the current page's extent and the
        // display's density, either of which can change between frames (a
        // page step, a window dragged to a different monitor). Caching it
        // is how a guard passes its tests and still lets the operator zoom
        // into an allocation failure on the one machine that matters.
        // O24: the ceiling now honours the operator's configured maximum.
        // `zoom_ceiling` is the one place the whole-page limit and the region
        // tier are reconciled, so this site and `canvas::zoom` cannot answer
        // the question differently.
        // O186: and the ceiling this page has TAUGHT us, if it has taught
        // us one. Resolved here rather than inside `zoom_ceiling` because that
        // function is pure with respect to document state — it takes a page
        // extent and a density, not an `OpenDoc` — and keeping it that way is
        // what lets its whole ladder be unit-tested.
        //
        // Asked for **the current page** and at **the current epoch**, which
        // is the whole of the invalidation rule: a ceiling measured on sheet 7
        // says nothing about sheet 3, and one measured before an edit says
        // nothing about the page after it. Both narrowings are
        // `RasterCeiling::for_page`'s own contract; this site simply supplies
        // the two numbers it needs.
        let learned = doc.raster_ceiling.for_page(
            doc.view.page_index,
            doc.page_epochs.get(doc.view.page_index),
        );
        // In user-space units: the engine rasterises `unit` times the box,
        // and the operator's maximum is a magnification.
        let unit = doc.current_unit();
        let (w, h) = doc.current_extent();
        let max_zoom = viewer::zoom_ceiling(
            (w * unit, h * unit),
            pixels_per_point,
            doc.prefs.render_quality,
            self.prefs.max_zoom_percent * unit,
            learned,
        );
        let page_count = doc.pages.len();

        // Which zoom changes are DISCRETE, and why that matters.
        //
        // `settle_and_rasterize` debounces a zoom by 150 ms so a Ctrl+wheel
        // gesture — which emits dozens of intermediate values — rasterizes
        // once rather than dozens of times. A discrete *command* has no
        // gesture in flight, so waiting out that debounce would make a
        // keypress feel unresponsive for no benefit.
        //
        // So every zoom-changing arm except `ZoomBy` (the wheel path) sets
        // this flag. Getting it backwards is not a crash: it is a keyboard
        // zoom that lags by 150 ms, or a wheel gesture that re-rasterizes a
        // CAD sheet on every notch. Both were real behaviours in the old
        // shell's history, which is why the distinction is a named flag
        // rather than an inline condition.
        // `|=`, not `=`: several actions can be raised in one frame, and a
        // later non-zoom action must not clear a flag an earlier zoom
        // command set. `settle_and_rasterize` clears it once per frame,
        // which is the only place it may be cleared.
        //
        // Matched on a REFERENCE since `Action` stopped being `Copy` (see the
        // module docs): `matches!` moves its scrutinee, and the `match` below
        // needs the value.
        // `ZoomTo` belongs here and was missing when the variant landed —
        // the comment above already said "every zoom-changing arm except
        // `ZoomBy`", so the list and its own description disagreed. The
        // symptom was quiet: Actual size, from the button *and* from Ctrl+0,
        // waited out the 150 ms wheel-settle debounce before re-rastering,
        // as though it were a continuous gesture. A discrete command should
        // commit at once.
        doc.frame.zoom_commanded |= matches!(
            &action,
            Action::ZoomIn | Action::ZoomOut | Action::Fit(_) | Action::ZoomTo(_)
        );

        match action {
            // Handled above, before the guard that needs an open document —
            // which is the point, since three of them are how a document becomes
            // open. Spelled out rather than folded into a catch-all so that a
            // new variant added to the enum still fails to compile here.
            // ui-text-exempt: a panic message, read from a stack trace by
            // whoever moved one of these arms. Never rendered.
            Action::Open(_)
            | Action::OpenWithPassword { .. }
            | Action::New
            | Action::NewSized { .. }
            | Action::Close
            | Action::OpenInAcrobat
            | Action::Outward(_)
            | Action::CloseDocument(_)
            | Action::CloseOtherDocuments(_)
            | Action::InsertPagesFromOpenDocument { .. }
            | Action::Save
            | Action::SaveCopy
            | Action::SaveAs
            | Action::Find(_)
            | Action::Pref(_)
            | Action::OneUndoStep(_)
            | Action::RereadWithDuplicateKeys { .. } => {
                // ui-text-exempt: a panic message, read from a stack trace by
                // whoever moved one of these arms. Never rendered.
                unreachable!("handled before the document guard")
            }
            // Listed separately rather than folded into the run above, only
            // because it carries a `#[cfg]` and an attribute cannot be applied
            // to one alternative of an or-pattern.
            #[cfg(feature = "signing")]
            Action::SignDocument { .. } => {
                // ui-text-exempt: a panic message, read from a stack trace by
                // whoever moved the signing arm. Never rendered.
                unreachable!("handled before the document guard")
            }
            Action::Selection(action) => super::selecting::apply_action(doc, action),
            // A canvas gesture that refused, asking for its sentence. It
            // changes nothing about the document — see the variant's docs for
            // why it is an action at all, and `decline::CanvasDecline` for why
            // the payload is a two-armed list of this crate's own sentences
            // rather than a `Declined`.
            //
            Action::DeclineOnCanvas(what) => crate::app::status::decline::record_canvas(what),
            Action::ZoomBy(factor) => doc.view.zoom_by(factor, max_zoom),
            Action::ZoomIn => doc.view.zoom_in(max_zoom, unit),
            Action::ZoomOut => doc.view.zoom_out(max_zoom, unit),
            // **The view verbs**, in one arm and one function.
            //
            Action::Fit(_)
            | Action::ZoomTo(_)
            | Action::NextPage
            | Action::PrevPage
            | Action::GoToPage(_)
            | Action::GoToDestination(_)
            | Action::PickTag(_)
            | Action::RevealRect { .. } => {
                super::view::apply(doc, action, page_count, max_zoom);
            }
            // Every geometry verb, routed. The body is in
            // [`super::vector`], beside the enum, which is the pattern
            // [`super::dimensions`] already sets one arm below — and it is R2's
            // answer for this file as much as for `action.rs`: the seven arms
            // were 120 lines of a match that is otherwise a routing table.
            Action::Vector(action) => super::vector::apply(doc, action),
            // One markup annotation, through the same four-step protocol
            // every other document change uses.
            //
            // The arm routes; it does not compute. `markup::spec` is a pure,
            // unit-tested function of the kind and the two endpoints — which is
            // where the per-kind normalisation rule lives, and where it must
            // live, because "an arrow keeps its raw endpoints" is a rule with a
            // test rather than a line of wiring.
            //
            // `.map(|_| Vec::new())` adapts `add_markup`'s `ObjId` to the
            // disclosure list `vector_edit` traces, and the empty vec is a
            // statement rather than a placeholder: authoring an annotation
            // rewrites no existing operator, so there is nothing whose *form*
            // changed and therefore nothing rule 4 obliges us to disclose. The
            // new object's id is discarded because nothing here addresses it —
            // the Comments panel that will is a separate surface with its own
            // way of finding annotations on a page.
            // Every ce-dimension verb, routed. The body is in
            // `super::dimensions` — a sibling of `annots` and `pages`, split
            // out under R2 along the same seam — because the family shares a
            // rule this file cannot express in one arm: four of the eight
            // rewrite every member of a group across every page, and four
            // touch one annotation. See that module's header.
            //
            // The `CommitMarkup` arm below is deliberately NOT routed with
            // it, even though authoring a ce dimension and authoring a markup
            // look like the same act. They share no invalidation rule — a
            // markup has no group whose other members could move — and folding
            // them together would put a document-wide raster clear one careless
            // edit away from every markup placed on the canvas.
            Action::Dimension(action) => super::dimensions::apply(doc, action),
            Action::PreflightFix(fix) => super::preflightfix::apply(doc, &fix),
            Action::Prepress(run) => super::prepress::apply(doc, &run),
            // One image, one undo entry, and every disclosure it owes.
            //
            // The closure's return value IS the disclosure list — the funnel's
            // own mechanism — and here it carries the three facts an operator
            // cannot see at editing zoom: the effective resolution, whether the
            // picture kept its shape, and whether pdfcer re-encoded the source
            // rather than storing the file's own bytes. A picture placed at
            // 12 dpi and one placed at 300 look identical on screen and
            // different on paper, which is why the number is stated every time
            // rather than only when it is bad.
            //
            // `recompressed` reaches the catalog through its own `Display`.
            // Same call `text::images::import_failed` makes, for the same
            // reason: the value is a SPECIFIC explanation — a colour model PDF
            // has no space for, a filter pdfcer cannot re-emit — and a catalog
            // sentence would have to discard the half that is the whole answer.
            Action::InsertImage {
                page,
                rect,
                fit,
                image,
            } => super::picture::insert(doc, page, rect, fit, &image),
            Action::StampPicture { page, rect, image } => super::picture::stamp(
                doc,
                page,
                rect,
                &image,
                self.prefs.author_name.trim(),
                self.pen.opacity_option(),
            ),
            // One dictionary entry, through the same four-step protocol as a
            // page rewrite — because the protocol is what makes an edit
            // undoable, epoch-bumping and cache-invalidating, and a shortcut
            // for a "small" edit is how one edit ends up outside the log.
            //
            // Page `0` with a note, as every document-scoped verb here passes:
            // `/Info` is in the trailer and belongs to no page. The page
            // reaches `vector_edit` only for the trace line.
            //
            // **A completed recognition, applied as one edit.**
            //
            Action::ApplyOcr {
                pages,
                engine,
                output,
            } => super::ocrlayers::apply(doc, &pages, &engine, output),
            Action::RemoveOcrLayers { pages, engines } => {
                super::ocrlayers::remove(doc, pages.as_deref(), engines.as_deref());
            }
            Action::Deskew(step) => super::deskew::apply(doc, &step),
            Action::RepairFormFonts => super::formfonts::repair(doc),
            Action::FormPreview(FormPreviewAction::UsePages { choices, fillable }) => {
                super::formpages::apply(doc, choices, fillable);
            }
            Action::FormPreview(FormPreviewAction::Fill {
                path,
                page_instance,
                value,
                name,
                choices,
            }) => {
                super::formpages::fill(doc, &path, page_instance, &value, name.as_deref(), choices)
            }
            Action::ToggleRc4Append => crate::app::rc4::toggle(doc),
            // Registered only with `signing`; without it nothing raises this.
            Action::AddValidationEvidence {
                own_certs,
                allow_no_changes,
            } => {
                #[cfg(feature = "signing")]
                super::evidence::add(doc, own_certs, allow_no_changes);
                #[cfg(not(feature = "signing"))]
                let _ = (own_certs, allow_no_changes);
            }
            // Registered only with `timestamp`; without it nothing raises this.
            Action::ArchiveTimestamp { server } => {
                #[cfg(feature = "timestamp")]
                super::archive::stamp(doc, &server);
                #[cfg(not(feature = "timestamp"))]
                let _ = server;
            }
            Action::Layer(action) => super::layers::apply(doc, action),
            // Nothing is invalidated beyond the epoch, deliberately. Document
            // metadata is not drawn on any page, so clearing rasters would
            // throw away every cached page to no purpose — the one arm in this
            // file where the *absence* of an invalidation is the decision.
            Action::SetInfoField { field, value } => {
                vector_edit(doc, "set-info-field", 0, 1, |session| {
                    session
                        .set_info_field(field, value.as_deref())
                        .map(|outcome| match outcome.xmp {
                            pdfcer_core::edit::XmpSync::Skipped { reason, .. } => {
                                vec![crate::text::panels::docprops::xmp_skipped(
                                    crate::text::panels::docprops::info_label(field),
                                    reason,
                                )]
                            }
                            _ => Vec::new(),
                        })
                });
            }
            Action::SetInfoEntry { key, value, adding } => {
                super::infoentry::apply(doc, &key, value.as_deref(), adding);
            }
            // The `Option` is `markup::Refusal::Mismatched` arriving at the
            // only place it can: a kind holding another family's geometry.
            //
            //
            // The seam is this file's own, stated in its header and drawn
            // twice already (`super::pages`, `super::annots`): **this file
            // ROUTES and the family module DECIDES.** Eleven arms that each
            // destructured one variant and called one function two lines long
            // were routing spelled out eleven times; `annots::apply_action` is
            // the same routing in the file that owns the subject, where the
            // disclosure rules that govern all eleven are stated once.
            //
            // The author name travels rather than being read there.
            // `keep_author` is a fact about the DOCUMENT the raising surface
            // had in front of it, and the name is a fact about the OPERATOR
            // that only this scope can see — `AnnotAction::SetNote`'s own field
            // doc carries that split, and `annots::set_note` still applies it.
            Action::Annot(action) => {
                super::annots::apply_action(doc, action, self.prefs.author_name.trim());
            }
            Action::File(action) => super::importtext::apply_action(doc, action),
            Action::RecordReviewState(r) => {
                super::reviewstate::record(r, doc, self.prefs.author_name.trim());
            }
            Action::CommitMarkup {
                page,
                kind,
                geometry,
                pen,
            } => {
                if let Some(spec) = crate::canvas::markup::spec(kind, &geometry, pen) {
                    // `add_markup_with`, not `add_markup` — ONE verb and ONE
                    // undo entry for a translucent mark.
                    //
                    // This is the engine's own argument, and it is a defect
                    // argument rather than a convenience one. Authoring at an
                    // opacity used to take two calls (author, then restyle), and
                    // that is two undo entries: *"an operator who draws a
                    // translucent highlight and presses Ctrl+Z once gets an
                    // OPAQUE highlight, not no highlight. That is a state they
                    // never asked for and cannot have created any other way."*
                    //
                    // `opacity_option()` answers `None` at fully opaque, which
                    // writes no `/CA` at all — so a build whose operator never
                    // touches the control authors the same bytes it did before
                    // the control existed.
                    // `dash_option()` is `opacity_option`'s exact twin — see
                    // its doc — and it is sent HERE and not from
                    // `CommitTextMarkup` below, because a text markup draws no
                    // `/BS` border and the engine documents the field as ignored
                    // for all four of them.
                    let options = pdfcer_core::edit::MarkupOptions {
                        opacity: pen.opacity_option(),
                        dash: pen.dash_option(),
                        // A highlighter shape multiplies into the page rather
                        // than covering it, as a text highlight does.
                        highlighter: pen.wash == crate::canvas::markup::pen::Wash::Shape,
                        ..Default::default()
                    };
                    crate::diag::trace(|| {
                        format!(
                            "markup-author kind={kind:?} wash={:?} highlighter={}",
                            pen.wash, options.highlighter
                        )
                    });
                    super::markupdest::author(
                        doc,
                        "add-markup",
                        page,
                        &spec,
                        &options,
                        pen.on_page,
                    );
                } else {
                    crate::canvas::markup::decline(
                        kind,
                        page,
                        crate::canvas::markup::Refusal::Mismatched,
                    );
                }
            }
            // Placing a text-bearing annotation CHANGES NOTHING. It opens the
            // dialog, and the words decide whether anything is authored.
            //
            //
            // And they cannot be handed to a router either, for a borrow
            // reason worth stating because it is invisible until you try it:
            // `doc` above IS `&mut self.status`. Passing `doc` and
            // `&self.status` to one function is two borrows of one field and
            // will not compile. It works *inside* an arm only because NLL ends
            // `doc`'s borrow at its last use, which is `field_names(doc)` on
            // the line before. That is a real constraint on how far this
            // family's arms can be moved, not an accident of style.
            //
            // Placing a form control CHANGES NOTHING, exactly as placing a
            // text-bearing annotation does. It opens the dialog, and the
            // details decide whether anything is authored. The document is read
            // HERE rather than at the canvas, because generating the field's
            // name needs the existing ones and a gesture has no business
            // parsing an `/AcroForm`.
            Action::Field(FieldAction::Begin { page, kind, rect }) => {
                let existing = super::forms::field_names(doc);
                let draft = self.form_defaults.next_in(kind, &existing, |group| {
                    super::forms::radiogroup::exports(doc, group)
                });
                self.dialogs
                    .open_form_field(&self.status, page, rect, draft);
            }
            // …and this is the one that reaches the document, through the same
            // `vector_edit` funnel every other authoring verb uses.
            //
            // The settings are remembered on the way past — the operator's
            // *"remember last settings"* — and remembered HERE rather than in
            // the dialog, because this is the point at which they were
            // ACCEPTED. Remembering at the dialog would remember a draft the
            // operator then cancelled.
            Action::Field(FieldAction::Commit { page, rect, draft }) => {
                self.form_defaults.remember(&draft);
                super::forms::author::author(doc, page, rect, &draft);
            }
            // The restyle family, routed like every other sub-verb. Its arm
            // is one line and its module is four hundred, which is the right
            // proportion: what happens here is a decision about WHICH runs and
            // in WHAT ORDER, and neither is a fact this file knows.
            Action::TextStyle { page, runs, change } => {
                super::textstyle::apply(doc, page, &runs, &change);
            }
            Action::AddStyleDonor => super::textstyle::donor::add(doc),
            // Everything else in the family needs the document and nothing
            // else, so it routes the way `Vector`, `Dimension` and `Page` do.
            Action::Field(FieldAction::Sign { field, page, rect }) => {
                self.dialogs
                    .open_hand_sign(&self.status, &field, page, rect);
            }
            Action::Field(FieldAction::SignWithId { field }) => {
                #[cfg(feature = "signing")]
                self.dialogs.open_sign_on(
                    &self.status,
                    self.prefs.sign_timestamp_server.as_deref(),
                    &field,
                );
                #[cfg(not(feature = "signing"))]
                let _ = field;
            }
            Action::Field(FieldAction::HandSign {
                field,
                page,
                rect,
                signature,
                placement,
            }) => super::handsign::place(doc, &field, page, rect, &signature, placement),
            Action::Field(action) => super::forms::apply(doc, action),
            Action::BeginTextAnnot { page, kind, rect } => match kind {
                crate::canvas::textannot::TextAnnotKind::Attachment => {
                    if let Some(file) = super::attachannot::pick() {
                        self.dialogs
                            .open_attach_annot(&self.status, page, rect, file);
                    }
                }
                crate::canvas::textannot::TextAnnotKind::Sound => {
                    if let Some(file) = super::soundannot::pick() {
                        self.dialogs
                            .open_sound_annot(&self.status, page, rect, file);
                    }
                }
                crate::canvas::textannot::TextAnnotKind::Screen => {
                    if let Some(file) = super::screenannot::pick() {
                        self.dialogs
                            .open_screen_annot(&self.status, page, rect, file);
                    }
                }
                _ => self.dialogs.open_text_annot(&self.status, page, kind, rect),
            },
            Action::NewComment(comment) => {
                super::newcomment::apply(doc, &self.prefs, self.pen, comment);
            }
            // …and this is the one that reaches the document, through the same
            // `vector_edit` funnel every other authoring verb uses. The engine
            // verb differs (`add_text_annotation` rather than `add_markup`)
            // because the spec type does; nothing else about the protocol does.
            //
            // **…and it forks.** `custom` is `Some` only when the operator
            // picked one of his OWN stamps, and it wins over `stamp`. The two
            // routes share a gesture and a dialog and nothing else — see
            // `super::customstamp`'s header §*The fork*, which carries why
            // `kind` is not consulted and why `..` is right on this arm.
            Action::CommitTextAnnot {
                page,
                rect,
                custom: Some(custom),
                ..
            } => super::customstamp::place(doc, &custom, page, rect),
            Action::CommitTextAnnot {
                page,
                kind,
                rect,
                text,
                stamp,
                stamp_size,
                icon,
                custom: None,
                callout,
            } => super::textannot::commit(
                doc,
                &self.prefs,
                &super::textannot::Placement {
                    page,
                    kind,
                    rect,
                    stamp,
                    stamp_size,
                    icon,
                    callout,
                },
                &text,
                self.pen.text_annot_colour(kind),
                self.pen.opacity_option(),
            ),
            // One text markup, through the SAME funnel and the same engine
            // verb as the drag-shaped kinds above.
            //
            // The label differs (`add-text-markup`) and nothing else does, which
            // is the point: a `/Underline` and a `/Square` are one
            // `add_markup(page, &spec)` apart, so the four-step protocol, the
            // undo entry, the epoch bump and the texture drop are not written a
            // second time for a second family of annotation.
            //
            // The arm routes; it does not compute. `markup::text::spec` is a
            // pure, unit-tested function of the kind, the quads and the pen, and
            // the quads themselves were derived once, by `textsel::resolve`,
            // from the same pass that painted the wash the operator was looking
            // at when they pressed the button.
            //
            // The `pen` comes off the ACTION, never off `self`. It was sampled
            // in `dispatch` at the moment the operator invoked the command; this
            // arm runs at the end of the frame, by which time the live pen may
            // have moved. Reading it here would author the mark in a colour the
            // operator had not chosen when they asked — the exact hazard
            // `Action::CommitMarkup`'s `pen` field documents, and the exact
            // reason this variant grew one.
            //
            // Note the second-order consequence, which is deliberate and is
            // documented at `canvas::textsel` §7: `vector_edit` bumps
            // `edit_epoch`, so the selection that authored this annotation is
            // **stale on the next frame** and its wash disappears. Acrobat keeps
            // its selection across a markup; this does not, because the epoch is
            // the only staleness signal there is and refining it into kinds of
            // edit would be a second rule living outside the module that owns
            // the first.
            Action::CommitTextMarkup {
                page,
                kind,
                quads,
                pen,
            } => {
                let spec = crate::canvas::markup::text::spec(kind, quads, pen);
                // The same options as the drag-shaped kinds above, for the same
                // reason and off the same pen. A translucent HIGHLIGHT is the
                // case that matters most here: a highlight is the one markup
                // whose whole job is to sit over text and let it show through,
                // and `/CA` is the only key that does that — a highlighter's
                // yellow is otherwise a solid band over the words.
                let options = pdfcer_core::edit::MarkupOptions {
                    opacity: pen.opacity_option(),
                    ..Default::default()
                };
                super::markupdest::author(
                    doc,
                    "add-text-markup",
                    page,
                    &spec,
                    &options,
                    pen.on_page,
                );
            }
            // **The commit `DEFECTS.md` D4b is about**, and the two lines
            // that make it different from the old shell's are `plan`'s.
            //
            // The old shell wrote, at its ONLY call site:
            //
            // ```text
            // doc.session_mut().edit_text(&req, &EditOptions::default())
            // ```
            //
            // `EditOptions::default()` is `FollowerDisposition::Reflow`, for
            // every run on every page of every document — so a right-aligned
            // tail was pushed off its margin and a rotated line's tail was slid
            // sideways along an axis its baseline does not run down. Neither is
            // a missing feature; both are the wrong arithmetic, chosen by
            // default because the type was constructible at the point of use.
            //
            // The arm still routes. `canvas::textedit::plan` is where the rule
            // lives, and it is one call: it re-derives the provenance pin, reads
            // the run's matrices, asks the engine for the block's alignment, and
            // returns the request and the options together so a caller cannot
            // take one without the other.
            //
            Action::CommitTextEdit {
                page,
                run,
                original,
                replacement,
                reface,
                workarounds,
            } => super::textcommit::commit_text_edit(
                doc,
                &super::textcommit::Typed {
                    page,
                    run,
                    original: &original,
                    replacement: &replacement,
                },
                reface.as_ref(),
                workarounds,
            ),
            // New page text, through the same funnel and the same four steps.
            //
            // `AddTextRequest::new` supplies the engine's own documented default
            // — a bundled 12-pt black Helvetica run — and this arm does not
            // override it. That is a decision and not an omission: a font, size
            // and colour picker is a *surface*, and `RIBBON_IA.md` P3's rule is
            // that a capability which is absent renders nothing rather than a
            // control that explains itself badly. Picking a face here from
            // nothing would be this arm computing rather than routing, and the
            // engine's default is the one answer that is already argued
            // somewhere. What the operator gets today is legible, real page
            // content they can undo; what they do not get yet is a choice about
            // its appearance, and `Format` is where that lands.
            // Insert another document's pages — a PAGE verb, so its body
            // lives in `pages` beside rotate, delete, reorder and extract, and
            // this arm routes. See `pages::insert_from_file` for why it must
            // mutate the session rather than replace it.
            // Restyle a placed markup, through the same four-step protocol
            // every other document change uses.
            //
            // The arm routes; it does not compute. Which field is `Some` was
            // decided by the control the operator moved, in
            // `panels::properties::markup`, and assembling a `MarkupStyle` here
            // from anything would be this arm making a decision the surface
            // already made — the failure `MarkupStyle`'s own doc names.
            //
            // `report.dropped` is carried into the disclosure list rather than
            // discarded, and it is the whole reason this verb returns one:
            // regenerating an appearance loses anything the original expressed
            // OUTSIDE the model pdfcer draws — a border effect it does not
            // author, a producer's own decoration — and the dictionary key
            // survives while the picture does not. Rule 4: an inference the
            // operator cannot see still owes an off-canvas report.
            Action::SetMarkupStyle { page, id, style } => {
                vector_edit(doc, "set-markup-style", page, 1, |session| {
                    session.set_markup_style(id, &style).map(|report| {
                        super::annots::styleread::trace_applied(session, id);
                        report
                            .dropped
                            .iter()
                            .map(|d| crate::text::panels::properties::markup_dropped(*d).to_owned())
                            .collect::<Vec<String>>()
                    })
                });
            }
            Action::CommitAddText {
                page,
                origin,
                text,
                pen,
                wrap,
            } => super::addtext::commit(
                doc,
                super::addtext::Placed {
                    page,
                    origin,
                    text,
                    pen,
                    wrap,
                },
            ),
            // The three things a mode change does. See the variant's docs
            // for why each one is here and not somewhere more convenient.
            //
            // The no-op guard is not an optimisation: the ribbon raises this
            // on every click, including a click on the position that is
            // already active, and without the guard each of those would drop
            // every strip raster and re-render the visible pages.
            Action::SetPageDisplay(display) => {
                if doc.view.display != display {
                    doc.view.display = display;
                    doc.strip_rasters.clear();
                    // `tracked_page` follows, so the new arrangement does not
                    // read the current page as "navigated to" and scroll to it
                    // on its first frame.
                    doc.tracked_page = doc.view.page_index;
                    // **…and the view snaps back to the middle** —
                    // `OPERATOR_REQUESTS.md` O177, first half:
                    //
                    // > *"when switching the view from scroll pages to show one
                    // > page at a time or show two pages side by side the page
                    // > or pages view should snap back to center of the
                    // > canvas."*
                    //
                    //
                    // Only for a **non-continuous** target, and the gate is
                    // read from the mechanism rather than chosen: under a
                    // continuous mode `canvas::strip::page_scroll_offset` owns
                    // where the strip sits, and it no-ops for exactly one frame
                    // because of the `tracked_page` line above. Arming a
                    // recentre there would put a second opinion into a decision
                    // that already has an owner, and the operator's sentence
                    // does not ask for one — the two arrangements he names are
                    // both non-continuous.
                    //
                    // Spent by `canvas::fit::placement`, unconditionally, on
                    // the next frame. See `OpenDoc::recentre`.
                    doc.recentre = !display.is_continuous();
                }
                // Recorded unconditionally, because the operator has stated a
                // choice and a document that was showing the mode by *default*
                // has nothing on disk saying so. `remember` is itself a no-op
                // when the file already says this, so a repeated click still
                // costs no write.
                //
                // …and only for a document that HAS a file. `stored_under`
                // is the one predicate that says so. A created document's path
                // is a name, so writing here would store an arrangement
                // against `Untitled 1.pdf` — which the next session's
                // `Untitled 1.pdf` would then inherit, having chosen nothing.
                if let Some(path) = doc.stored_under() {
                    crate::viewer::remembered::remember(path, display);
                }
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!(
                        "page-display-set mode={} page={}",
                        display.id(),
                        doc.view.page_index
                    )
                });
            }
            Action::SetLayerVisible { group, visible } => doc.set_layer_visible(group, visible),
            Action::ResetLayers => doc.reset_layers(),
            Action::ToggleAnnotations => {
                let showing = doc.annotations_visible();
                doc.set_annotations_visible(!showing);
            }
            Action::SetSeparations(preview) => {
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!(
                        "output-preview-set on={} hidden={}",
                        u8::from(preview.is_some()),
                        preview.as_ref().map_or(0, |p| p.hidden.len())
                    )
                });
                doc.separations = preview;
            }
            Action::ToggleViewChrome(chrome) => {
                let on = !chrome.read(&doc.view);
                chrome.write(&mut doc.view, on);
                // One of the six has a REMEMBERED answer, kept per
                // ribbon mode; `prefs::offpage::remember` owns which one and
                // is a no-op for the rest, so this arm stays one arm. The
                // borrow is legal because `self.status` (which `doc` came
                // from), `self.prefs` and `self.ribbon` are three fields.
                let mode = self.ribbon.mode().map(str::to_owned);
                offpage::remember(chrome, on, &mut self.prefs, mode.as_deref());
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!("view-chrome {chrome:?} on={on}")
                });
            }
            // The guides are stored and written to disk in one step, because
            // the file IS the store's authority: `remember` is a
            // read-modify-write of the whole line, so there is no half-applied
            // state to guard against and nothing to reconcile on the next
            // open. Unconditional, exactly as `SetPageDisplay`'s `remember` is
            // — a `Guides` that equals what is already there is a gesture that
            // raised no action at all (`canvas::guides::release` compares
            // before it pushes), so a redundant write is unreachable rather
            // than merely cheap.
            // …with the same `stored_under` guard `SetPageDisplay` carries,
            // for the same reason and against the same failure: a guide
            // position stored under a name rather than a location is a guide
            // the next `Untitled 1.pdf` inherits. The guides still work in the
            // session — they live on `doc` — they simply are not persisted for
            // a document that has nowhere to persist them to.
            Action::SetGuides(guides) => {
                doc.guides = guides;
                if let Some(path) = doc.stored_under() {
                    crate::canvas::guides::remember(path, &doc.guides);
                }
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed in the UI
                    format!(
                        "guides-set n={} page={}",
                        doc.guides.len(),
                        doc.view.page_index
                    )
                });
            }
            // The three REDACTION arms live in `super::redact`.
            //
            Action::Redact(
                redaction @ (RedactAction::BySearch { .. }
                | RedactAction::WholePage { .. }
                | RedactAction::RemoveMark { .. }
                | RedactAction::Pending(_)
                | RedactAction::ApplyNow { .. }
                | RedactAction::OffPage { .. }),
            ) => {
                super::redact::apply(doc, redaction, &self.settings, self.prefs.redaction_reach);
            }
            // Its own module, not a fourth arm in `redact`: it is the only
            // marking route whose geometry comes from the CANVAS.
            Action::Redact(RedactAction::Selection { appearance }) => {
                super::redactsel::mark_selection(doc, &appearance);
            }
            //
            // The cut is along the seam that module's header already draws —
            // *"a page index is a position, not an identity"* — and it is what
            // took the panel-selection consequences with it: a delete clears
            // the picks, a reorder remaps them, a rotation leaves them alone.
            // Those three answers to one edit are the whole subject over there,
            // and they were the only part of it living here.
            // The separation policy travels from the settings store, which
            // this scope can see and `pages::apply` cannot. See `pages::delete`
            // for the promise it was until 2026-08-28.
            Action::Page(action) => {
                let policy = super::pages::PagePolicy {
                    separations: self.settings.separations,
                    labels: self.prefs.page_labels,
                };
                super::pages::apply(doc, &mut self.panels, action, policy);
            }
            Action::Region(action) => super::region::apply(doc, action),
            // One line, like its neighbours: the whole of this verb — its two
            // correctable refusals, its three unreachable ones and the three
            // conditional clauses of its disclosure — is `super::forms`, whose
            // header carries the measurement that makes the wording necessary.
            // An export changes NOTHING — no `vector_edit`, no undo entry,
            // no epoch bump, no invalidation. It reads the open page and writes
            // a different file, which is why its body is in `super::export`
            // rather than beside the mutations. See that module's header.
            // One arm for the three file-picker verbs. See
            // `super::write::WriteAction` for why they are a family: they are
            // `Action`s only because a native dialog must not open inside a
            // layout pass, and none of them changes the open document.
            Action::Text(super::text::TextAction::Reflow { page, block, width }) => {
                super::textstyle::reflow(doc, page, block, None, width);
            }
            Action::Text(super::text::TextAction::Align {
                page,
                blocks,
                alignment,
            }) => super::textstyle::align(doc, page, &blocks, alignment),
            Action::Text(super::text::TextAction::SpanStyle {
                page,
                from,
                to,
                expected,
                change,
            }) => super::textstyle::span::apply(doc, page, (from, to), &expected, &change),
            Action::Text(super::text::TextAction::Decorate {
                page,
                from,
                to,
                expected,
                kind,
            }) => super::textstyle::span::decorate(doc, page, (from, to), &expected, kind),
            // The one arm here that changes no document. It carries a
            // sentence from a keystroke handler across the `crate::app`
            // boundary to the bar — see the variant's own docs for why a
            // keypress needs an `Action` to speak at all.
            Action::Text(super::text::TextAction::EnterCannotSplit(why)) => {
                crate::app::status::decline::record_enter_cannot_split(why);
            }
            Action::Text(super::text::TextAction::CommitBlock {
                page,
                run,
                block,
                text,
            }) => super::blocktext::commit(doc, page, (run, block), &text),
            Action::Text(super::text::TextAction::CommitRecognised { page, block, text }) => {
                super::blocktext::commit_recognised(doc, page, block, &text);
            }
            // The second arm here that changes no document, and for the same
            // reason: a keystroke handler in `canvas::` cannot reach the
            // decline store, which is `pub(super)` of `crate::app` on purpose.
            // The character was already declined before this ran — this arm
            // only says so, on the bar and in the properties panel.
            Action::Text(super::text::TextAction::KeyRefused {
                page,
                run,
                character,
                two_ways,
                base_font,
            }) => {
                crate::app::status::decline::record_key_refused(
                    page, run, character, two_ways, base_font,
                );
            }
            Action::Write(write) => match write {
                // (the enum is `super::write::WriteAction`)
                super::write::WriteAction::Dxf { pages, options } => {
                    super::export::dxf(doc, &pages, &options)
                }
                // O120. The refusal of an impossible combination, the picker
                // and the whole disclosure live in `super::export::image`.
                super::write::WriteAction::Image { plan } => super::export::image(doc, &plan),
                // The extraction, the scan refusal, the picker and the whole
                // disclosure live in `super::export::text`. The refusal is the
                // interesting half: a scanned page extracts successfully and
                // returns nothing, and a zero-byte `.txt` on disk is
                // indistinguishable from a successful export.
                super::write::WriteAction::Text { plan } => super::export::text(doc, &plan),
                super::write::WriteAction::Tables { plan } => {
                    super::export_tables::export(doc, &plan)
                }
                super::write::WriteAction::FormData => super::export::form_data(doc),
                super::write::WriteAction::Word { plan } => super::export_word::export(doc, &plan),
                super::write::WriteAction::PurgePasswords => {
                    super::purge_passwords::purge(doc);
                }
                super::write::WriteAction::RemoveMetadata { ids } => {
                    super::remove_metadata::remove(doc, &ids);
                }
                super::write::WriteAction::Structure => super::structure::export(doc),
                super::write::WriteAction::CompileStructure { edited } => {
                    super::structure::compile(doc, &edited);
                }
                // O169. The picker, the folder Acrobat scans, and the
                // whole disclosure live in `super::stamps`. It changes no
                // document: the ticked pages are extracted into a new one and
                // the names are written to THAT, which is what makes
                // `Save as stamp collection…` legal in Read mode.
                super::write::WriteAction::StampCollection { plan } => {
                    super::stamps::collection(doc, &plan);
                }
                super::write::WriteAction::Compacted { bytes, before } => {
                    crate::app::save::compacted(doc, &bytes, before);
                }
            },

            // Unlike its two neighbours above, this one DOES change the
            // document - it is here rather than in `super::export` for that
            // reason alone. One undo entry, one epoch bump, and every page
            // re-rasterized, because a font gaining a program changes how it
            // draws everywhere it is used.
            Action::EmbedFonts { request } => super::fonts::embed(doc, &request),
            Action::UnembedFonts { request } => super::fonts::unembed(doc, &request),
            // The bookmark family — add, rename, delete-with-its-subtree.
            //
            Action::Bookmark(action) => super::bookmarks::apply(doc, action),
            Action::Link(action) => super::links::apply(doc, action),
            Action::Group(action) => super::group::apply(doc, action),
            // The attachment family — attach, remove, save one out.
            //
            // One line, like its neighbours. What its module carries and this
            // arm must not restate: all three open a native file dialog, so the
            // picker lives in the APPLY phase rather than in the widget that
            // asked for it; two of the three mutate and go through
            // `vector_edit`, and `SaveCopy` deliberately does not, because it
            // changes nothing and bumping the epoch for it would retire a
            // disclosure that is still true.
            #[cfg(feature = "3d")]
            Action::Attachment(super::attachments::AttachmentAction::ViewModel { artwork }) => {
                // The one choke point for 3D content: the canvas click and the
                // Attachments panel's View… both arrive here.
                let plays = doc.models_trusted_once || self.prefs.trust.plays_3d(Some(&doc.path));
                let page = artwork.page_index;
                crate::diag::trace(|| {
                    // ui-text-exempt: diagnostic trace, never displayed
                    let decision = if plays { "play" } else { "ask" }; // ui-text-exempt: trace tokens
                    format!("model3d-decision decision={decision} page={page}")
                });
                if !plays {
                    self.dialogs.open_model_trust(artwork);
                    return;
                }
                match super::models::load_view(doc, &artwork) {
                    Ok(model) => {
                        self.dialogs.open_model_view(
                            (doc.path.clone(), doc.serial),
                            artwork,
                            model,
                            self.prefs.walk_eye_mm,
                            self.prefs.model_start_walk,
                            &self.prefs.model_view,
                        );
                    }
                    Err(said) => {
                        crate::diag::trace(|| {
                            // ui-text-exempt: diagnostic trace, never displayed
                            format!("model-view-declined page={}", artwork.page_index)
                        });
                        super::record_note(doc.edit_epoch, said);
                    }
                }
            }
            Action::Attachment(action) => super::attachments::apply(doc, action),
            // The form-XObject family — give this page its own copy, today.
            //
            // One line, like its three neighbours. The one thing its module
            // carries that a reader of THIS file needs: every refusal is worded
            // from inside the `vector_edit` closure rather than falling to the
            // generic `Err` arm below, because a silent decline on this verb
            // reads as SUCCESS — the copy is byte-identical, so refused and
            // applied look exactly alike on the canvas.
            Action::XObject(action) => super::xobject::apply(doc, action),
            // **Undo and redo**, through the same [`vector_edit`] funnel every
            // other document change goes through — which is the whole of why
            // these two arms are one line each. See [`history_step`].
            // **Everything on the page, wherever it now sits** — and the
            // whole argument for the command, which `Action::SelectAllOnPage`
            // points here for.
            //
            // The operator, 2026-09-01: *"we should be able to select things off
            // the side of the page, especially since I sometimes drop objects
            // there, and when I do I can't get them back."*
            //
            // He is describing a ONE-WAY DOOR. `canvas::present` allocates the
            // page's own rectangle as the interaction area, and its comment
            // gives the right reason: a hit area reaching off the sheet would
            // overlap its neighbours in a continuous strip. So an object dragged
            // past the edge sits outside every rectangle that can be clicked,
            // outside any rubber band that can be drawn, and outside the crop
            // box that decides what is painted. Invisible, unreachable, and
            // still in the file.
            //
            // This is the way out of the room, and it is deliberately NOT a
            // fix for off-page input sensing — a band still cannot be started
            // off the sheet, and `OPERATOR_REQUESTS.md` O88's direction-
            // sensitive marquee is still owed. What recommends it is that it is
            // buildable and verifiable in one sitting, where the gesture work is
            // not, and it turns "I cannot get them back" into one keystroke
            // today.
            //
            // CONTENT only. Annotations, form widgets and ce dimensions have
            // their own surfaces and are not in `PageObjects`; sweeping all four
            // kinds into one selection would produce a set most of this shell's
            // verbs would then refuse.
            //
            // Asked for by a rect that cannot fail to contain: `Rect::EVERYTHING`
            // through the same `hit_test_rect` a rubber band uses, rather than
            // by walking `PageObjects::objects` and minting ids here. Two
            // reasons, and the second is the load-bearing one:
            //
            // 1. The provider owns the `TargetId` encoding — page objects and
            //    form leaves are different index spaces and only it mints
            //    either. A hand-rolled `0..objects.len()` would produce
            //    `Object(i)` for everything and silently drop every leaf.
            // 2. **`MarqueeMode::Enclosed` against an infinite rect selects
            //    everything by construction**, including objects with negative
            //    or out-of-page coordinates, which is exactly the case this
            //    command exists for. Nothing has to be special-cased for
            //    off-page geometry because nothing is bounded.
            // The refusal list is DATA, not an error — the call succeeds
            // with a partial result, which is what the request asked for:
            // "nine changed", not "done".
            Action::SetObjectPaint {
                page,
                objects,
                leaves,
                fill,
                stroke,
            } => {
                super::apply::vector_edit(doc, "set-object-paint", page, objects.len(), |s| {
                    let (paint, reach) = if leaves {
                        let o = s.set_object_paint_in_form(page, &objects, fill, stroke)?;
                        (o.paint, o.reach.map(|r| r.disclosures))
                    } else {
                        (s.set_object_paint(page, &objects, fill, stroke)?, None)
                    };
                    let pdfcer_core::edit::PaintOutcome {
                        changed,
                        refused,
                        disclosures,
                        ..
                    } = paint;
                    let (changed, refused) = (changed.len(), refused.len());
                    let mut notes = vec![if refused == 0 {
                        crate::text::paint::recoloured(changed)
                    } else {
                        crate::text::paint::recoloured_partly(changed, refused)
                    }];
                    notes.extend(disclosures);
                    notes.extend(reach.into_iter().flatten());
                    Ok::<_, pdfcer_core::edit::EditError>(notes)
                });
            }
            Action::SetObjectStrokeStyle {
                page,
                objects,
                leaves,
                style,
            } => super::strokestyle::apply(doc, page, &objects, leaves, &style),
            Action::Undo => super::history::history_step(doc, super::history::Direction::Undo),
            Action::Redo => super::history::history_step(doc, super::history::Direction::Redo),
            // Reaching here means the frame's drain was removed or moved.
            // Traced rather than ignored: the symptom otherwise is a control
            // that does nothing on every press, with no evidence why.
            Action::Command(id) => crate::diag::trace(|| {
                format!(
                    // ui-text-exempt: diagnostic trace, never displayed.
                    "command-action-undrained id={id}"
                )
            }),
        }
    }
}

/// Apply **one** vector-geometry edit to `doc`, as one undoable command.
///
/// The shared body of every arm above that changes the document — Delete, the
/// three move verbs, and [`Action::CommitMarkup`].
///
/// **Markup joins it rather than getting its own copy**, and the name is now a
/// little narrow for what it does. That is the better trade: `add_markup` needs
/// the identical four steps in the identical order — the worker cancelled
/// first, the mutation through `Arc::get_mut`, the epoch bumped so the canvas
/// re-resolves and the raster is rebuilt, the texture dropped — and the only
/// thing it does differently is return an `ObjId` where the vector verbs return
/// a disclosure list. That is one `.map` at the call site, against a whole
/// second hand-written copy of a protocol whose entire reason for existing is
/// that four hand-written copies would be four chances to omit a step.
///
/// It exists as one function rather than five copies for
/// the reason the ordering below is load-bearing: each of the four steps is a
/// separate way to end up with an edit that is silently declined or a page that
/// silently keeps drawing what was just changed, and four hand-written copies
/// of a four-step protocol is four chances to omit a step. The `label` and the
/// operand count are carried only so the trace can say which verb ran.
///
/// # The four things that have to happen in this order
///
/// 1. **Stop the render worker.** `OpenDoc::session` is an `Arc` precisely so
///    a worker can hold a clone while it rasterizes, and
///    `RenderWorker::cancel_and_wait`'s own docs call itself *"the choke
///    point that makes `Arc<EditSession>` sound"*: `Arc::get_mut` fails while
///    any other strong reference exists, so a mutation attempted mid-render
///    would simply be refused. Cancelling first is what turns "sometimes
///    refused, depending on how fast the page rasterized" into "always
///    applied".
/// 2. **Mutate through `Arc::get_mut`.** A `None` here is not a panic: it
///    means something else still holds the session, which is a bug in the
///    caller's ordering rather than in the operator's document. It is traced
///    and the edit is declined, because declining an edit is recoverable and
///    corrupting one is not.
/// 3. **Bump `edit_epoch`.** `OpenDoc::edit_epoch`'s own doc comment names
///    this exact seam: *"the first mutating arm added to
///    `PdfcerApp::apply` must bump it"*, so the object-count trace re-reads
///    and — the part that matters here — the canvas's selection re-resolves
///    against the new decomposition rather than keeping an entry that now
///    names a hole.
///
///    **A move needs the epoch bump for the geometry, not for the identity.**
///    `move_*` rewrites operator operands in place and adds or removes no
///    operator, so paint-order indices are stable across it — measured, by
///    `crates/pdfcer-core/tests/object_identity_across_edits.rs`. The selection's
///    *entries* therefore survive untouched and nothing has to be remapped;
///    what has changed is where each entry's outline goes, and the epoch is
///    what makes `SelectionState::resolve` recompute it. `delete_*` excises
///    byte spans and does renumber, which is the case
///    `pdfcer_core::vector::remap_index_after_delete` exists for.
/// 4. **Drop the cached texture** — see below.
///
/// # The disclosures, and the one thing this function cannot yet discharge
///
/// Every vector verb returns `Result<Vec<String>, EditError>`, and the
/// `Vec<String>` is the **disclosure list**: operator-facing strings the
/// surgery owes under rule 4, non-empty when the edit had to change an
/// operator's *form* to express the request — an `re` rectangle expanded into
/// explicit segments, an implicitly-started subpath's `m` materialised. The
/// drawing is unchanged but the bytes are no longer recoverable by reversing
/// the gesture, and rule 4 forbids letting the operator find that out from a
/// diff.
///
/// They are traced here, in full, so nothing is lost. **Tracing is not
/// surfacing**: a disclosure belongs on an operator-visible surface, and the
/// status line is `app::status`'s to own, not this module's to invent.
///
///
/// The paragraph above used to end *"That is the outstanding half"*, and it is
/// no longer outstanding. The list is now **recorded as well as traced** — as
/// an [`EditDisclosure`] stamped with the epoch this edit produced — and
/// [`crate::app::status`] draws it in the bar beside the fill disclosure it
/// copies, on the row that may not grow (R128).
///
/// Three things about that, each a decision:
///
///
/// # Why the cached texture is dropped
///
///
/// The *right* fix is for the texture's key to carry a content generation, so
/// staleness is a property of the key rather than something each mutating arm
/// has to remember. That key lives in `render/`, which is not this module's to
/// extend; this is the honest interim, and it is one line in one shared
/// function rather than a convention spread across four verbs and counting.
///
/// # Why the error type is generic, and it is one word of generality
///
/// It took `pdfcer_core::edit::EditError` for the whole of its life, because
/// every verb that came through it — delete, the three moves, `add_markup`,
/// `add_dimension` — reports that type. The two text verbs do not:
/// `EditSession::edit_text` reports `text_edit::EditError` and
/// `EditSession::add_text` reports `text_edit::AddTextError`, and neither
/// converts into the first.
///
///
/// Kept as a re-export rather than updating forty call sites: the move is about
/// where the code *lives*, and rewriting every caller would have made a
/// mechanical relocation look like a change to what they do.
pub(super) use super::funnel::{vector_edit, vector_edit_on_page};

#[cfg(test)]
mod tests;
