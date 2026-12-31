//! The prepress windows (`prepress`), the Preflight panel (`preflight`), the
//! Output Preview's soft proof (`proof`) and the verbs the windows' Apply and
//! the panel's Fix run (`prepress::apply`, `preflightfix`) behind the
//! application's edit funnel. `pdfcer-gui` opens the windows and supplies the
//! funnel; `pdfcer-gui-panels` hosts the panel. See `DESIGNS.md`, Stage 4.

#![forbid(unsafe_code)]

pub(crate) use pdfcer_gui_base::diag;
pub(crate) use pdfcer_gui_filedialog as filedialog;

pub mod preflight;
pub mod preflightfix;
pub mod prepress;
pub mod proof;
/// This crate's wording.
pub mod text;
