//! Where the roster finds each check: every family crate's check modules,
//! re-exported under one path, and the roster itself.
//!
//! Design and rationale: `docs/modules/ui-verify/checks/mod.md`.

pub use ui_verify_clipboard::checks::{
    clipboard_mode, copy_as_vector, copy_as_vector_scripted, cross_window_paste, object_clipboard,
    os_image_paste, paste_chord, read_image_copy, region_commands, region_menu, snapshot_ants,
    snapshot_box, snapshot_copy, snapshot_dpi, snapshot_grips, snapshot_paste, snapshot_picture,
    snapshot_save, snapshot_two_copies, vector_paste_cut,
};
/// The objects family's checks, from `ui-verify-objects`, where the roster names them.
pub use ui_verify_objects::checks::{
    align_left, alignmixed, bezier_handle, chunk_band, chunk_click, chunk_empty, chunk_ghost,
    chunk_ghost_pixels, chunk_multi_move, clear_pixels, deeper_rung_delete, delete_key,
    form_leaf_descend, form_leaf_move, form_node_move, form_part_copy, form_part_delete,
    form_selection, form_style, form_text_reshape, group_drag, group_in_form, group_markups,
    group_objects, groupnudge, handle_grab_offset, insert_drawing, insert_image,
    insert_image_place, leafplace, leaftransform, multi_node, nodeshape, nudgecontent,
    objects_multiselect, path_extend_open, picture_opacity_shown, placed_drawings, resize, restack,
    rotate, select_filter, selection_clip, selection_gestures, shift_constrains,
    shift_snaps_direction, smart_select, snap_image, typedonestep, typedseveral, typedturn,
    undo_redo, undo_tips,
};

/// The shell family's checks, from `ui-verify-shell`, where the roster names them.
pub use ui_verify_shell::checks::{
    about, caption_theme, colour_icons, dialog_windows, dock_drop, document_tabs, filter_rows,
    left_rail, menu_icons, option_arrows, panel_carry, panel_float, panel_tab_reorder,
    panel_toggles, panels_follow, properties_tool, qat_icons, reach_out, reopen_where_left,
    ribbon_captions, ribbon_mockup, ribbon_order, ribbon_rulings, run_menu_route, scripted_keys,
    selection_drop, settings_headings, settings_minify, settings_nav, settings_raster_choices,
    settings_render_limits, settings_sun_disc, settings_text_size, settings_theme, shortcut_change,
    shortcuts, system_theme, tab_drag, tab_faces, tab_keeps_mode, tab_keeps_position,
    tab_navigation, tab_reorder, tab_tips, tabs_look, theme_page, tool_row, ui_scale, window_carry,
    window_move, window_undo,
};

/// The text family's checks, from `ui-verify-text`, where the roster names them.
pub use ui_verify_text::checks::{
    add_text, add_text_ink_scripted, chords, clipboard_text, double_click_text,
    double_click_text_scripted, draft_arrows, draft_keys, draft_mixed, draft_mixed_ink,
    draft_paragraph, draft_selection, enter_newline, enter_paragraph, escape_commits_text,
    escape_finishes_a_run, find_bar, find_options, hand_breaks, ime, inherited_alignment,
    insert_text, line_spacing, marquee_table, move_line_of_text, navigate_commits_text,
    paragraph_here, paragraph_joins, paragraph_on_drawing, paragraph_pick, paragraph_select,
    paragraphs_off, paragraphs_page, paste_text, reflow, reflow_width, replace_all, replace_text,
    replaceimage, rich_copy, rich_fill, split_lines, tab_glyphs, text_box, text_box_live,
    text_chunks, text_click_routes, text_edit, text_edit_real, text_opacity_scripted,
    text_selection, text_tool, text_tool_click_types, word_styles,
};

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
    form_preview_choices, form_widgets, forms_spotlight, forms_style, geometry_fields,
    insert_fields, new_radio_mark, radio_group, static_xfa_fill, tab_object_ring, tab_order_drag,
    undrawn_fields, unshare_form, widget_dash, widget_move, widget_no_border, widget_rotate,
    widget_turn,
};

pub use ui_verify_navigation::checks::{
    attach_file, attach_sound, attachment_clip, attachments, block_nav, bookmark_add,
    bookmark_clipboard, bookmark_dest, bookmark_edit, bookmark_move, filelink_prompt,
    insert_outline, layer_assign, layer_authoring, layer_combine, layer_folders, layer_hiding,
    layer_refused, layers_membership, layers_search, link_follow, link_named, link_quads, links,
    media_clip, point_destination, structure_round_trip, table_nav, tagged_underline, tags_pick,
    weblink_prompt,
};
/// The pages family's checks, from `ui-verify-pages`, where the roster names them.
pub use ui_verify_pages::checks::{
    bates_batch, bates_scripted, clip_pages, drop_onto_thumbnails, extract_pages_labels,
    insert_blank_pages, labels_scripted, page_boxes, page_boxes_view, page_clipboard,
    page_crop_boxes, page_crop_even, page_crop_white, page_drag_between_documents,
    page_labels_follow, page_ops, page_print_boxes, page_scale, page_size, page_tabs_chooser,
    pages_drag, pagestamps_scripted, split_pages,
};

