//! The named checks — **the index of which checks exist.**
//!
//! Design and rationale: `docs/modules/ui-verify/checks/mod.md`.

/// The annots family's checks, from `ui-verify-annots`, where the roster names them.
pub use ui_verify_annots::checks::{
    annot_angle_typed, annot_delete_many, annot_facts, annot_flags, annot_group_drag,
    annot_group_scale, annot_multiselect, annot_restyle, annot_rotate, annot_too_many,
    callout_live, clipboard_annotation, cloud_border, comment_note, comment_popup,
    cross_window_comment, custom_stamp, drop_stamp, foreign_icon_name, freehand_arrowheads,
    freehand_detail, hide_arrow, highlight_shapes, ink_stroke_edit, line_end_shape,
    line_weight_kept, line_weights, markup_band, markup_click_through, markup_flatten, markup_move,
    markup_node_edit, markup_on_page, markup_palette, markup_place, markup_rectangle,
    markup_reshape, markup_resize_preview, markup_shapes, markup_style, markup_text_tools,
    mid_line_preview, paste_stamp, point_click_delete, rich_comment, shape_preview, snap_markup,
    stamp_collection, stamp_dialog_reopen, stamp_size, stamp_size_properties, strike_source,
    stroke_style, text_annot, text_annot_focus, text_markup, tied_underline,
};

/// The forms family's checks, from `ui-verify-forms`, where the roster names them.
pub use ui_verify_forms::checks::{
    adopt_widget, autosize_overflow, button_action, button_icon, button_icon_paste, button_looks,
    canvas_choice_fill, check_mark, checkbox_resize, choice_defaults, field_carets,
    field_clip_many, field_clipboard, field_delete_many, field_delete_panel, field_extras,
    field_group_drag, field_highlight, field_menu, field_multiselect, field_notes, field_outline,
    field_scripts, field_shading, fieldbandmerge, fields_redrawn, form_by_name, form_field,
    form_fill, form_fillable, form_ghost, form_groups, form_pages, form_preview,
    form_preview_choices, form_widgets, formaim, forms_spotlight, forms_style, geometry_fields,
    insert_fields, new_radio_mark, radio_group, static_xfa_fill, tab_object_ring, tab_order_drag,
    undrawn_fields, unshare_form, widget_dash, widget_move, widget_no_border, widget_rotate,
    widget_turn,
};

/// The pages family's checks, from `ui-verify-pages`, where the roster names them.
pub use ui_verify_pages::checks::{
    attach_file, attach_sound, attachment_clip, attachments, bates_batch, bates_scripted,
    block_nav, bookmark_add, bookmark_clipboard, bookmark_dest, bookmark_edit, bookmark_move,
    clip_pages, drop_onto_thumbnails, extract_pages_labels, filelink_prompt, insert_blank_pages,
    insert_outline, labels_scripted, layer_assign, layer_authoring, layer_combine, layer_folders,
    layer_hiding, layers_membership, layers_search, link_follow, link_named, link_quads, links,
    media_clip, page_boxes, page_boxes_view, page_clipboard, page_crop_boxes, page_crop_even,
    page_crop_white, page_drag_between_documents, page_labels_follow, page_ops, page_print_boxes,
    page_scale, page_size, page_tabs_chooser, pages_drag, pagestamps_scripted, point_destination,
    split_pages, structure_round_trip, table_nav, tagged_underline, tags_pick, weblink_prompt,
};

