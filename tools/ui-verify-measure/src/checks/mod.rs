//! The measure checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod centre_line;
pub mod centre_line_anchor;
pub mod centre_line_ends;
pub mod centre_mark;
pub mod centre_mark_after;
pub mod circle_anchor;
pub mod circle_shown;
/// A ce dimension drag previews the dimension the release writes.
pub mod dimension_circular_label_drag;
pub mod dimension_colour_cmyk;
/// **A shape the operator drew can gain and lose a corner** — his own
/// report. ⬜ WRITTEN AND NOT DRIVEN; see the module header.
pub mod dimension_corner_count;
/// A circular ce dimension switches radius ↔ diameter from its right-click menu.
pub mod dimension_display_menu;
pub mod dimension_extension_grip;
/// The Manage-dimension-groups window: it opens, it creates a group, and the
/// group comes back joinable.
pub mod dimension_groups;
pub mod dimension_label_drag;
pub mod dimension_like;
pub mod dimension_override_box;
/// A linear ce dimension's text slides along its line; the line stays.
pub mod dimension_text_drag;
pub mod dimension_text_select;
pub mod dimension_tool_options;
pub mod extract_ce_dimensions;
pub mod group_circle_dash;
pub mod group_dash_opacity;
pub mod group_fraction_reduces;
pub mod group_numbers_at_creation;
pub mod group_of_groups;
pub mod group_unit_converts;
pub mod hole_dim;
pub mod insert_ce_dimensions;
pub mod measure_area_scripted;
pub mod measure_calibrate;
/// The operator's own report (O105), driven on a fixture built to reproduce
/// it: one path object holding a small circle and forty unrelated segments.
pub mod measure_circular_points;
pub mod measure_hover;
pub mod measure_linear;
pub mod measure_perimeter;
pub mod measure_place_scripted;
pub mod measure_user_unit;
pub mod preset_group_reachable;
mod scale_landing;
pub mod scale_ratio_units;
pub mod scale_reads_the_group;
pub mod scale_sweep;
pub mod scale_switch;
pub mod scale_user_unit;
pub mod scaled_size;
pub mod tangent_snap;
