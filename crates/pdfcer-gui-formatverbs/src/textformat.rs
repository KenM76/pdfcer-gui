//! # `textformat` — Bold, Italic, the two drawn lines, and
//! paragraph alignment
//!
//! Every id here acts on *the text the
//! operator means*, resolved in this order:
//!
//! 1. **Inside a draft on existing text**: the selected characters; else the
//!    word the caret is inside; else the caret itself, which records a pending
//!    style for what is typed next (`pdfcer_gui_textedit::typing`). A draft with
//!    edits is committed first; a draft on one run reopens on the same
//!    selection once the restyle lands (`pdfcer_gui_textedit::restyled`).
//! 2. **A live text sweep**: exactly the swept characters.
//! 3. **A selected text object**: its whole runs.
//!
//! Bold and Italic are toggles: an axis read as absent is asked on, one read
//! as present (a bold face or a synthesised stroke or slant) is asked off,
//! and the engine's style ladder decides how (`StyleTarget`).
//!
//! Alignment acts on whole paragraphs: the caret's, or every one the sweep or
//! object touches.

use pdfcer_core::text_edit::{BlockAlignment, TextPosition};

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::editactions::StyleChange;
use pdfcer_gui_base::opendoc::{OpenDoc, Status};
use pdfcer_gui_base::text::status::TextStyleRefusal;
use pdfcer_gui_base::textverbs::{Decoration, TextAction};
use pdfcer_gui_statusbar::decline;
use pdfcer_gui_textedit::weight::{self, Axis};
use pdfcer_gui_textedit::{Anchor, Draft, typing};

/// Whether this file owns `id`.
#[must_use]
pub fn handles(id: &str) -> bool {
    // ui-text-exempt: registered command ids, never displayed.
    matches!(
        id,
        "format.bold"
            | "format.italic"
            | "format.underline"
            | "format.strikethrough"
            | "format.align_left"
            | "format.align_centre"
            | "format.align_right"
            | "format.align_justify"
    )
}

/// The alignment an `format.align_*` id names.
fn alignment_of(id: &str) -> Option<BlockAlignment> {
    // ui-text-exempt: registered command ids, never displayed.
    match id {
        "format.align_left" => Some(BlockAlignment::Left),
        "format.align_centre" => Some(BlockAlignment::Center),
        "format.align_right" => Some(BlockAlignment::Right),
        "format.align_justify" => Some(BlockAlignment::Justified),
        _ => None,
    }
}

/// The command id as a `'static` key for the pending-style record.
fn command_key(id: &str) -> &'static str {
    // ui-text-exempt: registered command ids, never displayed.
    match id {
        "format.bold" => "format.bold",
        "format.italic" => "format.italic",
        "format.underline" => "format.underline",
        _ => "format.strikethrough",
    }
}

/// What a press acts on.
enum Target {
    /// A character range, with the draft to close first if it came from one.
    Range {
        page: usize,
        from: TextPosition,
        to: TextPosition,
        expected: String,
        draft: bool,
    },
    /// The caret of a draft on run `run`, with no range: a pending style.
    Caret { draft: Draft, run: usize },
    /// Whole runs of a selected text object.
    Runs { page: usize, runs: Vec<usize> },
}

/// Route one of this file's commands.
pub fn dispatch(status: &Status, ctx: &egui::Context, id: &str, actions: &mut Vec<Action>) {
    let Status::Open(doc) = status else {
        return;
    };
    if let Some(alignment) = alignment_of(id) {
        align(ctx, doc, alignment, actions);
        return;
    }
    let target = match target(ctx, doc) {
        Ok(target) => target,
        Err(why) => return refuse(id, why),
    };
    let decoration = match id {
        "format.underline" => Some(Decoration::Underline),
        "format.strikethrough" => Some(Decoration::Strikethrough),
        _ => None,
    };
    let pending = match decoration {
        Some(kind) => typing::Pending::Decorate(kind),
        None => typing::Pending::Style(toggle(id, read_weight(ctx, doc, &target))),
    };
    match target {
        Target::Range {
            page,
            from,
            to,
            expected,
            draft,
        } => {
            if draft {
                keep_open(ctx, doc);
                pdfcer_gui_textedit::settle(ctx, actions);
            }
            actions.push(Action::Text(match pending {
                typing::Pending::Style(change) => TextAction::SpanStyle {
                    page,
                    from,
                    to,
                    expected,
                    change,
                },
                typing::Pending::Decorate(kind) => TextAction::Decorate {
                    page,
                    from,
                    to,
                    expected,
                    kind,
                },
            }));
        }
        Target::Caret { draft, .. } => {
            let set = typing::toggle(ctx, draft.caret, command_key(id), pending);
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("text-typing-style id={id} at={} set={set}", draft.caret)
            });
        }
        Target::Runs { page, runs } => press_runs(doc, id, page, runs, pending, actions),
    }
}

