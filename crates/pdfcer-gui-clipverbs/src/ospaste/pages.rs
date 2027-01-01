//! New PDF from Clipboard and Insert Pages from Clipboard: what another
//! program copied becomes a document of its own, or pages after the one on
//! screen.
//!
//! Contract: a picture becomes one page its natural size holding only the
//! picture; a drawing (a PDF on the clipboard) is its own first page; text is set as File ▸ Import text as pages sets it with its
//! controls untouched. A clipboard holding neither, or a picture that cannot
//! be read, is declined with the reason and nothing changes. An insert goes
//! through the same actions as Insert from file and Import text as pages, so
//! it is one undo step with their receipts. A new document is handed back made,
//! as [`Paged::NewDocument`], for the caller to open in a tab.

use super::{decline, read_pages};
use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::blank;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::opendoc::Status;
use pdfcer_gui_base::subactions::PageAction;
use pdfcer_gui_base::text::ospaste::OsPasteRefusal;
use pdfcer_gui_clipboard::clippaste::{self, Incoming, page};
use pdfcer_gui_pagedialogs::actions::importtext;
use pdfcer_gui_pagedialogs::dialogs::import_text::ImportTextDialog;
use pdfcer_model::document::Document;
use pdfcer_model::page_tree::Page;
use pdfcer_pageops::InsertPosition;

/// What a clipboard command left for its caller to do.
#[must_use]
pub enum Paged {
    /// Nothing: the command acted, or declined and said why.
    Done,
    /// Open `made` in a tab of its own, then call [`adopted`] with `kind` and
    /// `notes`. An `Err` opens as a failed document, with its reason.
    NewDocument {
        /// The clipboard content's trace token.
        kind: &'static str,
        /// The document and its pages, or why it could not be made.
        made: Box<Result<(Document, Vec<Page>), String>>,
        /// What making it had to decide, for the edit note.
        notes: Vec<String>,
    },
}

/// Whether this module owns `id`.
#[must_use]
pub fn handles(id: &str) -> bool {
    matches!(
        id,
        "file.new_from_clipboard" | "pages.insert_from_clipboard"
    )
}

/// Route one of the two commands.
pub fn dispatch(status: &Status, caps: Capabilities, id: &str, actions: &mut Vec<Action>) -> Paged {
    match id {
        "file.new_from_clipboard" => return new_document(read_pages()),
        "pages.insert_from_clipboard" => insert(status, caps, id, read_pages(), actions),
        _ => {}
    }
    Paged::Done
}

/// The clipboard as a new document, for the caller to open.
fn new_document(incoming: Incoming) -> Paged {
    let (kind, made, notes) = match incoming {
        Incoming::Image { image, .. } => (
            "image",
            blank::picture_page(&image).and_then(page::opened),
            Vec::new(),
        ),
        Incoming::Text(text) => {
            match blank::text_pages(&text, &ImportTextDialog::default_template()) {
                Ok((bytes, report)) => {
                    ("text", page::opened(bytes), importtext::judgements(&report))
                }
                Err(blank::TextPagesError::Refused(e)) => {
                    decline(
                        "refused",
                        OsPasteRefusal::PagesRefused(importtext::refusal_for(&e)),
                    );
                    return Paged::Done;
                }
                Err(blank::TextPagesError::Failed(why)) => ("text", Err(why), Vec::new()),
            }
        }
        Incoming::Pdf { bytes, .. } => ("pdf", page::opened(bytes), Vec::new()),
        other => {
            nothing(other);
            return Paged::Done;
        }
    };
    Paged::NewDocument {
        kind,
        made: Box::new(made),
        notes,
    }
}

/// Record that the document made from `kind` of clipboard content is open, and
/// put `notes` on the bar for it. Silent when `status` holds no open document,
/// which is how one that could not be made leaves it.
pub fn adopted(status: &Status, kind: &str, notes: Vec<String>) {
    if let Status::Open(doc) = status {
        let first = doc.pages.first().map(|p| p.media_box);
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed in the UI
            format!(
                "pages-from-clipboard to=new kind={kind} pages={} w={:.2} h={:.2}",
                doc.pages.len(),
                first.map_or(0.0, |m| m.width()),
                first.map_or(0.0, |m| m.height()),
            )
        });
        if !notes.is_empty() {
            pdfcer_gui_base::editdisclosure::record_notes(doc.edit_epoch, notes);
        }
    }
}

/// The clipboard as pages directly after the one on screen.
fn insert(
    status: &Status,
    caps: Capabilities,
    id: &str,
    incoming: Incoming,
    actions: &mut Vec<Action>,
) {
    if !caps.edit_content {
        pdfcer_gui_base::diag::trace(|| {
            // ui-text-exempt: diagnostic trace, never displayed.
            format!("command-declined id={id} reason=mode-cannot-edit-content")
        });
        return;
    }
    let Status::Open(doc) = status else {
        return;
    };
    let current = doc.view.page_index;
    let seq = clippaste::sequence();
    match incoming {
        Incoming::Image { image, .. } => {
            // ui-text-exempt: a file name, never displayed
            let name = format!("clipboard-page-{seq}.pdf");
            let file = blank::picture_page(&image).and_then(|bytes| page::scratch(&name, &bytes));
            insert_first_page(file, current, actions);
        }
        Incoming::Pdf { bytes, .. } => {
            // ui-text-exempt: a file name, never displayed
            let name = format!("clipboard-pdf-{seq}.pdf");
            insert_first_page(page::scratch(&name, &bytes), current, actions);
        }
        Incoming::Text(text) => {
            // ui-text-exempt: a file name, never displayed
            let name = format!("clipboard-text-{seq}.txt");
            match page::scratch(&name, text.as_bytes()) {
                Ok(path) => actions.push(ImportTextDialog::dropped(path, current)),
                Err(why) => decline("unplaceable", OsPasteRefusal::NotAPage(why)),
            }
        }
        other => nothing(other),
    }
}

/// Page 1 of the PDF at `file`, inserted after page `current`.
fn insert_first_page(
    file: Result<std::path::PathBuf, String>,
    current: usize,
    actions: &mut Vec<Action>,
) {
    match file {
        Ok(path) => actions.push(Action::Page(PageAction::InsertPagesFromFile {
            path,
            pages: vec![0],
            position: InsertPosition::After(current),
        })),
        Err(why) => decline("unplaceable", OsPasteRefusal::NotAPage(why)),
    }
}

/// A clipboard with no picture or text to make pages from.
fn nothing(incoming: Incoming) {
    match incoming {
        Incoming::Unreadable(why) => decline("unreadable", OsPasteRefusal::Unreadable(why)),
        _ => decline("nothing", OsPasteRefusal::NothingForPages),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_owns_the_two_commands_and_no_paste() {
        assert!(handles("file.new_from_clipboard"));
        assert!(handles("pages.insert_from_clipboard"));
        assert!(!handles("edit.paste"));
    }
}
