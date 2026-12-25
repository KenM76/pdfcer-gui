//! The named checks — **the index of which checks exist.**
//!
//! Design and rationale: `docs/modules/ui-verify/checks/mod.md`.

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
pub mod annot_angle_typed;
/// Reading a selected mark's colour and icon on any subtype.
pub mod annot_facts;

/// **The ninth handle on an ANNOTATION** — draw a shape, grab the rotate
/// handle, and it turns.
pub mod annot_rotate;

/// View ▸ Display ▸ Highlight fields tints every fillable field, canvas only.
pub mod button_looks;
/// The in-place field editor sets text in the field's own layout.
pub mod field_carets;
pub mod field_highlight;
pub mod field_outline;
pub mod fields_redrawn;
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
pub mod undrawn_fields;

pub mod checkbox_resize;

pub mod comment_popup;

pub use ui_verify_core::checks::comments_census;

pub mod filelink_prompt;
pub mod freehand_arrowheads;
pub mod freehand_detail;
pub mod ink_stroke_edit;
pub mod line_end_shape;
pub mod objects_multiselect;
pub mod panels_follow;
pub mod point_click_delete;
pub mod weblink_prompt;

/// Doc-only: how a check is written and what makes one admissible.
pub mod conventions;

pub mod delete_key;

pub mod bates_batch;
pub mod bates_scripted;
/// Double-clicking a text box edits the text (O70).
pub mod double_click_text;
pub mod double_click_text_scripted;
pub mod extract_pages_labels;
pub mod labels_scripted;
pub mod pagestamps_scripted;
/// Pages ▸ Split… writes the files its preview listed, by each rule.
pub mod split_pages;
/// File ▸ Export ▸ the QDF round trip, and its stale-base refusal.
pub mod structure_round_trip;

pub use ui_verify_core::checks::driving;
pub use ui_verify_core::checks::region_press;
pub use ui_verify_core::checks::shared;
pub use ui_verify_core::checks::worddrive;
pub use ui_verify_core::checks::{
    addtextdrive, chunks, clipdrive, docpropsdrive, dropdrive, fixtures, passworddrive, savedrive,
};

pub use ui_verify_core::checks::ribbonpress;

/// Off-screen driving of the run's own `--pdf` through the scripted pointer.
pub mod ctxdrive;
pub use ui_verify_core::checks::scripteddrive;
pub use ui_verify_core::checks::scriptedmarks;

pub mod drop_onto_thumbnails;

pub mod system_theme;
pub mod tab_glyphs;
pub mod tab_keeps_mode;
pub mod tab_keeps_position;
pub mod tabs_look;

pub mod foreign_icon_name;

/// **Insert blank pages** — several sheets land as separate page objects, of
/// the chosen size, and one undo removes them.
pub mod insert_blank_pages;

pub mod line_weights;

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
pub mod highlight_shapes;
pub mod page_crop_boxes;
pub mod page_crop_even;
pub mod page_crop_white;
pub mod region_commands;
/// The Region tool's right-click menu offers every region verb.
pub mod region_menu;

pub mod field_menu;

pub mod find_bar;

pub mod find_options;

pub mod form_field;

pub mod form_ghost;

pub mod form_groups;

pub mod form_leaf_descend;

pub mod alignmixed;
pub mod annot_restyle;
pub mod callout_live;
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
pub mod markup_click_through;
pub mod markup_reshape;
pub mod markup_text_tools;
pub mod nodeshape;
pub mod nudgecontent;
pub mod path_extend_open;
pub mod replaceimage;
pub mod restack;
use ui_verify_core::checks::savedannots;
pub mod snap_image;
pub mod snap_markup;
pub mod stroke_style;
/// A markup text box is typed on the page.
pub mod text_box_live;
/// A typed move and turn applied together are one Undo.
pub mod typedonestep;
/// A typed X over several selected objects moves them together, as one Undo.
pub mod typedseveral;
pub mod typedturn;

/// **Where to click so that a form-field selection CHANGES**, shared by the
/// three checks that author a field and then try to select it.
pub mod formaim;

/// Insert an image: the picture reaches the page, and the resolution the
/// window promised is the one the document reports.
pub mod insert_image;

pub mod insert_image_place;

/// The left rail — O123 part 7. ⚠ WRITTEN, NOT RUN: see the module header.
pub mod left_rail;

pub mod legibility;

pub mod markup_band;

pub mod markup_move;

/// A new markup is drawn in Acrobat's red, measured off the screen.
pub mod markup_palette;

pub mod markup_rectangle;

pub mod markup_resize_preview;

pub mod markup_shapes;

/// An open dock's hide arrow sits on its inner edge, clear of every tab.
pub mod hide_arrow;

pub mod read_image_copy;

pub mod smart_select;

pub mod widget_dash;
pub mod widget_move;

pub mod widget_rotate;

/// A bookmark subtree can be copied and pasted (O59).
pub mod bookmark_clipboard;

pub mod field_clipboard;

pub mod form_selection;

pub mod link_follow;

pub mod point_destination;

pub mod markup_node_edit;

