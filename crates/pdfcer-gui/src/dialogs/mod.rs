//! # `dialogs` — the shell's stationary, screen-anchored surfaces
//!
//! ## What belongs here, and what does not
//!
//! A **dialog** is a single transaction with a start and an end: it is opened
//! deliberately, it holds one job's worth of answers, and closing it forgets
//! them. A **panel** is somewhere an operator dips in and out of while
//! working, and it keeps its state across documents. The distinction decides
//! where a surface lives, and getting it wrong is not cosmetic — a print
//! configuration that persisted across documents would let a range typed for
//! one file silently apply to another.
//!
//! Design and rationale: `docs/modules/pdfcer-gui/dialogs/mod.md`.

pub mod about;
/// Every graphics-card switch beside its status on this machine.
pub mod cardswitches;
/// The *What pressing it does* chooser, drawn into the form-field placement
/// dialog for a push button. Its own module because it is the only row group
/// there that carries a disclosure obligation.
pub use pdfcer_gui_base::buttonactionpicker as buttonaction;
/// Security ▸ Add archive time-stamp….
#[cfg(feature = "timestamp")]
pub mod archive;
/// The Embed-fonts confirmation - everything `embed_fonts` would do to the
/// document, computed by the verb's own planner and shown before any of it
/// happens.
pub mod compact;
/// The compact window's picture options.
pub mod compact_classes;
pub mod compact_compare;
pub mod compact_images;
/// The compact window's starting point and size target.
pub mod compact_profile;
/// The compact window's Brotli switch.
pub mod compact_streams;
pub mod compact_target;
/// The compact window's *Make compatible with* list.
pub mod compact_version;
/// The startup offer O173 asks for - *"Ask once with a don't show me again
/// check box option"*. Its header carries the three ways the question can be
/// answered and which two of them stop it coming back.
pub mod defaultapp;
/// The render report `tools.render_diagnostics` opens — what the renderer did
/// with the page currently on the canvas, with the room the status bar's one
/// elided line does not have.
pub mod diagnostics;
pub mod embed;
/// Security ▸ Add validation evidence….
#[cfg(feature = "signing")]
pub mod evidence;
/// The Insert-image window — a picture placed on the page as content, by a
/// rectangle in millimetres.
pub mod export_dxf;
/// The Export-image window — a picture of the page in a format that can
/// actually hold what is on it. `OPERATOR_REQUESTS.md` O120.
pub mod export_image;
/// File ▸ Recognise ▸ Manage OCR models….
pub mod ocr_models;
pub mod recompress;
/// A dynamic XFA form's computed pages, `view.form_preview`.
pub mod xfa_preview;
/// The WRITING half of what the three export windows remember --
/// `OPERATOR_REQUESTS.md` O196. Shared by all three because the argument
/// (the no-op guard, the swallowed failure, the position of the call, the
/// token-not-`{:?}` rule for the trace) is one decision made once; only the
/// projection differs, and that stays in each window beside the fields it
/// reads.
use pdfcer_gui_base::exportremembered as export_remembered;
/// File ▸ Export ▸ Tables…
pub mod export_tables;
/// The Export-text window. Its header carries the record of what the
/// return journey — a text file back into a PDF — demanded of the engine,
/// which is what that engine request was argued from. [`import_text`] is the
/// other half.
pub mod export_text;
pub mod export_word;
/// Pages ▸ Extract…: which pages, their labels, and whether they leave.
pub mod extract_pages;
/// A path's file name, for any dialog that names a file.
pub use pdfcer_gui_foundation::filename;
pub mod formfield;
/// The *Sign here* window: a signature drawn by hand, placed in a box.
pub mod handsign;
/// The recognised-text choice the Text and Word export windows share.
pub mod recognised;
/// Pages ▸ Split…: the rule, the file names, the folder and the preview.
pub mod split_pages;
/// **A dialog is an OS window** — the operator's report, and
/// `ui-conventions/dialogs.md` G1. One host, so the path of least resistance
/// and the right answer are the same call; its header carries what an OS
/// window actually buys, how it degrades on the web target, and the two rows
/// (G3 ownership, G5 focus trapping) that eframe 0.35 cannot express.
pub use pdfcer_gui_base::dialoghost as host;
/// File ▸ Straighten scans: which pages, and the run's report.
pub mod deskew;
/// A PDF dropped alone on an open document: open, insert or place it.
pub mod drop_pdf;
/// **A text file becomes pages** — the return journey. Its header records
/// what it needs from `pdfcer-core` that reading a PDF does not (the ability to
/// CREATE a page, not only to copy one) and why it is a CHOOSER where its
/// export sibling is a warning.
pub mod import_text;
/// Pages ▸ Insert blank pages… — size, count and position.
pub mod insert_blank;
pub mod insert_image;
/// Insert ▸ 3D model….
pub mod insert_model;
pub mod insert_pages;
/// The four "where do the pages land" radios both insert dialogs share.
pub(crate) mod insert_where;
pub mod launch;
pub mod link;
pub mod new_document;
pub mod ocr;
/// Recognise text's model list.
mod ocr_model;
/// Recognise text's word lists and read-by-layout choice.
mod ocr_reading;
/// How a window offers to step aside so the operator can point at the page —
/// `OPERATOR_REQUESTS.md` O66. The dialog half of `canvas::placing`.
/// The box that lets an encrypted document be opened. Its header records the
/// defect it closes: the shell detected `NeedsPassword` perfectly and had no way
/// to supply one, for as long as it has been able to detect it.
/// **How each dialog is built** — every `open_*` constructor. The seam is
/// argued in that module's own header: an opener decides *whether* a dialog may
/// exist and gathers what it needs, while this file owns *what dialogs exist*
/// and *how their answers reach the app*. Two different callers, two different
/// sets of invariants, one receiver.
pub mod open;
mod open_pages;
mod open_region;
/// The "which pages" group Recognise text and Remove OCR text share.
mod page_scope;
/// File ▸ Print's Fix hairlines, Flatten transparency, Convert colours, and
/// Convert to PDF/X.
pub mod prepress;
/// Security ▸ Remove metadata: the description entries, ticked to remove.
pub mod remove_metadata;
/// File ▸ Remove OCR text: which pages, and which recogniser's text.
pub mod remove_ocr;
/// Format ▸ Make pictures smaller.
pub mod shrink_images;
pub mod trust_sites;
pub mod weblink;
/// **The question that comes before pdfcer lets go of the file** —
/// `OPERATOR_REQUESTS.md` O122. Three shapes of one window: save-then-hand-over,
/// confirm-and-hand-over, and the refusal for a document that has never been
/// written anywhere.
///
/// Its header carries why there is no third *"open without saving"* button,
/// which is the one place it deliberately departs from [`unsaved`]'s shape.
pub use pdfcer_gui_base::acrobatprompt as open_in_acrobat;
pub mod bates;
pub mod bates_batch;
/// The question asked before a document with an open 3D viewer closes.
pub mod close_model;
pub mod labels;
#[cfg(feature = "3d")]
pub use pdfcer_gui_3d::model3d;
#[cfg(feature = "3d")]
pub mod model_trust;
/// **Changing the paper an open drawing sits on** — `pages.resize`. Its
/// header carries the design decision the window is built around: a
/// `/MediaBox` change crops, it does not shrink, so the window's real product
/// is a *measurement* of how far the drawing would run past the paper being
/// chosen — computed before the operator commits, from a facility the engine
/// itself names as a residual it does not have.
pub mod page_crop;
pub mod page_size;
pub use pdfcer_gui_printdialog::printmarks;
pub mod running;
/// The Save-as-stamp-collection window — this document's pages, named, in
/// the file Acrobat reads its custom stamps out of. `OPERATOR_REQUESTS.md`
/// O169.
pub mod stamp_collection;

