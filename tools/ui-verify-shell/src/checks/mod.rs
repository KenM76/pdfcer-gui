//! The shell checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod about;
/// Every window's title bar follows the Dark and Quiet presets.
pub mod caption_theme;
/// O232: the coloured-icons option is off by default and reaches the icons when on.
pub mod colour_icons;
pub mod dialog_windows;
pub mod dock_drop;
/// **Opening a second PDF adds a tab, and the tab switches to it** — the
/// registration half of multi-document, which no unit test can observe.
pub mod document_tabs;
/// The Select filter's Form fields and Characters rows change what a click reaches.
pub mod filter_rows;
/// The left rail — O123 part 7. ⚠ WRITTEN, NOT RUN: see the module header.
pub mod left_rail;
pub mod legibility;
pub mod menu_icons;
pub mod option_arrows;
pub mod panel_carry;
pub mod panel_float;
pub mod panel_tab_reorder;
pub mod panel_toggles;
pub mod panels_follow;
/// `OPERATOR_REQUESTS.md` O123 part 2, driven — every control the Tool
/// panel held is on screen in Properties, its new home.
pub mod properties_tool;
pub mod qat_icons;
pub mod reach_out;
pub mod reopen_where_left;
pub mod ribbon_captions;
pub mod ribbon_mockup;
/// Clipboard leads Edit, Save follows File, the highlight band is yellow.
pub mod ribbon_order;
/// The ribbon's words: page display, Find, Selection and the collapsed groups.
pub mod ribbon_rulings;
pub mod run_menu_route;
pub mod scripted_keys;
/// A selection dropped on another window is pasted there; Shift moves it.
pub mod selection_drop;
pub mod settings_headings;
pub mod settings_minify;
pub mod settings_nav;
pub mod settings_raster_choices;
pub mod settings_render_limits;
pub mod settings_sun_disc;
pub mod settings_text_size;
pub mod settings_theme;
/// A shortcut changed in Settings reaches the keys and survives a restart.
pub mod shortcut_change;
/// The keyboard reference lists every chord, and every chord names a command.
pub mod shortcuts;
pub mod system_theme;
/// A document tab dragged off the strip moves or tears off, keeping its page.
pub mod tab_drag;
pub mod tab_faces;
pub mod tab_keeps_mode;
pub mod tab_keeps_position;
pub mod tab_navigation;
pub mod tab_reorder;
pub mod tab_tips;
pub mod tabs_look;
pub mod theme_page;
pub mod tool_row;
pub mod ui_scale;
/// A document moves to another window with its unsaved edits and password.
pub mod window_carry;
/// A document moves to another window, or tears off into its own.
pub mod window_move;
/// A document moved to another window keeps its undo history.
pub mod window_undo;
