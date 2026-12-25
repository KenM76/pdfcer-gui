//! The fonts checks. The shared drive helpers and the `Check` contract are
//! re-exported from `ui-verify-core`, so a check reaches them as siblings.

pub use ui_verify_core::checks::*;

/// **O89's object route** — the colour control on the text you CLICKED,
/// where `font_group` asserts only the sentence telling you to sweep.
pub mod colour_clicked_text;
/// **Font file…** — restyle swept text into a face from a file on disk,
/// embedding the subset it needs; asserted on the trace and the pixels.
pub mod font_file_face;
pub mod font_group;
/// **The same two surfaces as `font_group`, on the document the operator
/// names** — his SolidWorks drawing rather than a committed fixture.
pub mod font_group_real;
/// A letter no page font has is typed in a face from the font folders.
pub mod installed_letter;
/// A caret on a line the engine will not edit in place says so on landing.
pub mod landing_refusal;
pub mod merge_runs;
/// An edit reads the page model from the edit session, not a second decomposition.
pub mod one_decompose;
pub mod os_fonts_setting;
pub mod properties_restyle_word;
pub mod reface_commit;
/// **The chooser offers a face the document does not contain** —
/// `pdfcer-core` v0.15.0's standard-14 authoring, reached from a font list.
pub mod refused_character_face;
/// Every refused key is named, with one click to a face that has them.
pub mod refused_keys;
/// Ctrl+B on the second copy of a repeated word bolds that copy.
pub mod repeated_word;
/// **O310** — a restyle of a many-run text object keeps the window painting
/// and is one undo entry.
pub mod restyle_keeps_painting;
pub mod restyle_text;
pub mod rotated_text;
pub mod run_width;
/// **O309** — CAD text set `1 Tf` under a scaled matrix reads and takes its
/// drawn size.
pub mod scaled_text_size;
pub mod small_text;
/// A line written one letter per show operator edits as one run.
pub mod spanned_edit;
pub mod std14_face;
/// A font file offered for Bold or Italic is bound and embedded.
pub mod style_donor;
/// Ctrl+B and Ctrl+I pressed again take their style off.
pub mod style_off;
/// Text made bold by a stroke shows Bold pressed, and Ctrl+B takes it off.
pub mod synthetic_bold;
/// **A draft on existing page text is drawn in that text's own font** — O247.
pub mod text_in_own_font;
pub mod text_render_mode;
pub mod text_spacing;
/// Text holding a letter its font draws two ways still edits around it.
pub mod two_codes;
/// **A refusal an operator can read** — `OPERATOR_REQUESTS.md` O140, driven
/// on the file he reported it on.
pub mod typo_refusal;
/// The Content band's word gap re-extracts the page.
pub mod word_gap_band;
pub mod word_line_edit;
/// A refused text edit offers the way the engine can make it.
pub mod workaround_offer;
