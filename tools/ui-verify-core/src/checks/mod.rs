//! Drive helpers more than one check family uses. Each module is re-exported
//! by `ui_verify::checks` at its old path, so a check reaches it as a sibling.

/// The trait and context, beside the helpers that take them.
pub use crate::check::{Check, CheckContext};
/// The report type, spelled as a sibling of the trait it serves.
pub use crate::report::CheckReport;

/// Launching with Add text armed, and pressing a region in its own viewport.
pub mod addtextdrive;
pub mod comments_census;
pub mod dimdrive;
pub mod driving;
/// Fixtures more than one family drives.
pub mod fixtures;
/// Shift-click, marquee, save and saved-edge steps shared by the multi-select checks.
pub mod multiselect;
pub mod picking;
pub mod planted;
pub mod properties_pane;
pub mod reaching;
pub mod redact_menu;
pub mod region_press;
pub mod ribbonpress;
/// The annotations a saved file finally lists on its pages.
pub mod savedannots;
/// The zoom ladder and the closed-loop aim `scale_sweep` drives its battery
/// with. Separate from it under R2; its header carries the seam.
pub mod scale_aim;
/// Helpers shared by checks that press through the scripted pointer.
pub mod scripteddrive;
pub mod scriptedmarks;
pub mod shared;
/// Launching with a tool armed behind a scripted pointer, and the text-edit verbs.
pub mod worddrive;
