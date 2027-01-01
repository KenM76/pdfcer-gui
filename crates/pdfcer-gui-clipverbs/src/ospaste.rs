//! Pasting what another program copied: a picture becomes page content at
//! the pointer, and text becomes a text box whose top-left corner is the
//! pointer.
//!
//! Contract: [`newer`] decides whether the paste reads the OS clipboard at
//! all (no pdfcer clip, or one older than the clipboard's last write);
//! [`paste`] places what it read as one undoable edit. A picture lands at its
//! natural size, centred on the pointer (or the view centre), kept wholly on
//! the page; a mode that only authors markup places it as a stamp, as does
//! [`paste_stamp`] in any mode that authors markup. With a push button
//! selected in a mode that edits content, the picture becomes the button's
//! icon instead. A drawing (a PDF another copy placed) lands its crop box's
//! size: drawn into the page's content in a mode that edits content, as a
//! stamp in one that only authors markup and from [`paste_stamp`]. An SVG
//! or metafile drawing lands at its natural size by the same rule, placed
//! the way Insert ▸ Picture places one.
//! Text becomes page text in
//! a mode that edits content and a
//! `/FreeText` comment in one that only authors markup;
//! `clippaste::textbox` holds the geometry.

use pdfcer_gui_base::appaction::Action;
use pdfcer_gui_base::modecapability::Capabilities;
use pdfcer_gui_base::opendoc::Status;
use pdfcer_gui_base::text::clipboard::ModeRefusal;
use pdfcer_gui_base::text::ospaste::OsPasteRefusal;
use pdfcer_gui_clipboard::clippaste::{self, Incoming, textbox};
use pdfcer_import::image_import::ImportedImage;
use pdfcer_model::page_tree::Rect;

/// New PDF from Clipboard and Insert Pages from Clipboard.
pub mod pages;

/// What the OS clipboard holds, when it is the content a paste should take.
#[must_use]
pub fn newer(ctx: &egui::Context, has_clip: bool) -> Option<Incoming> {
    if has_clip && !pdfcer_gui_objectclip::clipseq::changed(ctx) {
        return None;
    }
    match read() {
        Incoming::Nothing if !has_clip => None,
        incoming => Some(incoming),
    }
}

/// The OS clipboard; under test or `test-hooks`, what `tests_fake` set (nothing
/// by default), so no unit test reads the machine's real clipboard.
fn read() -> Incoming {
    #[cfg(any(test, feature = "test-hooks"))]
    return tests_fake::take();
    #[cfg(not(any(test, feature = "test-hooks")))]
    clippaste::read()
}

/// [`read`] for a route that makes pages, which takes no SVG or metafile.
fn read_pages() -> Incoming {
    #[cfg(any(test, feature = "test-hooks"))]
    return tests_fake::take();
    #[cfg(not(any(test, feature = "test-hooks")))]
    clippaste::read_pages()
}

/// Paste `incoming` onto the page under the pointer, or the viewed page.
pub fn paste(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    incoming: Incoming,
    actions: &mut Vec<Action>,
) {
    match incoming {
        Incoming::Image { image, format } => {
            picture(status, caps, ctx, id, *image, format, actions)
        }
        Incoming::Pdf { bytes, size_pt } => {
            drawing(status, caps, ctx, id, (&bytes, size_pt), false, actions);
        }
        Incoming::Vector { picture, format } => {
            vector(status, caps, ctx, id, (*picture, format), false, actions);
        }
        Incoming::Text(text) => words(status, caps, ctx, id, &text, actions),
        Incoming::Unreadable(why) => decline("unreadable", OsPasteRefusal::Unreadable(why)),
        Incoming::Nothing => decline("nothing", OsPasteRefusal::Nothing),
    }
}