/// A Review shape drawn with the pen set to draw on the page.
pub mod markup_on_page;
/// Markup ▸ Style — a ribbon group whose one item the manifest declared at S2
/// and no renderer ever drew, so it shipped as a caption over an empty band.
pub mod markup_style;

pub mod menu_icons;

/// **Arming another tool writes the text draft** — `OPERATOR_REQUESTS.md`
/// O222.
pub mod navigate_commits_text;

/// The text pen's CMYK and opacity reaching the saved run.
pub mod add_text_ink_scripted;
/// A clicked text object's opacity, read, set and saved.
pub mod text_opacity_scripted;

pub mod page_clipboard;

pub mod page_labels_follow;
pub mod page_ops;

/// Fit onto a new sheet scales the drawing by the factor the window quoted.
pub mod page_scale;

pub mod page_size;

pub mod tab_navigation;

pub mod tab_object_ring;

pub mod unshare_form;

pub mod field_shading;

pub mod canvas_choice_fill;
pub mod option_arrows;

/// Hide, print and show an annotation again from Properties and Comments.
pub mod annot_flags;
/// Attach a file to a page as a marker from Markup.
pub mod attach_file;
/// Attach a WAV recording to a page from Markup.
pub mod attach_sound;
/// Choose a check box's mark from Properties.
pub mod check_mark;
/// Give a multi-select list several default choices from Properties.
pub mod choice_defaults;
/// A click passes through an image's fully clear pixels to the ink beneath.
pub mod clear_pixels;
/// A comment copied in one window pastes as a comment in another.
pub mod cross_window_comment;
/// A selection copied in one window pastes as objects in another.
pub mod cross_window_paste;
pub mod field_extras;
pub mod field_notes;
/// A text field calculated from others and given a range, from Properties.
pub mod field_scripts;
pub mod form_by_name;
pub mod form_fill;
pub mod form_fillable;
pub mod form_pages;
pub mod form_preview;
pub mod form_preview_choices;
pub mod form_widgets;
pub mod forms_spotlight;
/// Forms ▸ Style's width reaches the next placed field.
pub mod forms_style;
/// A field's alignment chosen, then handed back to what the form states.
pub mod inherited_alignment;
/// Mark an insertion with a caret from Markup.
pub mod insert_text;
/// Put a selected object or annotation on a layer.
pub mod layer_assign;
/// Create, rename and delete a layer from the Layers panel.
pub mod layer_authoring;
/// Merge a layer into another and flatten all, from the Layers panel.
pub mod layer_combine;
/// Folders and moves in the Layers panel's tree.
pub mod layer_folders;
/// A parent switch carries its sublayers; a band skips hidden layers; Objects headings.
pub mod layer_hiding;
/// Make a markup part of the page from its right-click menu.
pub mod markup_flatten;
/// Markup ▸ Media clip: a dragged region carries the clip, its type and its choices.
pub mod media_clip;
pub mod new_radio_mark;
pub mod page_boxes;
/// The colour render notes and View ▸ Display ▸ Skip tiny details.
pub mod page_boxes_view;
pub mod page_print_boxes;
/// The Objects panel says where each placed drawing on the page is drawn.
pub mod placed_drawings;
pub use ui_verify_core::checks::properties_pane;
/// Propose replacement words for selected text from Markup.
pub mod replace_text;
/// The ribbon's words: page display, Find, Selection and the collapsed groups.
pub mod ribbon_rulings;
pub mod static_xfa_fill;
pub mod tab_tips;
/// The Tags panel: the tree, picking, the outline.
pub mod tags_pick;

pub mod layers_membership;

pub mod layers_search;

pub mod pages_drag;

pub mod dock_drop;

pub mod panel_carry;
pub mod panel_float;

/// `OPERATOR_REQUESTS.md` O123 part 2, driven — every control the Tool
/// panel held is on screen in Properties, its new home.
pub mod properties_tool;

pub mod qat_icons;

pub mod tab_order_drag;

pub mod page_tabs_chooser;

pub mod reopen_where_left;

pub mod bezier_handle;

pub mod clipboard_annotation;
/// **The one assertion no unit test in this workspace can make** — what is
/// actually on the operating system's clipboard after Ctrl+C.
pub mod cloud_border;

pub mod clipboard_mode;

pub mod clipboard_text;

pub mod deeper_rung_delete;

/// What another program copied becomes a new PDF, or pages after this one.
pub mod clip_pages;
/// In Review a dropped picture or drawing becomes a stamp; Read places nothing.
pub mod drop_stamp;
/// A form's pages inserted into a plain document bring their fields.
pub mod insert_fields;
/// Pages inserted from a file bring their bookmarks and named destinations.
pub mod insert_outline;
/// In Review a copied picture pastes as a stamp.
pub mod paste_stamp;

/// Every window's title bar follows the Dark and Quiet presets.
pub mod caption_theme;

pub mod enter_newline;

/// **Escape on a text draft WRITES it, and `Ctrl+Z` takes it back** —
/// `OPERATOR_REQUESTS.md` O223.
pub mod escape_commits_text;
pub mod escape_finishes_a_run;

