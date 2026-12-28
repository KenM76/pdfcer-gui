//! # `zoomlimit` — the bounds of the maximum-zoom setting, as percentages

/// The shipped maximum zoom, as a percentage.
pub const DEFAULT_MAX_ZOOM_PERCENT: f32 = MAX_MAX_ZOOM_PERCENT;

/// The lowest a maximum-zoom setting may be. Below this the operator could
/// configure a document they cannot magnify at all.
pub const MIN_MAX_ZOOM_PERCENT: f32 = 10.0;

/// The highest a maximum-zoom setting may be — **a trillion percent**, the
/// figure the operator named.
pub const MAX_MAX_ZOOM_PERCENT: f32 = 1e12;