pub mod netprint;
/// The census of everything drawn OUTSIDE a page boundary — the half of
/// "view and edit objects that are off the page" that no amount of looking at a
/// document could answer, because off-page content does not render.
pub mod offpage;
pub mod password;
pub mod placing;
pub use pdfcer_gui_printdialog::print;
/// **Encrypt… and Permissions…** — `OPERATOR_REQUESTS.md` O119. Its header
/// carries the three disclosures O119 named and where each is drawn, why the
/// form is two sections in a fixed order, and why the saving mechanism is
/// [`redact`]'s part for part rather than a second answer to a settled question.
pub mod protect;
/// The Apply-redactions transaction — the report, the two acknowledgements, and
/// the write. The **irreversible** half of the redaction feature; its
/// reversible twin is `crate::panels::redact`. See its header for why the
/// removal runs on open, why confirmation is three gates rather than one click,
/// and why the destination is asked for every time.
pub mod redact;
/// Redact outside the region: which pages, and the outside hatched meanwhile.
pub mod redact_outside;
/// The window that puts the operator's own digital signature on a document.
#[cfg(feature = "signing")]
pub mod sign;
/// The question Save has never asked about a **signed** document — the
/// warning that stands between a structural edit and a revision written over a
/// legal artifact.
pub mod signature;
/// The Remove-fonts confirmation - the destructive twin of `embed`, and the
/// disclosure surface its own scaffold entry named as the thing blocking it.
pub mod unembed;
/// The question `file.close` promised in its own tooltip and never asked —
/// the confirmation that stands between an operator's afternoon of markup and
/// `Status::Empty`.
pub mod unsaved;
/// Raising and draining the unsaved question. Its header carries the
/// three-answer shape that makes it a real seam, and what the middle answer
/// costs.
mod unsaved_host;

/// The Set-scale dialog — what a ce dimension's number *means*.
pub use pdfcer_gui_measure::scale_dialog as scale;
/// The words half of a text-bearing annotation — the second half of the
/// place-then-type gesture. Its header argues why it is a dialog.
pub mod textannot;

/// The Settings window — the thirteen questions the PDF standard declines to
/// answer, and the operator's answers to them.
pub use pdfcer_gui_base::shortcutsdialog as shortcuts;

pub mod settings;

use crate::app::state::{OpenDoc, Status};

/// **Whether a dialog that has just drawn must be dropped out of its slot.**
const fn retire(open: bool, answered: bool) -> bool {
    !open && !answered
}

/// Every dialog this build has, and whether each is open.
#[derive(Default)]
pub struct DialogsState {
    // --- document-scoped: closed when the document closes -----------------
    /// The print dialog, when one is open.
    print: Option<print::PrintDialog>,
    /// The Imposition window, when one is open.
    imposer: Option<print::ImposerDialog>,

    /// The Recognise-text dialog, when one is open.
    ///
    /// Document-scoped, and firmly so: a recognition is of one page of one
    /// file. It is the first dialog here that can hold **unsaved bytes**, and
    /// closing the document discards them — which is the right answer rather
    /// than a loss. Writing them afterwards would produce a file derived from a
    /// document the operator has already put away, and offering to do that is
    /// how a program ends up with two ideas about what "the document" means.
    ocr: Option<ocr::OcrDialog>,
    /// The Remove-OCR-text window. Document-scoped: it lists the layers the
    /// open document held when it opened.
    remove_ocr: Option<remove_ocr::RemoveOcrDialog>,
    /// The prepress windows, at most one per kind. Document-scoped.
    prepress: Vec<prepress::PrepressDialog>,
    /// The Make-pictures-smaller window. Document-scoped: it names the
    /// open document's pictures by object id.
    shrink_images: Option<shrink_images::ShrinkImagesDialog>,
    /// The Straighten-scans window. Document-scoped: its run belongs to the
    /// document it was opened on, and waits while another is on screen.
    deskew: Option<deskew::DeskewDialog>,
    /// The Remove-metadata window. Document-scoped: it lists the entries the
    /// open document held when it opened.
    remove_metadata: Option<remove_metadata::RemoveMetadataDialog>,

    /// The Render-diagnostics report, when one is open.
    ///
    /// Document-scoped: it describes *this page of this file*, and a window
    /// left up over a closed document would be reporting measurements of a
    /// raster that no longer exists. It holds no configuration, so closing it
    /// forgets nothing — but it must still close, for the same reason print
    /// does.
    diagnostics: Option<diagnostics::DiagnosticsDialog>,

    /// The Form-preview window, when one is open. Document-scoped.
    xfa_preview: Option<xfa_preview::XfaPreviewDialog>,

    /// The Set-scale dialog, when one is open.
    ///
    /// Document-scoped, and the first dialog here that **edits the document
    /// through the action funnel**. Print writes to a spooler and OCR produces
    /// a new file; this one recalibrates a dimension group in the open
    /// document, which is an undoable edit — see
    /// `crate::app::actions::Action::SetGroupScale`.
    ///
    /// It is not the only one any more: `dialogs::redact` edits through the
    /// funnel too, on its default destination of three.
    ///
    /// That is why [`Self::show`] takes an action queue at all: this module's
    /// header says a dialog that edits the document *"must use the funnel"*,
    /// and this is the first one that does.
    scale: Option<scale::ScaleDialog>,
    /// The sheet-size window, when one is open.
    ///
    /// **Document-scoped**, and pointedly not application-scoped like its
    /// sibling [`new_document`]: that window exists to produce a document and
    /// would be harmful to close, this one is *about* a document's sheets and
    /// has nothing true to say without them. It holds a snapshot of what those
    /// sheets are and what is drawn on them, so it must not outlive them.
    ///
    /// ⚠ **`page_size` and `scale` are different subjects and the names are
    /// close enough to be worth separating here.** `scale` recalibrates a ce
    /// dimension group — what a measurement *means*. This one changes the
    /// paper. Neither moves the drawing, and only one of them changes a
    /// printed number.
    page_size: Option<page_size::PageSizeDialog>,
    /// The open crop window, if any; it holds the operand sheets' size, so it
    /// closes with their document.
    page_crop: Option<page_crop::PageCropDialog>,
    /// The open Redact outside the region window; it holds a page index.
    redact_outside: Option<redact_outside::RedactOutsideDialog>,
    /// The open Bates window; it holds the operand pages, so it closes with
    /// their document.
    bates: Option<bates::BatesDialog>,
    /// The Bates form the last window left, kept across documents so a
    /// batch continues its numbering.
    bates_form: Option<bates::BatesForm>,
    /// The open Header & footer window; it holds the operand pages.
    running: Option<running::RunningDialog>,
    /// The line the last Header & footer window left.
    running_form: Option<running::RunningForm>,
    /// The open Printer's marks window; it holds the operand pages.
    printmarks: Option<printmarks::MarksDialog>,
    /// The marks the last Printer's marks window left.
    printmarks_form: Option<printmarks::MarksForm>,
    /// The open Send to network printer window; it holds the document's bytes.
    netprint: Option<netprint::NetPrintDialog>,
    /// The printer address the last such window left.
    netprint_form: Option<netprint::NetForm>,
    /// The Bates-number-files window. **Application-scoped**: it works on
    /// files, not the open document, and a run in progress must outlive one.
    bates_batch: Option<bates_batch::BatesBatchDialog>,
    /// The open Number pages window; it holds the document's label ranges,
    /// so it closes with the document.
    labels: Option<labels::LabelsDialog>,
    /// The open 3D model viewer; it shows one of the document's models, so it
    /// closes with the document.
    #[cfg(feature = "3d")]
    model3d: Option<model3d::ModelView>,
    /// What the 3D viewer's close question is about, while it is up.
    #[cfg(feature = "3d")]
    close_pending: Option<close_model::Closing>,
    /// The 3D prompt, raised while Play 3D content is off; it names the model
    /// it would show, so it closes with the document.
    #[cfg(feature = "3d")]
    model_trust: Option<model_trust::ModelTrustDialog>,
    /// The open text-annotation dialog, if a text box, sticky or stamp has
    /// just been placed.
    text_annot: Option<textannot::TextAnnotDialog>,
    /// The form-field placement dialog, if one is open.
    ///
    /// `None` is both "closed" and "nothing placed"; `Some` is both "open" and
    /// "here is the draft", which is the one-field idiom every dialog in this
    /// struct follows.
    form_field: Option<formfield::FormFieldDialog>,