/// An SVG or metafile drawing at its natural size, centred on the pointer or
/// the view: placed as content where the mode edits content and `as_stamp`
/// is false, else as a stamp.
fn vector(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    (picture, format): (pdfcer_gui_base::picture::Picture, &str),
    as_stamp: bool,
    actions: &mut Vec<Action>,
) {
    let as_content = caps.edit_content && !as_stamp;
    if !as_content && !caps.author_markup {
        return refuse(id, ModeRefusal::PasteDrawing);
    }
    let Some((page, at, crop)) = target(status, ctx) else {
        return;
    };
    let rect = clippaste::rect_at(at, picture.natural_size_pt(), crop);
    let image = std::sync::Arc::new(picture);
    if as_content {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        let what = format!("kind=vector format={format} as=content");
        pasted(&what, page, rect);
        actions.push(Action::InsertImage {
            page,
            rect,
            fit: pdfcer_import::image_author::ImageFit::Contain,
            image,
        });
        return;
    }
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    pasted(&format!("kind=vector format={format} as=stamp"), page, rect);
    actions.push(Action::StampPicture { page, rect, image });
}

fn target(status: &Status, ctx: &egui::Context) -> Option<(usize, (f64, f64), Rect)> {
    target_at(status, ctx, ctx.pointer_latest_pos())
}

/// The page to place on, the point on it, and its crop box, for window point
/// `at`: its page and position, else the viewed page's centre.
pub fn target_at(
    status: &Status,
    ctx: &egui::Context,
    at: Option<egui::Pos2>,
) -> Option<(usize, (f64, f64), Rect)> {
    let Status::Open(doc) = status else {
        return None;
    };
    let frame = pdfcer_gui_canvas::zoom::last_frame(ctx);
    let page = frame.as_ref().map_or(doc.view.page_index, |f| f.page);
    let sheet = doc.pages.get(page)?;
    let at = frame
        .and_then(|f| {
            let canvas = f
                .map
                .to_page(pdfcer_gui_canvas::zoom::held_screen_point(at, &f));
            pdfcer_gui_base::viewer::canvas_to_pdf_space(canvas, sheet)
        })
        .map_or_else(
            || {
                let b = sheet.crop_box;
                ((b.llx + b.urx) / 2.0, (b.lly + b.ury) / 2.0)
            },
            pdfcer_gui_foundation::pagespace::PagePt::tuple,
        );
    Some((page, at, sheet.crop_box))
}

fn picture(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    image: ImportedImage,
    format: &str,
    actions: &mut Vec<Action>,
) {
    if !caps.edit_content && !caps.author_markup {
        return refuse(id, ModeRefusal::PastePicture);
    }
    let Some((page, at, crop)) = target(status, ctx) else {
        return;
    };
    let rect = clippaste::rect_at(at, image.natural_size_pt(), crop);
    if !caps.edit_content {
        return stamp(page, rect, image, format, actions);
    }
    if let Some((field, widget)) = selected_push_button(status) {
        return button_icon(field, widget, &image, format, actions);
    }
    pasted(
        &format!(
            "kind=image format={format} as=content image={}", // ui-text-exempt: diagnostic trace
            pdfcer_gui_base::picture::samples_route(&image)
        ),
        page,
        rect,
    );
    actions.push(Action::InsertImage {
        page,
        rect,
        fit: pdfcer_import::image_author::ImageFit::Contain,
        image: std::sync::Arc::new(pdfcer_gui_base::picture::Picture::Raster(image)),
    });
}

/// `markup.paste_image_stamp`: the clipboard's picture as a stamp at the
/// pointer, or at the view centre when the pointer is off the page.
pub fn paste_stamp(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    actions: &mut Vec<Action>,
) {
    let (image, format) = match read() {
        Incoming::Image { image, format } => (image, format),
        Incoming::Pdf { bytes, size_pt } => {
            return drawing(status, caps, ctx, id, (&bytes, size_pt), true, actions);
        }
        Incoming::Vector { picture, format } => {
            return vector(status, caps, ctx, id, (*picture, format), true, actions);
        }
        Incoming::Unreadable(why) => return decline("unreadable", OsPasteRefusal::Unreadable(why)),
        Incoming::Text(_) | Incoming::Nothing => {
            return decline("no-picture", OsPasteRefusal::NoPicture);
        }
    };
    if !caps.author_markup {
        return refuse(id, ModeRefusal::PastePicture);
    }
    let Some((page, at, crop)) = target(status, ctx) else {
        return;
    };
    let rect = clippaste::rect_at(at, image.natural_size_pt(), crop);
    stamp(page, rect, *image, format, actions);
}

