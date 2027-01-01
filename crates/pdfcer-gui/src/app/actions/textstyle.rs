//! # `app::actions::textstyle` — the application's side of the restyle verbs
//!
//! The verbs live in `pdfcer_gui_textedit::textstyle`, reached through a
//! [`StyleDoc`] over the open document. This module supplies the [`HOST`] that
//! handle carries: the edit funnel, the decline recorder, the text selection
//! resolver and the font-file picker.
//!
//! Design and rationale: `docs/modules/pdfcer-gui-textedit/textstyle.md`.

use pdfcer_core::text_edit::TextPosition;
pub use pdfcer_gui_textedit::textstyle::host::{Host, Refused, Scope, StyleDoc};
pub use pdfcer_gui_textedit::textstyle::{
    StyleChange, apply, donor, paragraphs, reflow, reflow_refusal, refusal_of, rung_token, span,
};

use crate::app::state::OpenDoc;
use pdfcer_gui_base::textselection::TextSelection;
use pdfcer_gui_canvas::textsel::{self, PageContext};

/// What every restyle runs against.
pub(crate) const HOST: Host = Host {
    funnel: super::funnel::funnel(),
    select_span,
    reselect,
    pick_font_file,
};

/// The open document as a restyle sees it.
pub(crate) fn style_doc(doc: &mut OpenDoc) -> StyleDoc<'_> {
    StyleDoc::new(doc, HOST)
}

impl crate::app::unlock::Refusal for Refused {
    fn encrypted(&self) -> bool {
        match self {
            Self::Format(error) => crate::app::unlock::Refusal::encrypted(error),
            Self::Reflow(error) => crate::app::unlock::Refusal::encrypted(error),
        }
    }
}

fn select_span(
    doc: &OpenDoc,
    page: usize,
    from: TextPosition,
    to: TextPosition,
) -> Option<TextSelection> {
    let text = doc.provenance_page_text(page)?;
    let ctx = PageContext::new(&text, doc.pages.get(page)?, page, doc.edit_epoch);
    textsel::span(&ctx, from, to)
}

fn reselect(doc: &OpenDoc, page: usize, previous: &TextSelection) -> Option<TextSelection> {
    let text = doc.page_text()?;
    let ctx = PageContext::new(&text, doc.pages.get(page)?, page, doc.edit_epoch);
    textsel::reresolve(&ctx, previous)
}

fn pick_font_file() -> Option<std::path::PathBuf> {
    match crate::app::files::pick_font_file() {
        crate::app::files::Picked::Path(path) => Some(path),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