    /// The Apply-redactions dialog, when one is open.
    ///
    /// Document-scoped, and more emphatically than any of its neighbours. It
    /// is the second dialog here that holds **unsaved bytes** and the first
    /// whose bytes are a *destructive* transformation of the open file, so
    /// closing the document discards them — which is the right answer rather
    /// than a loss, and for a sharper version of [`Self::ocr`]'s reason: a
    /// redaction is of *these marks* on *this document*, and writing prepared
    /// bytes after the operator has put the file away would produce a redacted
    /// copy of something nobody is looking at, derived from a mark census that
    /// no longer exists to be checked against.
    redact: Option<redact::RedactDialog>,

    /// The Encrypt / Permissions window, when one is open — O119.
    ///
    /// Document-scoped for [`Self::redact`]'s reason at its sharpest: it holds
    /// the document's protection **as it stood when the window opened**, and
    /// every control on it is seeded from that reading. ONE field for the two
    /// ribbon controls — see [`Self::open_protect`].
    protect: Option<protect::ProtectDialog>,
    /// The Sign window — `file.sign`. Holds the loaded signing identity for as
    /// long as it is open, which is why the private key never enters the action
    /// queue; see [`sign`]'s §3.
    #[cfg(feature = "signing")]
    sign: Option<sign::SignDialog>,

    // --- application-scoped: survives an empty canvas ---------------------
    /// **The stamp he placed most recently** -- O172's *"and it remembers
    /// the last one used"*.
    ///
    /// Application-scoped rather than document-scoped, and that is the point:
    /// stamping a drawing set means opening thirty files, and a memory reset by
    /// `File > Open` would be reset exactly when it is needed. It does not
    /// survive the program closing -- see [`crate::stamps::lastused`] for why
    /// that stopping point is deliberate.
    ///
    /// A NAME, not a stamp. The library is re-scanned every time the gallery
    /// opens and the memory is resolved against it, so a collection the
    /// operator has edited in Acrobat in between cannot make this point at the
    /// wrong artwork.
    last_stamp: Option<crate::stamps::lastused::LastStamp>,
    /// The default-PDF-program offer, when it is up - O173.
    ///
    /// **Application-scoped, and the only dialog here that opens itself.**
    /// Everything else in this struct is opened by a command the operator
    /// invoked; this one is a question pdfcer asks, once, on the launch
    /// after it decides the question is owed. It is above the no-document
    /// guard with About because it is not about a document at all - it is
    /// about the machine, and on a fresh install there is nothing open when
    /// it is asked.
    default_app: Option<defaultapp::DefaultAppDialog>,

    /// Whether the offer has already been considered this run.
    ///
    /// A separate flag from the dialog itself, and it is set whether or
    /// not the dialog opens. [`defaultapp::should_offer`] costs two `reg.exe`
    /// processes; without this it would run on **every frame**, which is
    /// sixty subprocess pairs a second for the life of the session. The
    /// preference alone would not do it, because the expensive half of the
    /// condition is the reading of Windows rather than the reading of a file.
    default_app_considered: bool,

    /// The About dialog, when one is open.
    ///
    /// Carries the attribution surface — see [`about`] and
    /// [`crate::text::about`] for why a shipped `LICENSE` file is not enough
    /// once a CC-BY-SA-4.0 asset is in the package.
    about: Option<about::AboutDialog>,

    /// The sized-New dialog, when one is open.
    ///
    /// **Application-scoped**, beside About and for the strongest version of
    /// its reason: an operator with nothing open is not somebody this window is
    /// *tolerated* for, they are the operator it exists for. Closing a document
    /// must therefore not close it — and, unlike About, this one would be
    /// actively harmful to close, because the document it is about to make is
    /// how the operator gets out of the empty state.
    new_document: Option<new_document::NewDocumentDialog>,

    /// The keyboard reference, when one is open.
    ///
    /// **Application-scoped**, beside [`Self::about`] and for its reason: a
    /// keyboard reference is meaningful with nothing open, and closing a
    /// document must not close it.
    shortcuts: Option<shortcuts::ShortcutsDialog>,

    /// The password prompt, when a document is waiting on one.
    ///
    /// **Application-scoped, not document-scoped**, and the distinction is
    /// the whole of why it works: the document it is about is **not open** —
    /// that is its premise — so a guard that closed it when nothing was open
    /// would close it exactly when it is needed. It sits beside About and the
    /// sized-New window for the same reason those two do.
    password: Option<password::PasswordDialog>,

    /// The insert dialog, when one is open.
    ///
    /// **Document-scoped**: it inserts into the open document, so closing that
    /// document closes it. It sits in this group rather than beside About for
    /// the reason the group exists — a dialog configuring an edit to a file
    /// that is no longer open is configuring nothing.
    insert_pages: Option<insert_pages::InsertPagesDialog>,

    /// The Insert-blank-pages dialog, when one is open. **Document-scoped**,
    /// and it holds a snapshot: the current page's size.
    insert_blank: Option<insert_blank::InsertBlankDialog>,

    /// The dropped-PDF question, when one is open. **Document-scoped**: two
    /// of its answers edit the open document.
    drop_pdf: Option<drop_pdf::DropPdfDialog>,
    /// The Security Warning a web link raised, when one is up.
    weblink: Option<weblink::WebLinkDialog>,
    /// Security ▸ Trust ▸ Web sites…. Preferences, so it outlives a document.
    trust_sites: Option<trust_sites::TrustSitesDialog>,
    /// The Launch File prompt a `/Launch` link raised, when one is up.
    launch: Option<launch::LaunchDialog>,

    /// The Import-text window, when one is open.
    ///
    /// **Document-scoped**, for [`Self::insert_pages`]' reason exactly: it
    /// makes pages *in the open document*, so a dialog configuring an import
    /// into a file that is no longer open is configuring nothing.
    ///
    /// It holds a **path**, not the file's bytes — unlike the Insert-image
    /// window beneath it, which holds what it imported. The window never reads
    /// the file (its header says why at length), so there is nothing to
    /// discard when the document closes and no reason for closing to feel
    /// lossy.
    import_text: Option<import_text::ImportTextDialog>,