/// Apply a press to whole `runs` of `page`; a decoration needs their text.
fn press_runs(
    doc: &OpenDoc,
    id: &str,
    page: usize,
    runs: Vec<usize>,
    pending: typing::Pending,
    actions: &mut Vec<Action>,
) {
    match pending {
        typing::Pending::Style(change) => actions.push(Action::TextStyle { page, runs, change }),
        typing::Pending::Decorate(kind) => {
            if let Some((from, to, expected)) = whole_runs(doc, page, &runs) {
                actions.push(Action::Text(TextAction::Decorate {
                    page,
                    from,
                    to,
                    expected,
                    kind,
                }));
            } else {
                refuse(id, TextStyleRefusal::NoRun);
            }
        }
    }
}

/// Apply `change` to the text the operator means, resolved as a Bold press
/// is (module header). A caret with no range or word records it for what is
/// typed next. A face picked from a file, a render mode and a run width act
/// on whole runs and do not come here.
pub fn restyle(ctx: &egui::Context, doc: &OpenDoc, change: StyleChange, actions: &mut Vec<Action>) {
    match target(ctx, doc) {
        Ok(target) => restyle_target(ctx, doc, target, change, actions),
        Err(why) => refuse("format.restyle", why),
    }
}

/// The Properties text section's restyle: it runs through the Format verb.
pub const TEXT_HOST: pdfcer_gui_textedit::props::text::Host =
    pdfcer_gui_textedit::props::text::Host { restyle_or_runs };

/// [`restyle`] when a draft or a live sweep says which characters are meant,
/// else `change` on `runs` of `page`, the whole runs the caller shows.
pub fn restyle_or_runs(
    ctx: &egui::Context,
    doc: &OpenDoc,
    page: usize,
    runs: &[usize],
    change: StyleChange,
    actions: &mut Vec<Action>,
) {
    let swept = doc
        .text_selection
        .as_ref()
        .is_some_and(|s| s.live(doc.edit_epoch) && !s.is_empty());
    if pdfcer_gui_textedit::read(ctx).is_some() || swept {
        restyle(ctx, doc, change, actions);
    } else {
        actions.push(Action::TextStyle {
            page,
            runs: runs.to_vec(),
            change,
        });
    }
}

/// Push `change` for `target`.
fn restyle_target(
    ctx: &egui::Context,
    doc: &OpenDoc,
    target: Target,
    change: StyleChange,
    actions: &mut Vec<Action>,
) {
    match target {
        Target::Range {
            page,
            from,
            to,
            expected,
            draft,
        } => {
            if draft {
                keep_open(ctx, doc);
                pdfcer_gui_textedit::settle(ctx, actions);
            }
            actions.push(Action::Text(TextAction::SpanStyle {
                page,
                from,
                to,
                expected,
                change,
            }));
        }
        Target::Caret { draft, .. } => {
            let key = pending_key(&change);
            typing::set(ctx, draft.caret, key, typing::Pending::Style(change));
            pdfcer_gui_base::diag::trace(|| {
                // ui-text-exempt: diagnostic trace, never displayed.
                format!("text-typing-style id={key} at={} set=true", draft.caret)
            });
        }
        Target::Runs { page, runs } => actions.push(Action::TextStyle { page, runs, change }),
    }
}

/// Reopen the draft on its selection once the restyle closing it has landed.
fn keep_open(ctx: &egui::Context, doc: &OpenDoc) {
    if let Some(draft) = pdfcer_gui_textedit::read(ctx) {
        pdfcer_gui_textedit::restyled::arm(ctx, doc, &draft);
    }
}

