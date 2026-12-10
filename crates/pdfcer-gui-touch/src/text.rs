//! Every string the user can see.

/// The setting's name.
pub const TITLE: &str = "How far a flick glides";

/// Why it is a setting.
pub const SILENCE: &str = "When you flick the pages with a finger they keep moving and \
                           slow to a stop. How long that should take is a matter of taste.";

/// What changing it costs.
pub const RADIUS: &str = "Affects finger scrolling only. Does not change the file.";

/// The slider's label.
pub(crate) const SLIDER: &str = "Glide";

/// The slider's unit.
pub(crate) const SUFFIX: &str = "%";

/// How to choose one.
pub(crate) const NOTE: &str = "100% is the standard Android feel. Higher glides further and \
                               slows more gently; lower stops sooner.";
