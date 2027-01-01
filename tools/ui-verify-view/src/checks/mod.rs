//! The view checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod band_scroll;
pub mod box_sizes;
/// `/UserUnit` pages printed at their physical size.
pub mod canvas_user_unit;
pub mod card_navigation;
pub mod card_pages;
/// Every graphics-card switch is in one window beside its status.
pub mod card_switches;
/// **The operator's own MAX_PIXMAP_EDGE failure, driven** — zoom past the
/// ceiling and assert the page still renders.
pub mod deep_pan;
pub mod deep_zoom;
pub mod deep_zoom_alignment;
pub mod display_two_rows;
/// Document properties says which page boxes were not used as written.
/// One edit re-renders only its page, never blanks a picture and never blocks.
pub mod edit_never_blanks;
pub mod first_frame;
pub mod fit_left_by_a_pan;
pub mod fit_places_the_view;
/// **The zoom readout is a button now, and buttons must be proved to do
/// something** — O24.
pub mod max_zoom;
pub mod off_page_blank_overhang;
/// Off-page content never costs the operator his zoom (O218, O221).
pub mod off_page_ceiling;
/// **The operator can FIND OUT a sheet has content beside it** — the off-page census.
pub mod off_page_census;
/// **A band dragged into the grey margin reaches an object off the page** (O92).
pub mod off_page_marquee;
pub mod off_page_press;
pub mod off_page_toggle;
pub mod off_page_visible;
pub mod off_page_wall;
pub mod off_page_zoom;
pub mod off_sheet;
pub mod page_cache;
pub mod page_display_pref;
pub mod page_display_recentres;
pub mod page_edge_shading;
pub mod page_prefetch;
/// A fresh profile draws page previews with no time limit.
pub mod page_previews_default;
pub mod page_previews_pref;
pub mod pan_refresh;
pub mod progressive;
pub mod raster_wall;
pub mod read_mode;
pub mod read_mode_chrome;
pub mod read_mode_exit;
/// A redraw says what it did to a field's text.
pub mod redraw_layout;
pub mod render_diagnostics;
/// **Does scrolling a long way cost the canvas its pointer input?**
pub mod scroll_input;
pub mod small_first_page;
/// The page thumbnails zoom without a blank tile.
pub mod thumbnail_zoom;
pub mod touch_fling;
pub mod turned_region;
pub mod wheel_flips_pages;
pub mod zoom_burst;
pub mod zoom_gallery;
pub mod zoom_keeps_place;
pub mod zoom_notch_walk;
pub mod zoom_out_keeps_place;