/// `image` as a `/Stamp` comment filling `rect` on `page`.
fn stamp(page: usize, rect: Rect, image: ImportedImage, format: &str, actions: &mut Vec<Action>) {
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    pasted(&format!("kind=image format={format} as=stamp"), page, rect);
    actions.push(Action::StampPicture {
        page,
        rect,
        image: std::sync::Arc::new(pdfcer_gui_base::picture::Picture::Raster(image)),
    });
}

/// The selected field and placement, when the selection is a push button.
fn selected_push_button(status: &Status) -> Option<(String, usize)> {
    let Status::Open(doc) = status else {
        return None;
    };
    let selected = doc.selected_field.as_ref()?;
    let form = pdfcer_forms::forms::parse_acroform(&doc.session.view())?;
    form.fields
        .iter()
        .find(|f| f.fully_qualified_name == selected.field)
        .filter(|f| pdfcer_gui_fieldprops::buttonicon::is_push_button(f))
        .map(|_| (selected.field.clone(), selected.widget))
}

/// The picture as the selected push button's icon, the edit Properties'
/// *Choose picture…* makes.
fn button_icon(
    field: String,
    widget: usize,
    image: &ImportedImage,
    format: &str,
    actions: &mut Vec<Action>,
) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!("clip-pasted source=os kind=image format={format} as=button-icon field={field}")
    });
    actions.push(
        pdfcer_gui_base::fieldaction::FieldAction::EditWidget {
            field,
            widget,
            edit: pdfcer_forms::verbs::widget_edit_types::WidgetEdit::new().with_button_icon(image),
            touched: pdfcer_gui_fieldprops::text::panels::buttonicon::touched_icon(),
        }
        .into(),
    );
}

/// A drawing its own size, centred on the pointer or the view: drawn into
/// the page's content where the mode edits content and `as_stamp` is false,
/// else as a stamp.
fn drawing(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    (bytes, size_pt): (&[u8], (f64, f64)),
    as_stamp: bool,
    actions: &mut Vec<Action>,
) {
    let as_content = caps.edit_content && !as_stamp;
    if !as_content && !caps.author_markup {
        return refuse(id, ModeRefusal::PasteDrawing);
    }
    let Some((page, at, crop)) = target(status, ctx) else {
        return;
    };
    let rect = clippaste::rect_at(at, size_pt, crop);
    // ui-text-exempt: a file name, never displayed
    let name = format!("pasted-drawing-{}.pdf", clippaste::sequence());
    let file = match clippaste::page::scratch(&name, bytes) {
        Ok(file) => file,
        Err(why) => return decline("unplaceable", OsPasteRefusal::Unplaceable(why)),
    };
    if as_content {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        pasted("kind=pdf as=content", page, rect);
        actions.push(Action::Vector(
            pdfcer_gui_base::subactions::VectorAction::PlacePageContent {
                page,
                rect,
                file,
                source_page: 0,
            },
        ));
        return;
    }
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    pasted("kind=pdf as=stamp", page, rect);
    let label = pdfcer_gui_clipboard::text::ospaste::pasted_drawing();
    actions.push(stamp_action(page, rect, file, label));
}