    /// The Insert-image window, when one is open.
    ///
    /// **Document-scoped**: it places a picture on a page of the open file, and
    /// it holds the imported bytes — so closing the document discards them,
    /// which is the right answer rather than a loss, for [`Self::ocr`]'s reason
    /// applied to an operand instead of to a result.
    insert_image: Option<insert_image::InsertImageDialog>,
    /// The Insert 3D model window. Document-scoped.
    insert_model: Option<insert_model::InsertModelDialog>,

    /// The Add-link round trip. Document-scoped: it places a link on a page
    /// of the open file.
    pub link: link::LinkSlot,

    /// The Embed-fonts window, when one is open.
    ///
    /// **Document-scoped**: its whole content is a plan computed against the
    /// open document's font inventory, so it describes nothing once that
    /// document is gone.
    embed: Option<embed::EmbedDialog>,

    /// The compacted-copy confirmation, when one is open.
    ///
    /// **Document-scoped**: it holds a serialisation of the open document, which
    /// describes nothing once that document is gone — and holds it by value, so
    /// closing the document frees it.
    compact: Option<compact::CompactDialog>,
    /// The *Sign here* window. Document-scoped: it signs a box in the open
    /// document.
    hand_sign: Option<handsign::HandSignDialog>,
    /// The signatures last placed this run, drawn and typed, which the *Sign
    /// here* window starts from. Application-scoped: they are the operator's,
    /// not the document's.
    last_signature: handsign::LastSignature,
    /// The Add archive time-stamp window. Document-scoped: it describes the
    /// open document's signatures.
    #[cfg(feature = "timestamp")]
    archive: Option<archive::ArchiveDialog>,
    /// The Add validation evidence window. Document-scoped.
    #[cfg(feature = "signing")]
    evidence: Option<evidence::EvidenceDialog>,
    /// The Manage OCR models window. Application-scoped: it changes the
    /// models folder, not a document, so closing a document leaves it open
    /// and a running job finishes.
    ocr_models: Option<ocr_models::OcrModelsDialog>,
    /// The Graphics card switches window. Application-scoped: its switches
    /// are the program's, not a document's.
    card_switches: Option<cardswitches::CardSwitchesDialog>,

    /// The Remove-fonts window, when one is open.
    ///
    /// **Document-scoped**, for its sibling's reason: its content is a plan
    /// computed against the open document's font inventory.
    unembed: Option<unembed::UnembedDialog>,

    /// The off-the-sheet census window, when one is open.
    ///
    /// **Document-scoped**, and more sharply than its neighbours: it holds a
    /// part-finished walk of *this* document's pages. A window that survived its
    /// document would either resume scanning pages that are gone or, worse,
    /// present a completed census of one file over another file.
    offpage: Option<offpage::OffPageDialog>,

    /// The Save-as-stamp-collection window, when one is open.
    ///
    /// **Document-scoped**: every row in it is a page of the open file, and the
    /// names it shows were read out of that file's own name tree when it
    /// existed. A window that survived its document would offer to write a
    /// collection of pages nobody has open.
    stamp_collection: Option<stamp_collection::StampCollectionDialog>,

    /// The Export-DXF window, when one is open.
    ///
    /// **Document-scoped**: it exports a page of the open file, and its scale
    /// suggestion is computed from that document's own dimension groups.
    export_dxf: Option<export_dxf::ExportDxfDialog>,

    /// The Export-image window, when one is open.
    ///
    /// **Document-scoped**, for its neighbour's reason: every control in it is
    /// a statement about the open document's pages.
    export_image: Option<export_image::ExportImageDialog>,

    /// The Export-text window, when one is open.
    ///
    /// **Document-scoped**, for its neighbour's reason: every control in it is
    /// a statement about the open document's pages.
    export_text: Option<export_text::ExportTextDialog>,

    /// The Export-tables window, when one is open. Document-scoped.
    export_tables: Option<export_tables::ExportTablesDialog>,
    export_word: Option<export_word::ExportWordDialog>,
    extract_pages: Option<extract_pages::ExtractPagesDialog>,
    split_pages: Option<split_pages::SplitPagesDialog>,

    /// The unsaved-edits confirmation, when one is open.
    ///
    /// **Document-scoped in subject and deliberately NOT closed by
    /// [`Self::close_document_scoped`]**, which is the one exception in this
    /// struct and is worth stating where the field is.
    ///
    /// Every other document-scoped dialog describes a document that is still
    /// open, so dropping it when the document goes is right. This one describes
    /// a document that is *about to* go, and the act that closes it is the act
    /// this window authorised. Clearing it there would be harmless today and
    /// would be a trap the moment anything else called `close_document` — the
    /// window would vanish mid-question and the operator would be left having
    /// been asked nothing.
    ///
    /// It is cleared by its own answer instead, in `PdfcerApp`'s drain, which is
    /// the only place that can know the question was finished with.
    unsaved: Option<unsaved::UnsavedDialog>,

    /// The Open-in-Acrobat confirmation, when one is open — O122.
    ///
    /// **Document-scoped**, and it is the one classification here worth
    /// arguing. The window is about handing *this file* to Acrobat: its
    /// sentences name the file and count its unsaved edits, and both facts stop
    /// being true the moment the document closes. A window left up over a
    /// closed document would be offering to hand over something that is no
    /// longer open.
    ///
    /// ⚠ It is nonetheless **not** cleared by [`Self::close_document_scoped`],
    /// and that is deliberate rather than an omission: the act this window
    /// authorises *is* a close, so clearing it on close would destroy the
    /// answer at the exact moment the answer is being carried out. It is
    /// cleared by its own drain, like [`Self::unsaved`] and
    /// [`Self::signature`], which is the correct owner of a window whose
    /// outcome outlives the document it was asked about.
    open_in_acrobat: Option<open_in_acrobat::OpenInAcrobatDialog>,

    /// Set when the Open-in-Acrobat question was answered with Cancel.
    ///
    /// The twin of [`Self::unsaved_cancelled`] and it exists for the same
    /// reason: a Cancel parks no outcome, so a drain reports nothing, which is
    /// indistinguishable from "not answered yet". Without this the application
    /// would have no way to trace `acrobat-cancelled` — and a driven check
    /// cannot tell a cancelled question from an ignored one by looking at the
    /// screen, because both leave the document exactly where it was.
    open_in_acrobat_cancelled: bool,
    /// **The operator answered Cancel**, parked because the window is dropped
    /// on that answer and the answer must outlive it.
    ///
    /// `UnsavedDialog::answered` reports whether an OUTCOME is parked, and
    /// a Cancel parks none — it closes the window and nothing else. So the
    /// retire rule correctly drops the dialog on a Cancel, and without this the
    /// fact that the operator said *no* went with it.
    ///
    /// Invisible until O102's quit cycle needed it. Every previous caller
    /// treats a Cancel as *"nothing happened"* — true for a tab close, where the
    /// tab simply stays. The cycle has to STOP, and *"they cancelled"* and
    /// *"they have not answered yet"* are the two states it must tell apart or
    /// it re-asks forever. The driven check saw exactly that: two
    /// `unsaved-asked` lines and no `quit-cancelled`.
    unsaved_cancelled: bool,

