//! # `actions` — the verbs that commit text to the page
//!
//! Replacing a run already on the page (with or without another face for the
//! characters it lacks), placing new text, rewriting a block or a recognised
//! block, and the Find bar's Replace. Each is one undoable command run through
//! the application's edit funnel, reached through [`Host`]; the application
//! keeps only the routing from its `Action` and a `const` [`Host`].
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/actions/textcommit.md`.

use pdfcer_core::edit::EditSession;
use pdfcer_core::text_edit::{AddTextError, BlockEditError, EditError};
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_funnel::Funnel;
use pdfcer_gui_objectverbs::actions::DrawLayer;

pub(crate) mod addtext;
mod blocktext;
mod reface;
mod replace;
mod textcommit;

pub use addtext::{Placed, commit as add_text};
pub use blocktext::{commit as block_text, commit_recognised as recognised_text};
pub use replace::apply as replace;
pub use textcommit::{Typed, commit_text_edit};

/// What the application lends these verbs.
///
/// The funnels run the edit (cancel the render worker, take the session, bump
/// the epoch, trace `{label}` or `{label}-refused`) and record a decline; the
/// rest are application pieces this crate cannot reach.
#[derive(Clone, Copy)]
pub struct Host {
    /// A text edit or Find bar rewrite whose refusal is already worded.
    pub worded: Funnel<String>,
    /// A run replacement, refused in the engine's terms.
    pub text: Funnel<EditError>,
    /// New page text.
    pub add: Funnel<AddTextError>,
    /// A block or recognised-block rewrite.
    pub block: Funnel<BlockEditError>,
    /// Classify and record why the engine refused `(page, run)`'s edit;
    /// `one_operator` is whether the edit reached a single show operator.
    pub edit_text_refused: fn(usize, usize, bool, &EditError),
    /// Whether `error` is the document's encryption refusing the edit, having
    /// recorded the session's cause when it is.
    pub encryption_refused: fn(&EditSession, &EditError) -> bool,
    /// The active draw layer for new text; `Err` when it is hidden and the
    /// add was declined (already traced and recorded).
    pub draw_layer: fn(&OpenDoc, &str) -> Result<Option<DrawLayer>, ()>,
}