/// Page 1 of the PDF at `file` as a custom stamp named `label` filling `rect`.
fn stamp_action(page: usize, rect: Rect, file: std::path::PathBuf, label: &str) -> Action {
    Action::CommitTextAnnot {
        page,
        kind: pdfcer_gui_base::wordmarkup::TextAnnotKind::Stamp,
        rect,
        text: String::new(),
        stamp: pdfcer_gui_base::wordmarkup::DEFAULT_STAMP,
        stamp_size: pdfcer_gui_base::wordmarkup::DEFAULT_STAMP_SIZE,
        icon: pdfcer_gui_base::wordmarkup::DEFAULT_STICKY_ICON,
        callout: None,
        custom: Some(pdfcer_gui_base::stamps::library::CustomStamp {
            label: label.to_owned(),
            category: String::new(),
            file,
            page_index: 0,
            dynamic: false,
        }),
    }
}

/// Text as page text where content can change, else as a text-box comment.
fn words(
    status: &Status,
    caps: Capabilities,
    ctx: &egui::Context,
    id: &str,
    text: &str,
    actions: &mut Vec<Action>,
) {
    if !caps.edit_content && !caps.author_markup {
        return refuse(id, ModeRefusal::PasteText);
    }
    let Some((page, at, crop)) = target(status, ctx) else {
        return;
    };
    let text = textbox::normalise(text);
    if caps.edit_content {
        let rect = textbox::content_box(at, crop);
        // ui-text-exempt: diagnostic trace fields, never displayed
        pasted("kind=text as=content", page, rect);
        actions.push(Action::CommitAddText {
            page,
            origin: (rect.llx, rect.lly),
            text,
            pen: pdfcer_gui_textedit::pen::read(ctx),
            wrap: Some((rect.llx, rect.lly, rect.urx, rect.ury)),
        });
        return;
    }
    let size = pdfcer_gui_base::wordmarkup::TEXT_SIZE_PT;
    let rect = textbox::comment_box(at, &text, size, crop);
    // ui-text-exempt: diagnostic trace fields, never displayed
    pasted("kind=text as=comment", page, rect);
    actions.push(Action::CommitTextAnnot {
        page,
        kind: pdfcer_gui_base::wordmarkup::TextAnnotKind::TextBox,
        rect,
        text,
        stamp: pdfcer_forms::annot_author::StampName::default(),
        stamp_size: pdfcer_gui_base::wordmarkup::DEFAULT_STAMP_SIZE,
        icon: pdfcer_forms::annot_author::StickyIcon::default(),
        callout: None,
        custom: None,
    });
}

fn pasted(what: &str, page: usize, rect: Rect) {
    pdfcer_gui_base::diag::trace(|| {
        // ui-text-exempt: diagnostic trace, never displayed in the UI
        format!(
            "clip-pasted source=os {what} page={page} llx={:.2} lly={:.2} urx={:.2} ury={:.2}",
            rect.llx, rect.lly, rect.urx, rect.ury
        )
    });
}

fn refuse(id: &str, why: ModeRefusal) {
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    pdfcer_gui_base::diag::trace(|| {
        format!("command-declined id={id} reason=mode-cannot-paste-here")
    });
    pdfcer_gui_decline::record_mode_refusal(why);
}

fn decline(kind: &str, why: OsPasteRefusal) {
    // ui-text-exempt: diagnostic trace, never displayed in the UI
    pdfcer_gui_base::diag::trace(|| format!("clip-paste-declined source=os kind={kind}"));
    pdfcer_gui_decline::record_os_paste(why);
}

/// The clipboard a unit test sees in place of the OS one.
#[cfg(any(test, feature = "test-hooks"))]
pub mod tests_fake {
    use super::Incoming;
    use std::cell::RefCell;

    thread_local!(static FAKE: RefCell<Option<Incoming>> = const { RefCell::new(None) });

    /// Make the next read return `incoming`.
    pub fn set(incoming: Incoming) {
        FAKE.with(|f| *f.borrow_mut() = Some(incoming));
    }

    pub(super) fn take() -> Incoming {
        FAKE.with(|f| f.borrow_mut().take())
            .unwrap_or(Incoming::Nothing)
    }
}