/// The command a pending `change` is keyed under, so a second size replaces
/// the first rather than stacking.
fn pending_key(change: &StyleChange) -> &'static str {
    // ui-text-exempt: registered command ids, never displayed.
    match change {
        StyleChange::Size(_) => "format.font_size",
        StyleChange::Fill(_) => "format.font_colour",
        StyleChange::Weight { bold: Some(_), .. } => "format.bold",
        StyleChange::Weight { .. } => "format.italic",
        _ => "format.font",
    }
}

/// The characters, word, caret or runs a press acts on.
fn target(ctx: &egui::Context, doc: &OpenDoc) -> Result<Target, TextStyleRefusal> {
    if let Some(draft) = pdfcer_gui_textedit::read(ctx) {
        let run = match &draft.anchor {
            Anchor::Run { run, .. } => *run,
            Anchor::Block {
                original, places, ..
            } => return paragraph_target(doc, &draft, original, places),
            _ => return Err(TextStyleRefusal::NewText),
        };
        let chosen = pdfcer_gui_textedit::caret::range(draft.mark, draft.caret)
            .or_else(|| word_around(&draft.text, draft.caret));
        let Some((a, b)) = chosen else {
            return Ok(Target::Caret { draft, run });
        };
        let (ba, bb) = (byte_of(&draft.text, a), byte_of(&draft.text, b));
        return Ok(Target::Range {
            page: draft.page,
            from: TextPosition::new(run, ba),
            to: TextPosition::new(run, bb),
            expected: draft.text[ba..bb].to_owned(),
            draft: true,
        });
    }
    if let Some(selection) = doc
        .text_selection
        .as_ref()
        .filter(|s| s.live(doc.edit_epoch) && !s.is_empty())
    {
        let (from, to) =
            pdfcer_gui_base::textselection::ordered(selection.anchor(), selection.focus());
        return Ok(Target::Range {
            page: selection.page,
            from,
            to,
            expected: selection.text.clone(),
            draft: false,
        });
    }
    pdfcer_gui_textedit::operand::resolve(doc)
        .map(|operand| Target::Runs {
            page: operand.page,
            runs: operand.runs,
        })
        .ok_or(TextStyleRefusal::NoRun)
}

/// The range or word at the caret of an opened paragraph, mapped from the
/// paragraph's text to the page; refused once its text has been changed,
/// since the changed characters are not on the page yet.
fn paragraph_target(
    doc: &OpenDoc,
    draft: &Draft,
    original: &str,
    places: &[pdfcer_gui_textedit::promote::Place],
) -> Result<Target, TextStyleRefusal> {
    if draft.text != original {
        return Err(TextStyleRefusal::ParagraphEdited);
    }
    let (a, b) = pdfcer_gui_textedit::caret::range(draft.mark, draft.caret)
        .or_else(|| word_around(&draft.text, draft.caret))
        .ok_or(TextStyleRefusal::ParagraphNeedsRange)?;
    let (ba, bb) = (byte_of(&draft.text, a), byte_of(&draft.text, b));
    let from =
        pdfcer_gui_textedit::promote::position(places, ba, false).ok_or(TextStyleRefusal::NoRun)?;
    let to =
        pdfcer_gui_textedit::promote::position(places, bb, true).ok_or(TextStyleRefusal::NoRun)?;
    let expected = span_text(doc, draft.page, from, to).ok_or(TextStyleRefusal::NoRun)?;
    Ok(Target::Range {
        page: draft.page,
        from,
        to,
        expected,
        draft: true,
    })
}

/// The word the caret is strictly inside, as character indices.
fn word_around(text: &str, caret: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let word = |i: usize| chars.get(i).is_some_and(|c| c.is_alphanumeric());
    if caret == 0 || !word(caret - 1) || !word(caret) {
        return None;
    }
    let mut start = caret;
    while start > 0 && word(start - 1) {
        start -= 1;
    }
    let mut end = caret;
    while word(end) {
        end += 1;
    }
    Some((start, end))
}

/// The byte offset of character `chars` in `text`.
fn byte_of(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(b, _)| b)
}

