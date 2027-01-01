//! The text checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

pub mod add_text;
/// The text pen's CMYK and opacity reaching the saved run.
pub mod add_text_ink_scripted;
pub mod chords;
pub mod clipboard_text;
/// Off-screen driving of the run's own `--pdf` through the scripted pointer.
pub mod ctxdrive;
/// Double-clicking a text box edits the text (O70).
pub mod double_click_text;
pub mod double_click_text_scripted;
/// Arrow keys in a text draft move neither focus nor the page.
pub mod draft_arrows;
/// Undo, redo, word delete, Tab, paste, select-all and save inside a draft.
pub mod draft_keys;
/// A paragraph of two looks opens whole and keeps both through an edit.
pub mod draft_mixed;
pub mod draft_mixed_ink;
/// A paragraph re-opens as one draft and keeps its hand breaks.
pub mod draft_paragraph;
pub mod draft_selection;
pub mod enter_newline;
/// Enter in a paragraph on the page breaks it.
pub mod enter_paragraph;
/// **Escape on a text draft WRITES it, and `Ctrl+Z` takes it back** —
/// `OPERATOR_REQUESTS.md` O223.
pub mod escape_commits_text;
pub mod escape_finishes_a_run;
pub mod find_bar;
pub mod find_options;
/// A paragraph's hand breaks are read from pdfcer's marks, or the guess is disclosed.
pub mod hand_breaks;
pub mod ime;
/// A field's alignment chosen, then handed back to what the form states.
pub mod inherited_alignment;
/// Mark an insertion with a caret from Markup.
pub mod insert_text;
/// Line spacing and paragraph width from the ribbon, Properties and the text pen.
pub mod line_spacing;
pub mod marquee_table;
pub mod move_line_of_text;
/// **Arming another tool writes the text draft** — `OPERATOR_REQUESTS.md`
/// O222.
pub mod navigate_commits_text;
/// One paragraph sent back to lines: its neighbour still opens whole.
pub mod paragraph_here;
/// Edge keys and multi-line paste open a line's paragraph; recognised Enter declines.
pub mod paragraph_joins;
pub mod paragraph_on_drawing;
/// One click selects a paragraph drawn from several text objects.
pub mod paragraph_pick;
/// A four-click burst on a line takes its paragraph.
pub mod paragraph_select;
/// Paragraphs switched off: a click in a paragraph opens one line.
pub mod paragraphs_off;
/// Paragraphs switched off for one page: the next page still opens them.
pub mod paragraphs_page;
/// Text another program copied pastes as a text box at the pointer.
pub mod paste_text;
pub mod reflow;
/// An open paragraph's width handle, dragged in: the paragraph gains lines.
pub mod reflow_width;
/// The Find bar's Replace and Replace all, and Replace all as one undo.
pub mod replace_all;
/// Propose replacement words for selected text from Markup.
pub mod replace_text;
pub mod replaceimage;
pub mod rich_copy;
pub mod rich_fill;
/// One text object split into one per line, and a split the engine refuses.
pub mod split_lines;
pub mod tab_glyphs;
pub mod text_box;
/// A markup text box is typed on the page.
pub mod text_box_live;
pub mod text_chunks;
/// Text-tool clicks reach a note, a field or a scan's remedy.
pub mod text_click_routes;
/// **The text-editing round trip** — `DEFECTS.md` D4b: the edit reaches the
/// bytes and the text the operator did not touch does not move.
pub mod text_edit;
/// The operator's own report, driven: Edit text on a real CAD sheet, aimed
/// where the engine says text is.
pub mod text_edit_real;
/// A clicked text object's opacity, read, set and saved.
pub mod text_opacity_scripted;
pub mod text_selection;
pub mod text_tool;
pub mod text_tool_click_types;
pub mod word_styles;