/// The files family's checks, from `ui-verify-files`, where the roster names them.
pub use ui_verify_files::checks::{
    augment_subset, compact_brotli, compact_classes, compact_closeness, compact_compare,
    compact_content, compact_fonts, compact_pictures, compact_profile, compact_profile_fonts,
    compact_reach, compact_round, compact_save, compact_target, compact_version, compact_web,
    compare_documents, default_app_offer, dropped_file, dropped_pdf, dropped_text, embed_bundled,
    embed_fonts, export_dxf, export_dxf_options, export_dxf_pages, export_form_data,
    export_image_emf, export_image_jxl, export_image_plates, export_image_standard,
    export_keep_text, export_remembered, export_tables_choices, export_tables_scripted,
    export_text, export_word_scripted, import_text, info_entries, load_anomalies, new_document,
    new_document_size, object_disagreements, open_in_acrobat, open_many, pagetree_guard,
    properties_metadata, quit_unsaved, recovery_losses, repair_form_fonts, save_after_edit,
    save_as, save_copy, save_in_place, shrink_pictures, smooth_pictures, store_appearances,
    subset_glyph, title_build_stamp, unembed_fonts,
};

/// The view family's checks, from `ui-verify-view`, where the roster names them.
pub use ui_verify_view::checks::{
    band_scroll, box_sizes, canvas_user_unit, card_navigation, card_pages, card_switches, deep_pan,
    deep_zoom, display_two_rows, edit_never_blanks, first_frame, fit_left_by_a_pan,
    fit_places_the_view, max_zoom, off_page_blank_overhang, off_page_ceiling, off_page_census,
    off_page_marquee, off_page_press, off_page_toggle, off_page_visible, off_page_wall,
    off_page_zoom, off_sheet, page_cache, page_display_pref, page_display_recentres, page_prefetch,
    page_previews_default, page_previews_pref, pan_refresh, progressive, raster_wall, read_mode,
    read_mode_chrome, read_mode_exit, redraw_layout, render_diagnostics, scroll_input,
    small_first_page, thumbnail_zoom, touch_fling, turned_region, wheel_flips_pages, zoom_burst,
    zoom_gallery, zoom_keeps_place, zoom_notch_walk, zoom_out_keeps_place,
};

/// The print family's checks, from `ui-verify-print`, where the roster names them.
pub use ui_verify_print::checks::{
    band_cmyk, bilevel_pictures, blend_space, calibrated_cmyk_setting, field_text_cmyk,
    graphics_pressure, ink_manager, link_cmyk, netprint_scripted, output_preview_press,
    overprint_default, pdfx_claim, pen_cmyk, preflight_files, preflight_panel, prepress,
    preview_fallback, preview_popout, preview_width, print_auto_paper, print_batch,
    print_clip_claim, print_colour, print_dialog, print_direct, print_direct_compose,
    print_dismissal, print_edges, print_icc, print_impose, print_impose_bands, print_impose_save,
    print_ink, print_layout, print_paper, print_position, print_poster, print_presets,
    print_preview_detail, print_preview_fit, print_preview_plates, print_preview_plates_answer,
    print_preview_rule, print_remembered, print_route, print_running, print_saved_presets,
    print_separations, print_service, print_shop, print_slow_printer, print_text, print_user_unit,
    spots_flattened, widget_bg_cmyk,
};

/// The measure family's checks, from `ui-verify-measure`, where the roster names them.
pub use ui_verify_measure::checks::{
    centre_line, centre_line_anchor, centre_line_ends, centre_mark, centre_mark_after,
    circle_anchor, circle_shown, dimension_circular_label_drag, dimension_colour_cmyk,
    dimension_corner_count, dimension_display_menu, dimension_extension_grip, dimension_groups,
    dimension_label_drag, dimension_like, dimension_override_box, dimension_text_drag,
    dimension_text_select, dimension_tool_options, extract_ce_dimensions, group_circle_dash,
    group_dash_opacity, group_fraction_reduces, group_numbers_at_creation, group_of_groups,
    group_unit_converts, hole_dim, insert_ce_dimensions, measure_area_scripted, measure_calibrate,
    measure_circular_points, measure_hover, measure_linear, measure_perimeter,
    measure_place_scripted, measure_user_unit, preset_group_reachable, scale_ratio_units,
    scale_reads_the_group, scale_sweep, scale_switch, scale_user_unit, scaled_size, tangent_snap,
};