/// The weight of the text a press acts on: what every letter of a range or
/// of the runs shares, so a mixed selection is turned on, or the letter
/// before a caret.
fn read_weight(ctx: &egui::Context, doc: &OpenDoc, target: &Target) -> Option<weight::Weight> {
    let _ = ctx;
    match target {
        Target::Range { page, from, to, .. } => weight::across(doc, *page, *from, *to),
        Target::Caret { draft, run } => {
            let before = draft.caret.saturating_sub(1);
            weight::at(
                doc,
                draft.page,
                TextPosition::new(*run, byte_of(&draft.text, before)),
            )
        }
        Target::Runs { page, runs } => runs
            .iter()
            .filter_map(|&run| {
                let whole = (
                    TextPosition::new(run, 0),
                    TextPosition::new(run, usize::MAX),
                );
                weight::across(doc, *page, whole.0, whole.1)
            })
            .reduce(weight::shared),
    }
}

/// What a Bold or Italic press changes, given what the text carries now:
/// the pressed axis flipped, the other kept.
fn toggle(id: &str, weight: Option<weight::Weight>) -> StyleChange {
    let (bold, italic) = weight.map_or((Axis::Absent, Axis::Absent), |w| (w.bold, w.italic));
    if id == "format.bold" {
        StyleChange::Weight {
            bold: Some(!bold.present()),
            italic: None,
        }
    } else {
        StyleChange::Weight {
            bold: None,
            italic: Some(!italic.present()),
        }
    }
}

/// The whole of `runs` as one character range, with the text it reads.
fn whole_runs(
    doc: &OpenDoc,
    page: usize,
    runs: &[usize],
) -> Option<(TextPosition, TextPosition, String)> {
    let (first, last) = (*runs.iter().min()?, *runs.iter().max()?);
    let end = doc.provenance_page_text(page)?.runs.get(last)?.text.len();
    let from = TextPosition::new(first, 0);
    let to = TextPosition::new(last, end);
    Some((from, to, span_text(doc, page, from, to)?))
}

/// The page's text from `from` to `to`, as a selection there would read it.
fn span_text(doc: &OpenDoc, page: usize, from: TextPosition, to: TextPosition) -> Option<String> {
    let text = doc.provenance_page_text(page)?;
    let ctx = pdfcer_gui_canvas::textsel::PageContext::new(
        &text,
        doc.pages.get(page)?,
        page,
        doc.edit_epoch,
    );
    Some(pdfcer_gui_canvas::textsel::span(&ctx, from, to)?.text)
}

/// Align the caret's paragraph, or every paragraph the selection touches.
fn align(ctx: &egui::Context, doc: &OpenDoc, alignment: BlockAlignment, actions: &mut Vec<Action>) {
    use pdfcer_gui_base::text::textedit::ReflowRefusal;
    let (page, runs, draft) = match pdfcer_gui_textedit::read(ctx) {
        Some(Draft {
            anchor: Anchor::Run { run, .. } | Anchor::Block { run, .. },
            page,
            ..
        }) => (page, vec![run], true),
        Some(_) => return refuse("format.align", TextStyleRefusal::NewText),
        None => {
            let live = doc
                .text_selection
                .as_ref()
                .filter(|s| s.live(doc.edit_epoch) && !s.is_empty());
            match live {
                Some(selection) => (selection.page, selection.runs(doc.edit_epoch), false),
                None => match pdfcer_gui_textedit::operand::resolve(doc) {
                    Some(operand) => (operand.page, operand.runs, false),
                    None => {
                        decline::record_reflow(ReflowRefusal::NeedsCaret);
                        return;
                    }
                },
            }
        }
    };
    let blocks = pdfcer_gui_textedit::reflow::blocks_of_runs(doc, page, &runs);
    if blocks.is_empty() {
        decline::record_reflow(ReflowRefusal::NoBlock);
        return;
    }
    if draft {
        pdfcer_gui_textedit::settle(ctx, actions);
    }
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("text-align-resolved page={page} alignment={alignment:?} blocks={blocks:?}")
    });
    actions.push(Action::Text(TextAction::Align {
        page,
        blocks,
        alignment,
    }));
}

/// Say why on the bar and in the trace; change nothing.
fn refuse(id: &str, why: TextStyleRefusal) {
    decline::record_text_style(why.clone());
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed.
        format!("text-style-declined id={id} why={why:?}")
    });
}
