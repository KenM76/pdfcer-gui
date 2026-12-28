//! # pdfcer-gui-prefs — the display preferences and the types they store
//!
//! [`prefs::Prefs`] is `preferences.txt`: the model, its defaults and its file
//! format. Every other module here is a type a preference stores or names.
//! Nothing here reads the document, the view or the window; base and the
//! feature crates above it do, by importing these paths.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-prefs/prefs/mod.md`.

#![forbid(unsafe_code)]

/// The shell's own preferences and their on-disk format.
pub mod prefs;

/// How big the program's own controls are drawn.
pub mod chromescale;
/// The export windows' option enums.
pub mod exportoptions;
/// A form field's appearance: border, fill and text look.
pub mod fieldlook;
/// The three fitting modes and the zoom each takes.
pub mod fit;
/// Where pdfcer looks for a font it has to embed.
pub mod fontsearch;
/// The kind of form field a placement authors.
pub mod formfieldkind;
/// Spelling a manifest chord into modifiers and a key.
pub mod keychord;
/// Which markup annotation the markup tool draws.
pub mod markupkind;
/// What an operator is shown when a page first appears.
pub mod openingfit;
/// The page-thumbnail render budget.
pub mod pagebudget;
/// Which of the four page-display arrangements is active.
pub mod pagedisplay;
/// Which chord means which paste.
pub mod pastechords;
/// How much memory the page cache may spend.
pub mod prefscache;
/// How far a redaction reaches beyond the drawn content.
pub mod redactreach;
/// Whether another program may drive this one.
pub mod remotecontrol;
/// How sharply a page is drawn, and how long zoom waits before drawing it.
pub mod renderquality;
/// How a ribbon or dock tab is labelled.
pub mod tabface;
/// Exporting detected tables as spreadsheet cells.
pub mod tableexport;
/// Which piece of View > Display an action is about.
pub mod viewchrome;
/// What the mouse wheel does when the document is not a scroll.
pub mod wheelpaging;
/// The operator's zoom ceiling: its default and range.
pub mod zoomlimit;