    /// The signature warning that stands in front of an invalidating save,
    /// when one is open.
    ///
    /// **Document-scoped, and NOT closed by [`Self::close_document_scoped`]**
    /// — the second exception in this struct, and it is the same exception as
    /// [`Self::unsaved`]'s for a slightly different reason worth stating.
    ///
    /// That window survives the close because the close is the act it
    /// authorised. This one survives because the act it authorises — a write —
    /// is performed by `crate::app::lifecycle` in the drain *after* the
    /// dialogs draw, and any path that closed the document in between would
    /// take the question away from an operator who is mid-answer. There is no
    /// such path today; the field is written so there cannot be one later.
    ///
    /// Like `unsaved`, it is cleared by its own answer, in `PdfcerApp`'s drain,
    /// which is the only place that can know the question was finished with.
    signature: Option<signature::SignatureDialog>,
}

/// **Everything one frame of dialog drawing needs from the application**, in
/// one value.
pub struct Frame<'a> {
    /// The egui context this frame is being drawn into.
    pub ctx: &'a egui::Context,

    /// What the application currently has open.
    ///
    /// Document-scoped dialogs are closed wholesale when this is not
    /// [`Status::Open`] — see [`DialogsState::show`] for which dialogs are
    /// deliberately exempt from that and why.
    pub status: &'a Status,

    /// The frame's action queue, which dialogs **push** to rather than
    /// applying anything themselves.
    ///
    /// A dialog that mutated the document directly would be a second edit path
    /// with its own undo semantics. Pushing an [`crate::app::actions::Action`]
    /// keeps every change on the one route that the undo stack, the diagnostic
    /// trace and `ui-verify` all watch.
    pub actions: &'a mut Vec<crate::app::actions::Action>,

    /// The native window handle, for the dialogs that must parent an OS-level
    /// window to it — the printer's own Properties sheet, chiefly.
    pub window: Option<isize>,

    /// The active keymap, so a dialog can show the chord that reaches it.
    ///
    /// `None` before the shell manifest has loaded, which is a real state
    /// rather than an error: the dialog shows its label without a chord.
    pub keymap: Option<&'a egui_shell::manifest::Keymap>,

    /// The command registry, which is how a dialog learns that a capability
    /// exists at all (**rule R8**) rather than by asking about a feature flag.
    pub registry: &'a egui_shell::CommandRegistry,

    /// The preferences file, mutable.
    ///
    /// Here for **O166**: the Print window persists the operator's last-used
    /// print settings the moment they press Print.
    ///
    /// **Five dialogs write to it**: Print (O166), the default-app offer (O173,
    /// which clears `ask_default_app` when the window settles), and the three
    /// export windows (O196 — *"the export windows forget everything"*).
    /// Everything else here reads the application's state and answers through
    /// [`Self::actions`].
    ///
    /// ⚠ **That count is an observation, not a rule, and it decays silently.**
    /// A prose claim about **how many callers a mutable reference has** is
    /// invisible to the compiler, to clippy and to every test in the crate, so
    /// it stops being true the moment the next caller appears and nothing goes
    /// red. Grep before relying on it.
    ///
    /// ⇒ The rule that IS enforceable, and the one to hold a new writer to: a
    /// dialog writes a preference **at the moment the operator commits** —
    /// presses Print, presses Export, answers the offer — never when its window
    /// closes. That can be checked by reading a call site.
    pub prefs: &'a mut crate::app::prefs::Prefs,

    /// **The redaction panel's chosen mark appearance**, for the
    /// off-the-sheet census window among others.
    ///
    /// Passed in rather than defaulted, and this is the same ruling
    /// `app::dispatch` makes for `edit.redact_selection`: there are **four**
    /// routes that author a `/Redact` mark — a search, a whole page, the canvas
    /// selection, and everything outside the sheet — and an operator who set the
    /// fill to grey in the panel must not get a black mark from any of them.
    /// One look, however the mark was asked for.
    ///
    /// Resolved at the call site each frame rather than snapshotted when a
    /// window opens, so the appearance that travels is the one the operator had
    /// **when they pressed the button** — `actions::RedactAction::BySearch`'s
    /// rule, and the reason it is a rule is that the mark's colour is baked into
    /// the annotation at creation and no verb modifies one afterwards.
    pub redact_appearance: pdfcer_core::annot_author::RedactAppearance,
}

impl DialogsState {
    /// **Has a window asked to step aside?** — `OPERATOR_REQUESTS.md` O66.
    pub fn take_place_request(
        &mut self,
        page: usize,
    ) -> Option<(crate::canvas::placing::PlaceKind, usize)> {
        if self.link.take_request() {
            return Some((crate::canvas::placing::PlaceKind::Link, page));
        }
        let d = self.insert_image.as_mut()?;
        d.take_place_request()
            .then_some((crate::canvas::placing::PlaceKind::Image, page))
    }

    /// **Hand a placed rectangle back to the window that asked for it.**
    pub fn deliver_placement(
        &mut self,
        kind: crate::canvas::placing::PlaceKind,
        rect: pdfcer_core::page_tree::Rect,
        page: usize,
    ) {
        match kind {
            crate::canvas::placing::PlaceKind::Image => {
                if let Some(d) = self.insert_image.as_mut() {
                    d.place(rect);
                }
            }
            crate::canvas::placing::PlaceKind::Link => self.link.deliver(page, rect),
        }
    }

    /// **Is the window that asked for this placement still here?**
    #[must_use]
    pub fn has_requester(&self, kind: crate::canvas::placing::PlaceKind) -> bool {
        match kind {
            crate::canvas::placing::PlaceKind::Image => self.insert_image.is_some(),
            crate::canvas::placing::PlaceKind::Link => self.link.waiting(),
        }
    }

    /// Whether the open Set-scale dialog is asking to start the two-point pick.
    ///
    /// Read-and-clear, so the caller cannot re-arm on every frame by forgetting
    /// to reset it.
    pub fn take_scale_calibrate_request(&mut self) -> bool {
        self.scale
            .as_mut()
            .is_some_and(scale::ScaleDialog::take_calibrate_request)
    }

