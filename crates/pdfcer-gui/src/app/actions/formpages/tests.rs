//! A box printed on every page keeps one value per page through a save.
//!
//! `fills_each_page_number_box_of_a_dd_214_and_keeps_them_through_a_reopen`
//! is the acceptance check the engine asked for (X016 item 1): US DD Form 214
//! has a "Page __" box on each of its pages. The form cannot be a fixture
//! (it is not rights-cleared for the repository), so the test reads it from
//! the path in `PDFCER_DD214` and passes without asserting when that is unset
//! or names no file, saying so on stderr. The synthetic twin,
//! `fixtures/page-number-xfa.pdf`, runs always.

use std::path::{Path, PathBuf};

use pdfcer_gui_base::formpreview::ReadingChoices;

use super::fill;
use crate::app::state::OpenDoc;
use crate::dialogs::xfa_preview::{Choices, lay_out};

/// The variable naming a local copy of `dd0214.pdf`.
const DD214: &str = "PDFCER_DD214";

/// One page-number box as laid: its template path and its page instance.
struct PageBox {
    path: Vec<usize>,
    instance: usize,
}

fn open_at(path: &Path) -> OpenDoc {
    let doc = pdfcer_core::document::Document::load(path).expect("the document loads");
    let pages = pdfcer_core::page_tree::pages(&doc).expect("a page tree");
    OpenDoc::new(
        path.to_path_buf(),
        pdfcer_core::edit::EditSession::new(doc),
        pages,
    )
}

/// The laid pages, each with the value every page-background item takes.
fn laid(doc: &OpenDoc) -> pdfcer_core::xfa::XfaLayout {
    let env = crate::app::settings::SettingsExt::render_options(&doc.settings).fonts;
    let fonts = pdfcer_render::font::xfa_fonts(&env);
    let (_, layout) = lay_out(
        &doc.session.view(),
        &fonts,
        Choices(ReadingChoices::default()),
    )
    .expect("the form lays out");
    layout
}

/// The first visible field on each laid page that sits under that page's
/// page area and whose name mentions "page", in page order.
fn page_boxes(layout: &pdfcer_core::xfa::XfaLayout) -> Vec<PageBox> {
    layout
        .pages
        .iter()
        .filter_map(|page| {
            page.items
                .iter()
                .find(|i| {
                    i.kind == pdfcer_core::xfa::ContainerKind::Field
                        && i.visible
                        && i.path.starts_with(&page.page_area)
                        && i.name
                            .as_deref()
                            .is_some_and(|n| n.to_lowercase().contains("page"))
                })
                .map(|i| PageBox {
                    path: i.path.clone(),
                    instance: page.instance,
                })
        })
        .collect()
}

/// What each box reads in `layout`, by its own page.
fn read_back(layout: &pdfcer_core::xfa::XfaLayout, boxes: &[PageBox]) -> Vec<String> {
    boxes
        .iter()
        .map(|b| {
            layout
                .pages
                .iter()
                .flat_map(|p| &p.values)
                .find(|v| v.path == b.path && v.instance == b.instance)
                .map(|v| v.value.clone())
                .unwrap_or_default()
        })
        .collect()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pdfcer-gui-formpages-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the temporary directory is creatable");
    dir.join(name)
}

/// Type 1, 2, … into the boxes through the preview's fill, save through the
/// save funnel, reopen, and return what the boxes read and how many there were.
fn fill_save_reopen(source: &Path, wanted: usize) -> (Vec<String>, Vec<String>) {
    let mut doc = open_at(source);
    let boxes = page_boxes(&laid(&doc));
    assert!(
        boxes.len() >= wanted,
        "★ {} laid {} page-number box(es); {wanted} expected",
        source.display(),
        boxes.len()
    );
    let typed: Vec<String> = (1..=boxes.len()).map(|n| n.to_string()).collect();
    for (b, value) in boxes.iter().zip(&typed) {
        fill(
            &mut doc,
            &b.path,
            Some(b.instance),
            value,
            None,
            ReadingChoices::default(),
        );
    }
    let target = scratch(&format!(
        "{}.filled.pdf",
        source.file_stem().unwrap_or_default().to_string_lossy()
    ));
    crate::app::save::carry_copy(&doc, &target).expect("the filled form saves");
    let reopened = open_at(&target);
    let read = read_back(&laid(&reopened), &boxes);
    let _ = std::fs::remove_file(&target);
    (typed, read)
}

/// **The synthetic page-number form: three boxes, three values.**
#[test]
fn fills_each_page_number_box_of_a_laid_page_area_and_keeps_them_through_a_reopen() {
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/page-number-xfa.pdf");
    let (typed, read) = fill_save_reopen(&source, 3);
    assert_eq!(
        read, typed,
        "★ each page's box must keep the value typed on that page, not one value for all"
    );
}

/// **DD 214: the four "Page __" boxes read 1 2 3 4 after a save and reopen.**
#[test]
fn fills_each_page_number_box_of_a_dd_214_and_keeps_them_through_a_reopen() {
    let Some(source) = std::env::var_os(DD214)
        .map(PathBuf::from)
        .filter(|p| p.is_file())
    else {
        eprintln!("{DD214} names no file: the DD 214 acceptance check did not run");
        return;
    };
    let (typed, read) = fill_save_reopen(&source, 4);
    assert_eq!(
        read, typed,
        "★ the DD 214's page boxes must read 1 2 3 4 after a save and reopen"
    );
}
