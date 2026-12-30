//! The canvas's context-menu ids and the conditions its menus correct per
//! right-click. The menu document (`shell::menus::built_in`) names them, so
//! a typo in either place is a compile error rather than a silent missing menu.

/// Right-click on the page, over an object.
///
/// The **selection** menu of `RIBBON_IA.md` §5.8: act on what is selected.
pub const CANVAS_OBJECT: &str = "canvas.object";

/// Right-click on the page, over nothing.
///
/// The **view** menu: with no object under the pointer there is nothing to
/// act *on*, so the menu is about how the page is shown.
pub const CANVAS_EMPTY: &str = "canvas.empty";

/// **Reading, over a picture** — `OPERATOR_REQUESTS.md` O71.
pub const CANVAS_READ_OBJECT: &str = "canvas.read-object";

/// Right-click on the page **with a caret placed in existing text**.
pub const CANVAS_TEXT: &str = "canvas.text";

/// Right-click on the page **over a form field**.
pub const CANVAS_FIELD: &str = "canvas.field";

/// Right-click on the page **over a selected markup shape**.
pub const CANVAS_MARKUP: &str = "canvas.markup";

/// Right-click on the page **over a selected ce dimension**. Its own menu, not
/// the markup one: a ce dimension reaches a different verb family (R8b rule
/// 15), so the markup rows — node edits, flatten, the markup clipboard — do not
/// apply to it.
pub const CANVAS_DIMENSION: &str = "canvas.dimension";

/// Right-click on the page **inside the snapshot box**.
pub const CANVAS_SNAPSHOT: &str = "canvas.snapshot";

/// **The right-click landed on a segment of a shape that can take a new
/// point** — the `visible_when` of `markup.add_node`.
pub const NODE_INSERT_OFFERED: &str = "markup.node_insert_offered";

/// **…and inserting there would actually be allowed** — the `enabled_when` of
/// `markup.add_node`, carried on the command rather than on the item because
/// `Item` has no enablement field and enablement is the registry's.
///
/// The gap between this and [`NODE_INSERT_OFFERED`] is the greyed row: drawn,
/// unpressable, explaining itself on hover. R9.
pub const NODE_INSERTABLE: &str = "markup.node_insertable";

/// **The right-click landed on an existing point** — the `visible_when` of
/// `markup.remove_node`. [`NODE_INSERT_OFFERED`]'s twin; see it for why these
/// live here and not in `PdfcerApp::conditions`.
pub const NODE_REMOVE_OFFERED: &str = "markup.node_remove_offered";

/// **…and removing it would not breach the shape's vertex floor** — the
/// `enabled_when` of `markup.remove_node`.
pub const NODE_REMOVABLE: &str = "markup.node_removable";

/// **The engine would remove the right-clicked stroke of a freehand mark** —
/// the `visible_when` of `markup.remove_stroke`.
pub const STROKE_REMOVE_OFFERED: &str = "markup.stroke_remove_offered";

/// **The engine would burn the right-clicked markup into its page** — the
/// `visible_when` of `markup.flatten`, asked from
/// `EditSession::annotation_flatten_refusals` when the menu opens.
pub const FLATTEN_OFFERED: &str = "markup.flatten_offered";

/// The selection is one circular ce dimension showing its radius: the
/// `visible_when` and `enabled_when` of `format.dimension_diameter`.
pub const DIMENSION_DIAMETER_OFFERED: &str = "dimension.diameter_offered";

/// The selection is one circular ce dimension showing its diameter: the
/// `visible_when` and `enabled_when` of `format.dimension_radius`.
pub const DIMENSION_RADIUS_OFFERED: &str = "dimension.radius_offered";

/// The selection is one closed perimeter ce dimension showing its perimeter:
/// the `visible_when` and `enabled_when` of `format.dimension_area`.
pub const DIMENSION_AREA_OFFERED: &str = "dimension.area_offered";

/// The selection is one closed perimeter ce dimension showing its area: the
/// `visible_when` and `enabled_when` of `format.dimension_perimeter`.
pub const DIMENSION_PERIMETER_OFFERED: &str = "dimension.perimeter_offered";

/// **The right-click landed on one line of a MULTI-LINE text object** — the
/// `visible_when` of `format.select_text_line`, and its `enabled_when` too.
pub const RUN_SELECT_OFFERED: &str = "canvas.run_select_offered";

/// **The selection is two or more runs of one page text object** — the
/// `visible_when` of `format.merge_text_runs` on the canvas menu. Published by
/// `PdfcerApp::conditions` and corrected per right-click by
/// [`crate::canvas::menus`], both from [`crate::canvas::runmerge::operand`].
pub const TEXT_MERGE_OFFERED: &str = "selection.text_merge_offered";

/// **The engine's preflight would merge those runs** — the command's
/// `enabled_when`. Offered but not allowed is drawn greyed (R9), because the
/// operator can change the selection and try again.
pub const TEXT_MERGE_ALLOWED: &str = "selection.text_merge_allowed";

/// **The selection is one page text object of two or more lines** — the
/// `visible_when` of `format.split_text_lines` on the canvas menu, from
/// [`crate::canvas::runsplit::operand`], parked per right-click like
/// [`TEXT_MERGE_OFFERED`].
pub const TEXT_SPLIT_OFFERED: &str = "selection.text_split_offered";

/// **No line of that object inherits its position** — the command's
/// `enabled_when`. The rest of the engine's refusals need the content stream,
/// which the object model does not carry, so they reach the status line on
/// the press instead.
pub const TEXT_SPLIT_ALLOWED: &str = "selection.text_split_allowed";

/// **The selection can be moved to a layer** — `format.move_to_layer`'s
/// `enabled_when` and its canvas-menu `shown_when`. Published by
/// `PdfcerApp::conditions` and corrected per right-click by
/// [`crate::canvas::menus`], both from
/// `pdfcer_gui_layers::actions::layerassign::offered`.
pub const LAYER_ASSIGNABLE: &str = "selection.layer_assignable";

/// **Pictures are selected that Format ▸ Make pictures smaller can
/// rewrite**, in a mode that edits content: one or many, on the canvas or
/// in the Objects panel (`app::dispatch::shrinkimages::shrinkable_images`).
pub const IMAGES_SHRINKABLE: &str = "selection.images_shrinkable";