    /// Draw every open dialog, and close the ones that asked to close.
    pub fn show(&mut self, cx: Frame<'_>) {
        let Frame {
            ctx,
            status,
            actions,
            window,
            keymap,
            registry,
            prefs,
            redact_appearance,
        } = cx;
        // Application-scoped first, so that an empty canvas cannot skip it.
        // Ordering is the whole guard here: putting this after the early
        // return below is a one-line edit that would silently restore the old
        // behaviour, which is why it is above it rather than beside it.
        if self.about.as_mut().map(|d| d.show(ctx)) == Some(false) {
            self.about = None;
        }
        // O173's *"ask once"*, and the ONE place in this function that
        // opens a dialog nobody asked for. Above the no-document guard with
        // About, and for a stronger reason than any of its neighbours: the
        // launch this fires on is usually a launch with nothing open, because
        // the operator has just installed pdfcer and started it from the Start
        // menu rather than by double-clicking a drawing - which is precisely
        // the thing they cannot yet do.
        //
        // `considered` is set BEFORE the condition is evaluated, not after,
        // so a `should_offer` that returns false still costs its two
        // subprocesses exactly once. See the field's own note.
        if !self.default_app_considered {
            self.default_app_considered = true;
            if defaultapp::should_offer(prefs) {
                self.default_app = Some(defaultapp::DefaultAppDialog::new());
            }
        }
        if self.default_app.as_mut().map(|d| d.show(ctx, prefs)) == Some(false) {
            self.default_app = None;
        }
        // Beside About, above the guard, and for a sharper version of the same
        // reason: this window's whole purpose is to produce a document, so a
        // guard that closed it when none was open would close it exactly when
        // it was needed.
        if self.new_document.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.new_document = None;
        }
        if self.bates_batch.as_mut().map(|d| d.show(ctx)) == Some(false) {
            self.bates_form = self.bates_batch.take().map(|d| d.remembered());
        }
        // Beside them, and ABOVE the no-document guard, for the sharpest
        // version of the same reason in this function: the document this window
        // is about is **not open**. That is its entire premise. A guard that
        // required an open document would close the password prompt in exactly
        // the state it exists for.
        if self.password.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.password = None;
        }
        // Application-scoped, above the no-document guard with About and the
        // sized-New window. A keyboard reference an operator opened before
        // loading anything must not vanish because nothing is loaded.
        if self
            .shortcuts
            .as_mut()
            .map(|d| d.show(ctx, keymap, registry))
            == Some(false)
        {
            self.shortcuts = None;
        }

        // Application-scoped: it writes beside the program, not into a
        // document, and is wanted before the first document is opened.
        if self.ocr_models.as_mut().map(|d| d.show(ctx, prefs)) == Some(false) {
            self.ocr_models = None;
        }
        #[cfg(feature = "3d")]
        let viewer = self.model3d.as_mut();
        #[cfg(not(feature = "3d"))]
        let viewer = None;
        if let Some(d) = self.card_switches.as_mut()
            && !d.show(ctx, prefs, viewer, actions)
        {
            self.card_switches = None;
        }
        // A batch print previews its own first file, so it is shown whether
        // or not a document is open, and closing one does not drop it.
        if let Some(first) = self
            .print
            .as_ref()
            .and_then(print::PrintDialog::batch_first)
            && self
                .print
                .as_mut()
                .map(|d| d.show(ctx, &first, window, prefs))
                == Some(false)
        {
            self.print = None;
        }
        let Status::Open(doc) = status else {
            self.close_document_scoped();
            return;
        };
        let doc: &OpenDoc = doc;
        // `&mut Prefs`: the Print window remembers its settings on Print.
        if self.print.as_ref().is_some_and(|d| !d.is_batch())
            && self.print.as_mut().map(|d| d.show(ctx, doc, window, prefs)) == Some(false)
        {
            self.print = None;
        }
        if self.imposer.as_mut().map(|d| d.show(ctx, doc)) == Some(false) {
            self.imposer = None;
        }
        if self.ocr.as_mut().map(|d| d.show(ctx, doc, actions, prefs)) == Some(false) {
            self.ocr = None;
        }
        if self.diagnostics.as_mut().map(|d| d.show(ctx, doc)) == Some(false) {
            self.diagnostics = None;
        }
        if self.xfa_preview.as_mut().map(|d| d.show(ctx, doc, actions)) == Some(false) {
            self.xfa_preview = None;
        }
        // `actions`: the apply dialog's default destination edits the OPEN
        // document, so it pushes through the funnel — §5.
        if self.redact.as_mut().map(|d| d.show(ctx, doc, actions)) == Some(false) {
            self.redact = None;
        }
        if self.protect.as_mut().map(|d| d.show(ctx, doc)) == Some(false) {
            self.protect = None;
        }
        // `actions` because signing needs `&mut EditSession` and a dialog
        // body is handed `&OpenDoc` — `crate::dialogs::sign`'s §2.
        #[cfg(feature = "signing")]
        if self.sign.as_mut().map(|d| d.show(ctx, doc, actions, prefs)) == Some(false) {
            self.sign = None;
        }
        if self.import_text.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.import_text = None;
        }
        if self.insert_pages.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.insert_pages = None;
        }
        if self.insert_blank.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.insert_blank = None;
        }
        if self.drop_pdf.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.drop_pdf = None;
        }
        if self.weblink.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.weblink = None;
        }
        if self.trust_sites.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.trust_sites = None;
        }
        if self.launch.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.launch = None;
        }
        if self.insert_image.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.insert_image = None;
        }
        if self.insert_model.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.insert_model = None;
        }
        self.link.show(ctx, actions);
        // `prefs` on all three export windows — O196, *"the export windows
        // forget everything. every time I export a dxf I have to set it up
        // again."* Each writes its own group at its own Export press; the
        // guard against rewriting the file when nothing changed, and the
        // argument for pressing rather than closing, are in
        // `dialogs::export_remembered`.
        if self
            .export_dxf
            .as_mut()
            .map(|d| d.show(ctx, actions, prefs))
            == Some(false)
        {
            self.export_dxf = None;
        }
        if self.stamp_collection.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.stamp_collection = None;
        }
        if self
            .export_image
            .as_mut()
            .map(|d| d.show(ctx, actions, prefs))
            == Some(false)
        {
            self.export_image = None;
        }
        if self
            .export_text
            .as_mut()
            .map(|d| d.show(ctx, actions, prefs))
            == Some(false)
        {
            self.export_text = None;
        }
        if self
            .export_tables
            .as_mut()
            .map(|d| d.show(ctx, actions, prefs))
            == Some(false)
        {
            self.export_tables = None;
        }
        if self.export_word.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.export_word = None;
        }
        if self.extract_pages.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.extract_pages = None;
        }
        if self
            .split_pages
            .as_mut()
            .map(|d| d.show(ctx, actions, status))
            == Some(false)
        {
            self.split_pages = None;
        }
        if self.embed.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.embed = None;
        }
        if self.compact.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.compact = None;
        }
        if self.remove_ocr.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.remove_ocr = None;
        }
        self.prepress.retain_mut(|d| d.show(ctx, status, actions));
        if self
            .shrink_images
            .as_mut()
            .map(|d| d.show(ctx, doc.serial, actions))
            == Some(false)
        {
            self.shrink_images = None;
        }
        if self
            .deskew
            .as_mut()
            .map(|d| d.show(ctx, doc.serial, actions, prefs))
            == Some(false)
        {
            self.deskew = None;
        }
        if self.remove_metadata.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.remove_metadata = None;
        }
        // `registry`: the digital-ID link is drawn only when the certificate
        // route is registered (R8).
        if let Some(dialog) = self.hand_sign.as_mut() {
            let (open, placed) = dialog.show(ctx, actions, registry.get("file.sign").is_some());
            if let Some(placed) = placed {
                self.last_signature.record(placed);
            }
            if !open {
                self.hand_sign = None;
            }
        }
        #[cfg(feature = "timestamp")]
        if self.archive.as_mut().map(|d| d.show(ctx, actions, prefs)) == Some(false) {
            self.archive = None;
        }
        #[cfg(feature = "signing")]
        if self.evidence.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.evidence = None;
        }
        if self.unembed.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.unembed = None;
        }
        // Takes `doc` AND an appearance, unlike every other window here. The
        // `doc` is what it scans, one page per frame (see its header); the
        // appearance is the redaction panel's own chosen look, passed in rather
        // than defaulted so that a mark authored from this window cannot be a
        // different colour from one authored from the panel beside it. Four
        // marking routes, one look — `app::dispatch`'s rule for
        // `edit.redact_selection`, applied to the fourth.
        if self
            .offpage
            .as_mut()
            .map(|d| d.show(ctx, doc, actions, redact_appearance.clone()))
            == Some(false)
        {
            self.offpage = None;
        }
        self.show_region(ctx, doc, actions, &redact_appearance);
        // Managing dimension groups is a DOCK PANEL and not a window
        // (`crate::panels::Panel::DimensionGroups`), because a window taller
        // than the screen can push its own title bar off the desktop, leaving
        // the operator no way to close it.
        //
        // The hand-over into this dialog survives that placement: a panel body
        // cannot reach `DialogsState` at all, so the panel's *Set scale…*
        // button parks a `GroupId` on `crate::panels::PanelsState` and
        // `crate::app::PdfcerApp::docks` drains it into [`Self::open_scale`]
        // the moment the dock releases its borrows. One-shot, same guards, one
        // layer out.
        // Takes the action queue, unlike its four neighbours. See the field.
        //
        // **And it takes `doc`.** The tempting reading is that the scale it
        // sets belongs to a group, which is document-scoped but not
        // page-scoped, so the entry fields need nothing from the open document
        // — and the operator reported both counter-examples to that: without
        // the document the window can neither show the scale already set (O192)
        // nor name the group it is aimed at (O193). A group is a thing you
        // *read* as well as a thing you *write*, and a window that only writes
        // is a window that overwrites.
        if let Some(d) = self.scale.as_mut()
            && !d.show(ctx, crate::canvas::measure::scale_armed(ctx), doc, actions)
        {
            self.scale = None;
        }
        // Beside `scale`, below the no-document guard, and taking no `doc` —
        // for `scale`'s own reason. Everything this window says about the
        // document was read when it opened (`PageSizeDialog::open`), so its
        // controls need nothing from the open document per frame. What it DOES
        // need from the document is the guard above: a snapshot of sheets that
        // are no longer open would draw a measurement of a document nobody can
        // see.
        if self.page_size.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.page_size = None;
        }
        if self.page_crop.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.page_crop = None;
        }
        if self.bates.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.bates_form = self.bates.take().map(|d| d.remembered());
        }
        if self.running.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.running_form = self.running.take().map(|d| d.remembered());
        }
        if self.printmarks.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.printmarks_form = self.printmarks.take().map(|d| d.remembered());
        }
        if self.netprint.as_mut().map(|d| d.show(ctx)) == Some(false) {
            self.netprint_form = self.netprint.take().map(|d| d.remembered());
        }
        if self.labels.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.labels = None;
        }
        #[cfg(feature = "3d")]
        if let (Some(view), Status::Open(doc)) = (self.model3d.as_mut(), status) {
            view.sync_saved(doc);
        }
        #[cfg(feature = "3d")]
        model3d::set_drafting(ctx, crate::canvas::textedit::read(ctx).is_some());
        #[cfg(feature = "3d")]
        if self.model3d.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.model3d = None;
        }
        #[cfg(feature = "3d")]
        if self.model_trust.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.model_trust = None;
        }
        if self.form_field.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            self.form_field = None;
        }
        if self.text_annot.as_mut().map(|d| d.show(ctx, actions)) == Some(false) {
            // Read on the frame the window closes and only then -- see
            // `TextAnnotDialog::remembered`. A Cancel answers `None`, so
            // dismissing the window cannot set the memory to a stamp he
            // declined to place.
            if let Some(last) = self
                .text_annot
                .as_mut()
                .and_then(textannot::TextAnnotDialog::remembered)
            {
                self.last_stamp = Some(last);
            }
            self.text_annot = None;
        }
        // LAST, and the position is load-bearing in a way none of its
        // neighbours' are.
        //
        // This window's answer destroys or replaces the open document. Drawing
        // it before its siblings would let a frame exist in which the operator
        // has pressed *Close without saving*, `PdfcerApp` has not drained the
        // answer yet, and every dialog above is still drawing over a document
        // that is about to stop existing. Nothing would crash — the drain
        // happens between frames — but the ordering that makes that true should
        // be a statement rather than an accident, because the accident is one
        // reorder away and its failure mode is a surface describing a document
        // nobody has any more.
        //
        // [`retire`] rather than `== Some(false)`, and the difference is a
        // defect: this window PARKS its answer for `resume_after_unsaved` and
        // pressing a button is what makes `show` say `false`. Dropping it on
        // that `false` threw the answer away with it.
        if self
            .unsaved
            .as_mut()
            .is_some_and(|d| retire(d.show(ctx), d.answered()))
        {
            // **Park the cancellation before the window goes.** A Cancel
            // parks no outcome, so `retire` correctly drops the dialog and the
            // fact that the operator said *no* would go with it. The field's own
            // doc comment carries why that was invisible until O102's quit cycle
            // needed it, and what the driven check saw.
            if self
                .unsaved
                .as_ref()
                .is_some_and(unsaved::UnsavedDialog::was_cancelled)
            {
                self.unsaved_cancelled = true;
            }
            self.unsaved = None;
        }
        // O122 — beside the unsaved question rather than among the
        // document-scoped windows above, because it belongs to the same
        // family: it PARKS an answer that the application acts on, and the act
        // is a close. `retire` rather than `== Some(false)`, for the reason its
        // two neighbours record with receipts — pressing a button is what makes
        // `show` say `false`, and dropping the dialog on that `false` throws
        // the answer away with it.
        if self
            .open_in_acrobat
            .as_mut()
            .is_some_and(|d| retire(d.show(ctx), d.answered()))
        {
            if self
                .open_in_acrobat
                .as_ref()
                .is_some_and(open_in_acrobat::OpenInAcrobatDialog::was_cancelled)
            {
                self.open_in_acrobat_cancelled = true;
            }
            self.open_in_acrobat = None;
        }
        // LAST of all, one place beyond the unsaved question, and the
        // position is argued the same way its neighbour's is.
        //
        // This window's answer WRITES — over the operator's own file, on the
        // in-place route. Drawing it before its siblings would let a frame
        // exist in which the operator has pressed *Save anyway*, `PdfcerApp`
        // has not drained the answer yet, and every dialog above is still
        // drawing over a document whose bytes are about to be replaced on
        // disk. Nothing would crash — the drain happens between frames — but
        // the ordering that makes that true should be a statement rather than
        // an accident.
        //
        // After `unsaved` rather than before it because the two can only ever
        // be raised on separate gestures (see `dialogs::signature`'s §7), and
        // if a future change ever makes both live at once the destructive-est
        // question should be the one on top.
        //
        // [`retire`] rather than `== Some(false)`, for its neighbour's
        // reason: `== Some(false)` destroys the dialog the answer is sitting
        // in, so *Save anyway* closes the window and `signature-confirmed`
        // never appears. `an_invalidating_save_is_warned_about` is the check
        // that drives it.
        if self
            .signature
            .as_mut()
            .is_some_and(|d| retire(d.show(ctx), d.answered()))
        {
            self.signature = None;
        }
    }

    /// **Take the operator's answer to the signature warning**, if they have
    /// given one.
    pub fn take_signature_answer(&mut self) -> Option<signature::PendingSave> {
        let answer = self.signature.as_mut()?.take_confirmation()?;
        self.signature = None;
        Some(answer)
    }

    /// **Ask before `pending` if this save would invalidate a signature.**
    pub fn ask_signature(&mut self, status: &Status, pending: signature::PendingSave) -> bool {
        if self.signature.is_some() {
            // Already asking. Swallow the second request rather than stacking
            // it — the operator is looking at a question and has not answered
            // it, and the honest reading of a second press is impatience.
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                "signature-ask-ignored reason=already-asking".to_owned()
            });
            return true;
        }
        let Some(dialog) = signature::ask_for(status, pending) else {
            return false;
        };
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            //
            // The pending save is IN the line. A reader of a trace from a
            // machine they cannot see needs to know which write was held: an
            // in-place save held at this question is the operator's own file
            // still carrying its previous bytes, and a copy held here is
            // simply a file that never appeared.
            format!("signature-asked pending={pending:?}")
        });
        self.signature = Some(dialog);
        true
    }

    /// Take the operator's answer to the unsaved-edits question, if they have
    /// given one.
    pub fn take_unsaved_answer(&mut self) -> Option<(unsaved::PendingIntent, unsaved::Outcome)> {
        let answer = self.unsaved.as_mut()?.take_outcome()?;
        self.unsaved = None;
        Some(answer)
    }

    /// **Ask before handing the open document to Acrobat** — O122.
    pub fn ask_open_in_acrobat(
        &mut self,
        prompt: crate::acrobat::Prompt,
        viewer: crate::acrobat::Viewer,
        edits: u64,
        file: String,
    ) -> bool {
        if self.open_in_acrobat.is_some() {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                "acrobat-ask-ignored reason=already-asking".to_owned()
            });
            return true;
        }
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            //
            // The prompt shape is IN the line. A reader of a trace from a
            // machine they cannot see needs to know which of the three
            // questions was asked: `SaveFirst` means the operator had unsaved
            // work at that moment, and `NoFileOnDisk` means nothing was ever
            // going to happen.
            format!(
                "acrobat-asked prompt={prompt:?} edits={edits} source={:?} path={:?}",
                viewer.source, viewer.path
            )
        });
        self.open_in_acrobat = Some(open_in_acrobat::OpenInAcrobatDialog::new(
            prompt, viewer, edits, file,
        ));
        true
    }

    /// Take the operator's answer to the Open-in-Acrobat question.
    pub fn take_open_in_acrobat_answer(
        &mut self,
    ) -> Option<(open_in_acrobat::Outcome, crate::acrobat::Viewer)> {
        let answer = self.open_in_acrobat.as_mut()?.take_outcome()?;
        self.open_in_acrobat = None;
        Some(answer)
    }

    /// **Was the Open-in-Acrobat question cancelled?** Drains the flag.
    pub fn take_open_in_acrobat_cancelled(&mut self) -> bool {
        std::mem::take(&mut self.open_in_acrobat_cancelled)
    }

    /// Drop the state of every dialog that is about the open document.
    fn close_document_scoped(&mut self) {
        // The Sign window is document-scoped, and closing it also DROPS
        // THE LOADED PRIVATE KEY, which is the strongest reason it belongs on
        // this list rather than merely a consistent one. `crate::sign::Identity`
        // holds the key material for as long as the window is open; a window
        // that survived its document would hold somebody's key for the rest of
        // the session with nothing on screen to say so.
        #[cfg(feature = "signing")]
        {
            self.sign = None;
        }
        // DROPPED, NOT DISMISSED — and that is a decision about
        // `OPERATOR_REQUESTS.md` **O185**, not an oversight.
        //
        // The print window gained three exits at O185, two of which WRITE: the
        // *Keep and close* button saves the settings and Cancel puts back the
        // ones the window opened with. Neither runs here. Dropping the window
        // runs no exit at all, so the preferences file is left exactly as it
        // was found.
        //
        // Why that is right: the document's close is not a sentence about the
        // printer. The operator did not press anything in this window; they
        // pressed something several rooms away, and inventing an answer on
        // their behalf would put a setting on disk nobody chose — or take one
        // away.
        //
        // ⚠ It is NOT identical to Cancel, and the difference is on one
        // reachable path. A Print press writes BEFORE it spools, deliberately,
        // so a press the driver refused leaves the preferences holding what
        // that press wrote. Cancel would put those back; closing the document
        // leaves them. Making the two agree would mean threading
        // `crate::app::prefs::Prefs` into this function — which exists
        // precisely so that dropping a document-scoped window needs no
        // arguments — for one path that ends with the operator's own settings
        // saved rather than lost. If that ever stops being acceptable, the fix
        // is a `restore` call here and a `&mut Prefs` parameter, not a special
        // case somewhere else. A batch print is not this document's.
        if !self
            .print
            .as_ref()
            .is_some_and(print::PrintDialog::is_batch)
        {
            self.print = None;
        }
        self.imposer = None;
        self.ocr = None;
        self.diagnostics = None;
        self.xfa_preview = None;
        self.redact = None;
        self.protect = None;
        self.scale = None;
        // On this list because it holds a SNAPSHOT — the picked sheets' sizes
        // and the drawing's extent, read when it opened. A window that survived
        // its document would keep describing sheets nobody has open, and every
        // number in it would still look authoritative.
        self.page_size = None;
        self.page_crop = None;
        if let Some(d) = self.bates.take() {
            self.bates_form = Some(d.remembered());
        }
        if let Some(d) = self.running.take() {
            self.running_form = Some(d.remembered());
        }
        if let Some(d) = self.printmarks.take() {
            self.printmarks_form = Some(d.remembered());
        }
        if let Some(d) = self.netprint.take() {
            self.netprint_form = Some(d.remembered());
        }
        self.labels = None;
        #[cfg(feature = "3d")]
        {
            self.model3d = None;
            self.model_trust = None;
        }
        self.insert_image = None;
        self.insert_model = None;
        self.insert_pages = None;
        self.insert_blank = None;
        self.import_text = None;
        self.link.reset();
        self.drop_pdf = None;
        self.weblink = None;
        self.launch = None;
        self.export_dxf = None;
        // On this list because it holds a SNAPSHOT: the page count it built
        // its rows from, and the names it read out of the file's name tree.
        // A window that outlived its document would show one document's names
        // over another document's pages.
        self.stamp_collection = None;
        self.export_image = None;
        self.export_text = None;
        self.export_tables = None;
        self.export_word = None;
        self.extract_pages = None;
        self.split_pages = None;
        self.embed = None;
        self.unembed = None;
        // On this list for `stamp_collection`'s reason in its strongest form:
        // see the field. A part-finished scan of a closed document is not a
        // window that merely goes stale — it is one that keeps working.
        self.offpage = None;
        self.redact_outside = None;
        self.compact = None;
        self.remove_ocr = None;
        self.prepress.clear();
        self.shrink_images = None;
        self.deskew = None;
        self.remove_metadata = None;
        self.hand_sign = None;
        #[cfg(feature = "timestamp")]
        {
            self.archive = None;
        }
        #[cfg(feature = "signing")]
        {
            self.evidence = None;
        }
    }

    /// **Ask for the password of `path`**, unless we are already asking for it.
    pub fn ask_for_password(&mut self, path: &std::path::Path) {
        if self.password.as_ref().is_some_and(|d| d.path() == path) {
            return;
        }
        crate::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!("password-prompt path={path:?}")
        });
        self.password = Some(password::PasswordDialog::new(path.to_path_buf()));
    }

    /// **Tell the prompt its last attempt failed**, and keep it open.
    pub fn reject_password(&mut self, why: password::Rejection) -> bool {
        let Some(d) = self.password.as_mut() else {
            return false;
        };
        d.reject(why);
        true
    }

    /// **Close the prompt**, because the document opened.
    pub fn password_accepted(&mut self) {
        if self.password.is_some() {
            crate::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed in the UI
                "password-accepted".to_owned()
            });
            self.password = None;
        }
    }
}

// The dialog owner's assertions; see that module's header for why the tests
// are the seam and the code is not.
#[cfg(test)]
mod tests;