/// The **typed** route to a resize — the Properties panel's X/Y/W/H fields.
pub mod geometry_fields;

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

pub mod shape_preview;

pub mod autosize_overflow;

/// **The selection filter is load-bearing, not decorative** — switching a
/// class off changes what the next click on the same pixel selects.
pub mod select_filter;

pub mod settings_headings;

pub mod line_weight_kept;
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
/// A key typed mid-line is previewed where the commit puts it.
pub mod mid_line_preview;
/// Edge keys and multi-line paste open a line's paragraph; recognised Enter declines.
pub mod paragraph_joins;
/// The Find bar's Replace and Replace all, and Replace all as one undo.
pub mod replace_all;
/// A comment stored as formatted text names its formatting in the panel.
pub mod rich_comment;
/// Double, triple and Shift+arrow selection, a drag over text, rotated carets.
pub mod selection_gestures;
/// A strikethrough says where its line's height came from.
pub mod strike_source;
/// Part of a tagged paragraph underlined: the structure tree's gap is said.
pub mod tagged_underline;
/// Text-tool clicks reach a note, a field or a scan's remedy.
pub mod text_click_routes;
pub mod text_tool_click_types;
/// Ctrl+U marks the characters themselves, reads back pressed, and toggles off.
pub mod tied_underline;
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

/// **A page dragged out of one open document and into another**, through a
/// spring-loaded tab — the operator's request, end to end.
pub mod page_drag_between_documents;

pub mod tab_reorder;

pub mod panel_tab_reorder;

pub mod about;

pub mod add_text;

/// Insert a form's pages to make orphaned widgets, then register one back.
pub mod adopt_widget;

pub mod attachment_clip;

pub mod attachments;

/// A push button takes a picture, moves its caption beside it, and loses it.
pub mod button_icon;
/// A picture pasted while a push button is selected becomes its picture.
pub mod button_icon_paste;
/// A picture another program copied pastes at the pointer; the newer copy wins.
pub mod os_image_paste;
/// Ctrl+V pastes another program's picture when the clipboard holds no text.
pub mod paste_chord;
/// Text another program copied pastes as a text box at the pointer.
pub mod paste_text;
/// Every kind of form field loses its border through Properties' No border.
pub mod widget_no_border;

pub mod block_nav;
pub mod table_nav;

/// A bookmark can be written into a document that has no outline.
pub mod bookmark_add;

pub mod bookmark_dest;

pub mod bookmark_edit;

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

pub mod bookmark_move;

pub mod button_action;

pub mod chords;

pub mod comment_note;

pub mod custom_stamp;

pub mod dialog_windows;

pub mod draft_selection;

pub mod marquee_table;

pub mod settings_sun_disc;
pub mod settings_text_size;
pub mod settings_theme;

/// The keyboard reference lists every chord, and every chord names a command.
pub mod shortcuts;

pub mod stamp_collection;

pub mod stamp_dialog_reopen;

pub mod stamp_size;

pub mod stamp_size_properties;

pub mod text_annot;

pub mod text_annot_focus;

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

/// Marking a text selection — underline, strikeout, squiggly — and the
/// control correctly disabled without one.
pub mod text_markup;

pub mod text_selection;

pub mod text_tool;

pub mod theme_page;

pub mod ui_scale;

/// Several annotations, one locked, deleted by one Delete and restored by one Undo.
pub mod annot_delete_many;
/// Several annotations, one locked, dragged together and restored by one Undo.
pub mod annot_group_drag;
/// Two markups resized and turned by one grip drag each, one undo step each.
pub mod annot_group_scale;
/// Several markups, a link and a ce dimension selected and aligned as one undo step.
pub mod annot_multiselect;
/// An Align over more annotations than one undo step holds, refused with a reason.
pub mod annot_too_many;
/// Several form fields duplicated, cut and pasted, each as one undo step.
pub mod field_clip_many;
/// Several form fields deleted by one Delete as one undo step.
pub mod field_delete_many;
pub mod field_delete_panel;
/// Several form fields dragged together by any member, as one undo step.
pub mod field_group_drag;
/// Several form fields selected by Shift-click and marquee, aligned as one undo step.
pub mod field_multiselect;
/// A Shift-marquee adds form fields to the selection; a Ctrl-marquee removes them.
pub mod fieldbandmerge;
/// Arrow keys over several annotations, several form fields, or a ce dimension.
pub mod groupnudge;
/// Picking a named destination for a link from a list.
pub mod link_named;
/// Moving, resizing, copying and deleting a link, its quads following its box.
pub mod link_quads;
/// Drawing a link and repointing a selected one.
pub mod links;
/// Nudging, duplicating, re-stacking and typing the size of a markup shape.
pub mod markup_place;
pub use ui_verify_core::checks::multiselect;
/// A radio button joining a group by paste, by its group row and by rename.
pub mod radio_group;
/// Copy, Cut and Duplicate over several annotations, a page object, a drawing part.
pub mod selection_clip;
pub mod undo_redo;
/// The Undo and Redo buttons name the step they would take.
pub mod undo_tips;
pub mod widget_turn;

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