pub use ui_verify_export::checks::{
    export_dxf, export_dxf_options, export_dxf_pages, export_form_data, export_image_emf,
    export_image_jxl, export_image_plates, export_image_standard, export_keep_text,
    export_remembered, export_tables_choices, export_tables_scripted, export_text,
    export_word_scripted, import_text,
};
/// The files family's checks, from `ui-verify-files`, where the roster names them.
pub use ui_verify_files::checks::{
    compare_documents, default_app_offer, dropped_file, dropped_pdf, dropped_text, info_entries,
    load_anomalies, new_document, new_document_size, object_disagreements, open_in_acrobat,
    open_many, pagetree_guard, properties_metadata, quit_unsaved, recovery_losses,
    repair_form_fonts, save_after_edit, save_as, save_copy, save_in_place, store_appearances,
    title_build_stamp,
};
pub use ui_verify_optimize::checks::{
    augment_subset, compact_brotli, compact_classes, compact_closeness, compact_compare,
    compact_content, compact_fonts, compact_pictures, compact_profile, compact_profile_fonts,
    compact_reach, compact_round, compact_save, compact_target, compact_version, compact_web,
    embed_bundled, embed_fonts, shrink_pictures, smooth_pictures, subset_glyph, unembed_fonts,
};

/// The view family's checks, from `ui-verify-view`, where the roster names them.
pub use ui_verify_view::checks::{
    band_scroll, box_sizes, canvas_user_unit, card_navigation, card_pages, card_switches, deep_pan,
    deep_zoom, deep_zoom_alignment, display_two_rows, edit_never_blanks, first_frame,
    fit_left_by_a_pan, fit_places_the_view, max_zoom, off_page_blank_overhang, off_page_ceiling,
    off_page_census, off_page_marquee, off_page_press, off_page_toggle, off_page_visible,
    off_page_wall, off_page_zoom, off_sheet, page_cache, page_display_pref, page_display_recentres,
    page_edge_shading, page_prefetch, page_previews_default, page_previews_pref, pan_refresh,
    progressive, raster_wall, read_mode, read_mode_chrome, read_mode_exit, redraw_layout,
    render_diagnostics, scroll_input, small_first_page, thumbnail_zoom, touch_fling, turned_region,
    wheel_flips_pages, zoom_burst, zoom_gallery, zoom_keeps_place, zoom_notch_walk,
    zoom_out_keeps_place,
};

pub use ui_verify_prepress::checks::{
    band_cmyk, bilevel_pictures, blend_space, calibrated_cmyk_setting, field_text_cmyk,
    ink_manager, link_cmyk, output_preview_press, overprint_default, pdfx_claim, pen_cmyk,
    preflight_files, preflight_panel, prepress, print_shop, spots_flattened, widget_bg_cmyk,
};
/// The print family's checks, from `ui-verify-print`, where the roster names them.
pub use ui_verify_print::checks::{
    graphics_pressure, netprint_scripted, preview_fallback, preview_popout, preview_width,
    print_auto_paper, print_batch, print_clip_claim, print_colour, print_dialog, print_direct,
    print_direct_compose, print_dismissal, print_edges, print_icc, print_impose,
    print_impose_bands, print_impose_save, print_ink, print_layout, print_paper, print_position,
    print_poster, print_presets, print_preview_detail, print_preview_fit, print_preview_plates,
    print_preview_plates_answer, print_preview_rule, print_remembered, print_route, print_running,
    print_saved_presets, print_separations, print_service, print_slow_printer, print_text,
    print_user_unit,
};

/// The measure family's checks, from `ui-verify-measure`, where the roster names them.
pub use ui_verify_measure::checks::{
    centre_line, centre_line_anchor, centre_line_ends, centre_mark, centre_mark_after,
    circle_anchor, circle_shown, dimension_circular_label_drag, dimension_colour_cmyk,
    dimension_corner_count, dimension_display_menu, dimension_extension_grip, dimension_groups,
    dimension_label_drag, dimension_like, dimension_override_box, dimension_text_drag,
    dimension_text_select, dimension_tool_options, extract_ce_dimensions, group_circle_dash,
    group_dash_opacity, group_fraction_reduces, group_numbers_at_creation, group_of_groups,
    group_unit_converts, insert_ce_dimensions, measure_area_scripted, measure_calibrate,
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
    models,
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
    ocr_layer_wysiwyg, ocr_live_search, ocr_models_install, ocr_models_manage,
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

/// **The contract** — the [`Check`] trait every family implements.
pub use ui_verify_core::check::Check;

/// **The roster** — every check, in the order the suite runs them.
mod roster;
pub use roster::all;