/// The model3d family's checks, from `ui-verify-model3d`, where the roster names them.
pub use ui_verify_model3d::checks::{
    inspector, model_axes, model_behind, model_bounce_card, model_close_asks, model_colours,
    model_controls, model_defaults, model_drone, model_eye, model_fit, model_fold, model_gltf,
    model_inferences, model_keys, model_lamp_cut, model_lamp_tiles, model_light, model_light_map,
    model_light_map_card, model_light_meter, model_lighting, model_lights, model_measure,
    model_memory, model_meter_card, model_occlusion, model_options, model_page_still,
    model_panorama, model_pick, model_picture_size, model_pivot, model_poster, model_render_mode,
    model_saved_view, model_select_measure, model_select_readout, model_shadow_extra,
    model_shadow_lamp, model_shadow_sun, model_shadows, model_skip_hidden, model_sphere,
    model_start, model_surface_measure, model_tree, model_true_light, model_trust, model_view,
    model_view_picture, model_view_poster, model_view_window, model_views_saved, model_walk,
    model_walk_lens, models, viewer_options,
};

/// The security family's checks, from `ui-verify-security`, where the roster names them.
pub use ui_verify_security::checks::{
    annot_delete_gate, cut_gate, digital_id, encrypted_edit, field_delete_gate, password_fill,
    password_prompt, protect, purge_passwords_scripted, rc4_append, redact_chunk,
    redact_image_warning, redact_plural, redact_preview, redact_selection, redaction,
    redaction_reach, remove_metadata, revocation_sources, revocation_verdict, security_notes,
    security_passwords, security_tab, signature_save, signing, trust, trust_store,
};

/// The ocr family's checks, from `ui-verify-ocr`, where the roster names them.
pub use ui_verify_ocr::checks::{
    copier_scan, enlarge_scans, evidence_scripted, invisible_text_scripted, ocr, ocr_by_layout,
    ocr_colour_setting, ocr_edit_preview, ocr_editable, ocr_export_filter, ocr_export_scripted,
    ocr_extra_folder, ocr_fetch_models, ocr_layer_group, ocr_layer_kept, ocr_layer_view,
    ocr_layer_wysiwyg, ocr_live_search, ocr_models_common, ocr_models_install, ocr_models_manage,
    ocr_models_unwritable, ocr_program_addon, ocr_progress, ocr_reading_order, ocr_scripted,
    ocr_select_block, ocr_text_select, ocr_turned_edit, ocr_turned_page, ocr_upscale,
    ocr_word_lists, recognised_paragraph, remove_ocr, remove_ocr_pages, straighten_codec,
    straighten_confidence, straighten_scans,
};

/// The fonts family's checks, from `ui-verify-fonts`, where the roster names them.
pub use ui_verify_fonts::checks::{
    colour_clicked_text, font_file_face, font_group, font_group_real, installed_letter,
    landing_refusal, merge_runs, one_decompose, os_fonts_setting, properties_restyle_word,
    reface_commit, refused_character_face, refused_keys, repeated_word, restyle_keeps_painting,
    restyle_text, rotated_text, run_width, scaled_text_size, small_text, spanned_edit, std14_face,
    style_donor, style_off, synthetic_bold, text_in_own_font, text_render_mode, text_spacing,
    two_codes, typo_refusal, word_gap_band, word_line_edit, workaround_offer,
};

/// O263: Align left edges moves every box, in one undo.
pub mod align_left;

pub mod paragraph_on_drawing;
pub use ui_verify_core::checks::planted;
pub mod rich_copy;
pub mod rich_fill;
/// A selection dropped on another window is pasted there; Shift moves it.
pub mod selection_drop;
pub mod snapshot_picture;
/// One text object split into one per line, and a split the engine refuses.
pub mod split_lines;
/// A document tab dragged off the strip moves or tears off, keeping its page.
pub mod tab_drag;

