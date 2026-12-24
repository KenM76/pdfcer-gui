//! # `actions` — the redaction verbs: marking, staging, applying now, and the
//! snapshot region's commands
//!
//! Each verb is one undoable command run through the application's edit
//! funnel, reached through [`Host`]; the application keeps only the routing
//! from its `Action` and a `const` [`Host`].

use pdfcer_core::edit::EditError;
use pdfcer_gui_base::opendoc::OpenDoc;
use pdfcer_gui_base::subactions::VectorAction;
use pdfcer_gui_funnel::Funnel;

pub mod redact;
pub mod redactimg;
pub mod redactsel;
pub mod region;

pub use redact::RedactAction;

/// What the application lends these verbs.
#[derive(Clone, Copy)]
pub struct Host {
    /// The funnel for a verb the engine refuses with an [`EditError`].
    pub edit: Funnel<EditError>,
    /// The funnel for a verb whose refusal is already worded.
    pub worded: Funnel<String>,
    /// The ordinary delete, for the region's Delete command.
    pub delete: fn(&mut OpenDoc, VectorAction),
}
