//! Drive helpers more than one check family uses. Each family's `checks`
//! module re-exports them, so a check reaches them as siblings.

/// The trait and context, beside the helpers that take them.
pub use crate::check::{Check, CheckContext};
/// Doc-only: how a check is written and what makes one admissible.
pub mod conventions;
/// The report type, spelled as a sibling of the trait it serves.
pub use crate::report::CheckReport;

/// Launching with Add text armed, and pressing a region in its own viewport.
pub mod addtextdrive;
/// The annots-align fixture's markups, selecting several, and hovering one.
pub mod annotsdrive;
/// The chunk painter's verdict and the names chunk checks wait on.
pub mod chunks;
/// The clipboard guard, the paste launch and where a pasted picture landed.
pub mod clipdrive;
pub mod comments_census;
/// Two windows sharing the clipboard, and the Edit tab's clipboard commands.
pub mod crosswindow;
pub mod dimdrive;
/// Launching with a command run on opening, by default Document properties.
pub mod docpropsdrive;
pub mod driving;
/// Dropping a file on the canvas and answering its question.
pub mod dropdrive;
/// The all-field-kinds fixture's fields, and selecting three of them.
pub mod fielddrive;
/// Fixtures more than one family drives.
pub mod fixtures;
/// The Forms panel: reaching it, its Tab-order section, and the demo form.
pub mod formspane;
/// Shift-click, marquee, save and saved-edge steps shared by the multi-select checks.
pub mod multiselect;
/// Answering the password prompt behind a scripted pointer.
pub mod passworddrive;
pub mod picking;
pub mod planted;
pub mod properties_pane;
pub mod reaching;
pub mod redact_menu;
pub mod region_press;
pub mod ribbonpress;
/// The annotations a saved file finally lists on its pages.
pub mod savedannots;
/// The File tab, its Save a copy command, and a tab click for any driver.
pub mod savedrive;
/// The zoom ladder and the closed-loop aim `scale_sweep` drives its battery
/// with. Separate from it under R2; its header carries the seam.
pub mod scale_aim;
/// Helpers shared by checks that press through the scripted pointer.
pub mod scripteddrive;
pub mod scriptedmarks;
pub mod shared;
/// A window on the blank-overhang fixture, with clicks on declared regions.
pub mod snaprig;
/// Sweep bands and the settled text selection.
pub mod textselect;
/// Launching with a tool armed behind a scripted pointer, and the text-edit verbs.
pub mod worddrive;