pub use ui_verify_core::checks::comments_census;

pub mod objects_multiselect;
pub mod panels_follow;

/// Doc-only: how a check is written and what makes one admissible.
pub mod conventions;

pub mod delete_key;

/// Double-clicking a text box edits the text (O70).
pub mod double_click_text;
pub mod double_click_text_scripted;

pub use ui_verify_core::checks::driving;
pub use ui_verify_core::checks::region_press;
pub use ui_verify_core::checks::shared;
pub use ui_verify_core::checks::worddrive;
pub use ui_verify_core::checks::{
    addtextdrive, annotsdrive, chunks, clipdrive, crosswindow, docpropsdrive, dropdrive,
    fielddrive, fixtures, formspane, passworddrive, savedrive, snaprig, textselect,
};

pub use ui_verify_core::checks::ribbonpress;

/// Off-screen driving of the run's own `--pdf` through the scripted pointer.
pub mod ctxdrive;
pub use ui_verify_core::checks::scripteddrive;
pub use ui_verify_core::checks::scriptedmarks;

pub mod system_theme;
pub mod tab_glyphs;
pub mod tab_keeps_mode;
pub mod tab_keeps_position;
pub mod tabs_look;

pub use ui_verify_core::checks::picking;

pub use ui_verify_core::checks::reaching;

pub mod copy_as_vector;
pub mod copy_as_vector_scripted;
/// O285: an SVG and an EMF placed through Insert image, without the mouse.
pub mod insert_drawing;
pub mod vector_paste_cut;

// O120's fourth export format, and the one a driven check is worth most for:
// EMF is the ONLY vector route LibreOffice 24.x and Word's Paste Special have,
// so a radio that draws and does not bind hands the operator a file those
// programs open as an empty frame. ⬜ NOT RUN — see the module header, which
// says so in its own words rather than leaving an absent result to imply it.
pub mod region_commands;
/// The Region tool's right-click menu offers every region verb.
pub mod region_menu;

pub mod find_bar;

pub mod find_options;

pub mod form_leaf_descend;

pub mod alignmixed;
use ui_verify_core::checks::dimdrive;
pub mod form_leaf_move;
pub mod form_node_move;
pub mod form_part_copy;
pub mod form_part_delete;
pub mod form_style;
pub mod form_text_reshape;
pub mod group_drag;
pub mod group_in_form;
pub mod group_markups;
pub mod group_objects;
pub mod leafplace;
pub mod leaftransform;
pub mod nodeshape;
pub mod nudgecontent;
pub mod path_extend_open;
pub mod replaceimage;
pub mod restack;
use ui_verify_core::checks::savedannots;
pub mod snap_image;
/// A markup text box is typed on the page.
pub mod text_box_live;
/// A typed move and turn applied together are one Undo.
pub mod typedonestep;
/// A typed X over several selected objects moves them together, as one Undo.
pub mod typedseveral;
pub mod typedturn;

/// Insert an image: the picture reaches the page, and the resolution the
/// window promised is the one the document reports.
pub mod insert_image;

pub mod insert_image_place;

/// The left rail — O123 part 7. ⚠ WRITTEN, NOT RUN: see the module header.
pub mod left_rail;

pub mod legibility;

pub mod read_image_copy;

pub mod smart_select;

pub mod form_selection;

pub mod menu_icons;

/// **Arming another tool writes the text draft** — `OPERATOR_REQUESTS.md`
/// O222.
pub mod navigate_commits_text;

/// The text pen's CMYK and opacity reaching the saved run.
pub mod add_text_ink_scripted;
/// A clicked text object's opacity, read, set and saved.
pub mod text_opacity_scripted;

pub mod tab_navigation;

pub mod option_arrows;

/// A click passes through an image's fully clear pixels to the ink beneath.
pub mod clear_pixels;
/// A selection copied in one window pastes as objects in another.
pub mod cross_window_paste;
/// A field's alignment chosen, then handed back to what the form states.
pub mod inherited_alignment;
/// Mark an insertion with a caret from Markup.
pub mod insert_text;
/// The Objects panel says where each placed drawing on the page is drawn.
pub mod placed_drawings;
pub use ui_verify_core::checks::properties_pane;
/// Propose replacement words for selected text from Markup.
pub mod replace_text;
/// The ribbon's words: page display, Find, Selection and the collapsed groups.
pub mod ribbon_rulings;
pub mod tab_tips;

pub mod dock_drop;

pub mod panel_carry;
pub mod panel_float;

/// `OPERATOR_REQUESTS.md` O123 part 2, driven — every control the Tool
/// panel held is on screen in Properties, its new home.
pub mod properties_tool;

pub mod qat_icons;

pub mod reopen_where_left;

pub mod bezier_handle;

pub mod clipboard_mode;

pub mod clipboard_text;

pub mod deeper_rung_delete;

/// Every window's title bar follows the Dark and Quiet presets.
pub mod caption_theme;

pub mod enter_newline;

/// **Escape on a text draft WRITES it, and `Ctrl+Z` takes it back** —
/// `OPERATOR_REQUESTS.md` O223.
pub mod escape_commits_text;
pub mod escape_finishes_a_run;

pub mod move_line_of_text;

pub mod multi_node;

pub mod object_clipboard;

pub mod reach_out;

pub use ui_verify_core::checks::redact_menu;

pub mod reflow;

/// An open paragraph's width handle, dragged in: the paragraph gains lines.
pub mod reflow_width;

/// A four-click burst on a line takes its paragraph.
pub mod paragraph_select;

/// Paragraphs switched off: a click in a paragraph opens one line.
pub mod paragraphs_off;

/// Paragraphs switched off for one page: the next page still opens them.
pub mod paragraphs_page;

/// One paragraph sent back to lines: its neighbour still opens whole.
pub mod paragraph_here;

pub mod panel_toggles;
/// Clipboard leads Edit, Save follows File, the highlight band is yellow.
pub mod ribbon_order;
pub mod tab_faces;

/// One click selects a paragraph drawn from several text objects.
pub mod paragraph_pick;

pub mod resize;

pub mod ribbon_captions;

pub mod run_menu_route;

pub use ui_verify_core::checks::scale_aim;

pub mod scripted_keys;

// The band's PROPORTIONS against `mockups/pdfcer-shell.html`, and the two
// claims about it that only a rendered screenshot can settle: a resting
// control drawn with no frame, and a control drawn with no glyph. UNRUN --
// see its header for why, and for the command that runs it.
pub mod ribbon_mockup;

pub mod rotate;

/// **The selection filter is load-bearing, not decorative** — switching a
/// class off changes what the next click on the same pixel selects.
pub mod select_filter;

pub mod settings_headings;

pub mod picture_opacity_shown;
pub mod shift_constrains;
pub mod shift_snaps_direction;

pub mod tool_row;

/// O232: the coloured-icons option is off by default and reaches the icons when on.
pub mod colour_icons;

/// Arrow keys in a text draft move neither focus nor the page.
pub mod draft_arrows;
/// Undo, redo, word delete, Tab, paste, select-all and save inside a draft.
pub mod draft_keys;
/// A paragraph of two looks opens whole and keeps both through an edit.
pub mod draft_mixed;
pub mod draft_mixed_ink;
/// A paragraph re-opens as one draft and keeps its hand breaks.
pub mod draft_paragraph;
/// Enter in a paragraph on the page breaks it.
pub mod enter_paragraph;
/// The Select filter's Form fields and Characters rows change what a click reaches.
pub mod filter_rows;
/// A paragraph's hand breaks are read from pdfcer's marks, or the guess is disclosed.
pub mod hand_breaks;
pub mod ime;
/// Edge keys and multi-line paste open a line's paragraph; recognised Enter declines.
pub mod paragraph_joins;
/// The Find bar's Replace and Replace all, and Replace all as one undo.
pub mod replace_all;
/// Double, triple and Shift+arrow selection, a drag over text, rotated carets.
pub mod selection_gestures;
/// Text-tool clicks reach a note, a field or a scan's remedy.
pub mod text_click_routes;
pub mod text_tool_click_types;
/// A document moves to another window with its unsaved edits and password.
pub mod window_carry;
/// A document moves to another window, or tears off into its own.
pub mod window_move;
/// A document moved to another window keeps its undo history.
pub mod window_undo;
pub mod word_styles;

/// **Opening a second PDF adds a tab, and the tab switches to it** — the
/// registration half of multi-document, which no unit test can observe.
pub mod document_tabs;

pub mod tab_reorder;

pub mod panel_tab_reorder;

pub mod about;

pub mod add_text;

/// A picture another program copied pastes at the pointer; the newer copy wins.
pub mod os_image_paste;
/// Ctrl+V pastes another program's picture when the clipboard holds no text.
pub mod paste_chord;
/// Text another program copied pastes as a text box at the pointer.
pub mod paste_text;

pub mod settings_minify;
pub mod settings_nav;
/// A shortcut changed in Settings reaches the keys and survives a restart.
pub mod shortcut_change;
/// A snapshot box's outline marches and the page inside it holds still.
pub mod snapshot_ants;
/// A snapshot box stays on its page area through a zoom.
pub mod snapshot_box;
/// Copy with a snapshot box laid puts the box on the clipboard, cut to it.
pub mod snapshot_copy;
/// The snapshot resolution typed in Settings survives a restart.
pub mod snapshot_dpi;
/// A snapshot box moves, resizes and clears with its tool.
pub mod snapshot_grips;
/// A snapshot copy pastes back into pdfcer as a drawing, not a picture.
pub mod snapshot_paste;
pub mod snapshot_save;
pub mod snapshot_two_copies;

pub mod chords;

pub mod dialog_windows;

pub mod draft_selection;

pub mod marquee_table;

pub mod settings_sun_disc;
pub mod settings_text_size;
pub mod settings_theme;

/// The keyboard reference lists every chord, and every chord names a command.
pub mod shortcuts;

pub mod text_box;

pub mod text_chunks;

pub mod chunk_click;

pub mod chunk_multi_move;

pub mod chunk_band;

pub mod chunk_ghost;
pub mod chunk_ghost_pixels;

pub mod chunk_empty;

/// **The text-editing round trip** — `DEFECTS.md` D4b: the edit reaches the
/// bytes and the text the operator did not touch does not move.
pub mod text_edit;

/// The operator's own report, driven: Edit text on a real CAD sheet, aimed
/// where the engine says text is.
pub mod text_edit_real;

pub mod text_selection;

pub mod text_tool;

pub mod theme_page;

pub mod ui_scale;

/// Arrow keys over several annotations, several form fields, or a ce dimension.
pub mod groupnudge;
pub use ui_verify_core::checks::multiselect;
/// Copy, Cut and Duplicate over several annotations, a page object, a drawing part.
pub mod selection_clip;
pub mod undo_redo;
/// The Undo and Redo buttons name the step they would take.
pub mod undo_tips;

// `crate::checks::CheckReport` — most check modules spell the report
// type as a sibling of the trait they implement, which reads correctly and
// resolves because a private `use` is in scope for the whole module subtree
// beneath it. It stays HERE rather than travelling with the trait: a name
// imported into `harness` is in scope for `harness`, not for `checks::*`.
use crate::report::CheckReport;

/// **The contract** — the [`Check`] trait and the [`CheckContext`] every check
/// is handed.
pub use ui_verify_core::check::{Check, CheckContext};

/// **The roster** — every check, in the order the suite runs them.
mod roster;

pub use roster::all;
