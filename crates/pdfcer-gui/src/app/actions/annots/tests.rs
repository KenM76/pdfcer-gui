//! The annotation verbs driven through the app's own host: the funnel, the
//! undo stack and the canvas's selection candidates.

//! `OPERATOR_REQUESTS.md` O161: a redaction mark selected on the canvas
//! and deleted leaves through `delete_redaction_mark`, the same verb the
//! Redact panel's Remove uses.

use super::*;
use crate::app::state::open_local_fixture;
use pdfcer_annot::annot::page_annotations;
use pdfcer_fonts::vartext::Quadding;
use pdfcer_forms::annot_author::{Quad, RedactSpec};
use pdfcer_gui_base::annotflagswitch::FlagSwitch;
use pdfcer_model::object::ObjId;
use pdfcer_model::page_tree::Rect;

fn marks_on_page_0(doc: &OpenDoc) -> Vec<ObjId> {
    page_annotations(&doc.session.graph(), doc.pages[0].id)
        .into_iter()
        .filter(|a| a.subtype.as_slice() == b"Redact")
        .filter_map(|a| a.id)
        .collect()
}

/// The general `delete_annotation` refuses a `/Redact` by name, so
/// routing this through it would leave the mark on the page with no
/// sentence.
#[test]
fn deleting_a_selected_redaction_mark_unmarks_it() {
    let mut doc = open_local_fixture("four-pages.pdf");
    let spec = RedactSpec {
        quads: vec![Quad::from_rect(Rect {
            llx: 100.0,
            lly: 100.0,
            urx: 200.0,
            ury: 120.0,
        })],
        fill: None,
        overlay_text: None,
        quadding: Quadding::Left,
    };
    super::super::apply::vector_edit(&mut doc, "mark", 0, 1, |session| {
        session
            .redaction_mut()
            .add_redaction(0, &spec)
            .map(|_| Vec::new())
    });
    let marks = marks_on_page_0(&doc);
    assert_eq!(marks.len(), 1);
    // And the mark is something the canvas will SELECT — the whole route
    // is click-the-mark, press Delete, and the first half is the one a
    // verb-level test cannot see.
    {
        let view = doc.session.view();
        let candidates = pdfcer_gui_canvas::selection::annot::selectable_on(
            &view,
            &doc.pages[0],
            0,
            &std::collections::BTreeSet::new(),
            &std::collections::BTreeMap::new(),
            &std::collections::BTreeSet::new(),
        );
        assert!(
            candidates
                .iter()
                .any(|c| c.target.id == marks[0] && c.target.subtype == "Redact"),
            "a redaction mark must be a selection candidate on the canvas: {candidates:?}"
        );
    }
    pdfcer_gui_annots::delete(&mut annot_doc(&mut doc), 0, marks[0]);
    assert!(
        marks_on_page_0(&doc).is_empty(),
        "Delete on a selected mark must take the mark off"
    );
    assert!(doc.session.history().can_undo(), "and it is one undo step");
}

fn set_flag(doc: &mut OpenDoc, id: ObjId, switch: FlagSwitch, on: bool) {
    apply_action(
        doc,
        AnnotAction::SetFlag {
            page: 0,
            id,
            switch,
            on,
        },
        "",
    );
}

fn selectable(doc: &OpenDoc, id: ObjId) -> bool {
    let view = doc.session.view();
    pdfcer_gui_canvas::selection::annot::selectable_on(
        &view,
        &doc.pages[0],
        0,
        &std::collections::BTreeSet::new(),
        &std::collections::BTreeMap::new(),
        &std::collections::BTreeSet::new(),
    )
    .iter()
    .any(|c| c.target.id == id)
}

fn word(doc: &OpenDoc, id: ObjId) -> u32 {
    page_annotations(&doc.session.graph(), doc.pages[0].id)
        .into_iter()
        .find(|a| a.id == Some(id))
        .map(|a| a.flags.0)
        .expect("the mark is on the page")
}

/// Off screen takes the mark out of the canvas's reach, on screen brings
/// it back, and Locked is written — through the shell's own apply path.
#[test]
fn the_switches_reach_the_file_and_the_canvas() {
    use pdfcer_annot::annot::AnnotFlags;
    let mut doc = open_local_fixture("four-pages.pdf");
    let spec = RedactSpec {
        quads: vec![Quad::from_rect(Rect {
            llx: 100.0,
            lly: 100.0,
            urx: 200.0,
            ury: 120.0,
        })],
        fill: None,
        overlay_text: None,
        quadding: Quadding::Left,
    };
    super::super::apply::vector_edit(&mut doc, "mark", 0, 1, |session| {
        session
            .redaction_mut()
            .add_redaction(0, &spec)
            .map(|_| Vec::new())
    });
    let id = page_annotations(&doc.session.graph(), doc.pages[0].id)
        .into_iter()
        .find_map(|a| a.id)
        .expect("a mark");
    assert!(selectable(&doc, id));
    set_flag(&mut doc, id, FlagSwitch::OnScreen, false);
    assert_ne!(word(&doc, id) & AnnotFlags::NO_VIEW, 0);
    assert!(!selectable(&doc, id), "a hidden mark cannot be clicked");
    set_flag(&mut doc, id, FlagSwitch::OnScreen, true);
    assert!(selectable(&doc, id), "Show on screen brings it back");
    set_flag(&mut doc, id, FlagSwitch::Locked, true);
    assert_ne!(word(&doc, id) & AnnotFlags::LOCKED, 0);
}

/// `Action::Link` through the application's own funnel.
mod links {
    use super::super::LINKS;
    use crate::app::state::{OpenDoc, open_local_fixture};
    use pdfcer_annot::annot::page_annotations;
    use pdfcer_annot::outline::DestView;
    use pdfcer_core::edit::{LinkBorder, LinkTarget};
    use pdfcer_forms::annot_author::Color;
    use pdfcer_gui_annots::links::apply;
    use pdfcer_gui_base::linkaction::LinkAction;
    use pdfcer_model::object::ObjId;
    use pdfcer_model::page_tree::Rect;

    fn links_on_page_0(doc: &OpenDoc) -> Vec<ObjId> {
        page_annotations(&doc.session.graph(), doc.pages[0].id)
            .into_iter()
            .filter(|a| a.subtype.as_slice() == b"Link")
            .filter_map(|a| a.id)
            .collect()
    }

    /// The whole round: add, read back, re-point, re-border, all through
    /// the funnel and the reader the Properties section uses.
    #[test]
    fn a_link_is_added_read_back_retargeted_and_reframed() {
        let mut doc = open_local_fixture("four-pages.pdf");
        let rect = Rect {
            llx: 100.0,
            lly: 100.0,
            urx: 200.0,
            ury: 120.0,
        };
        apply(
            LINKS,
            &mut doc,
            LinkAction::Add {
                page: 0,
                rect,
                target: LinkTarget::Page {
                    page_index: 2,
                    view: DestView::Fit,
                },
                border: None,
            },
        );
        let links = links_on_page_0(&doc);
        assert_eq!(links.len(), 1, "one link added");
        let id = links[0];
        let read = doc.session.links().link(id).expect("a link");
        assert_eq!(
            read.target,
            Some(LinkTarget::Page {
                page_index: 2,
                view: DestView::Fit
            })
        );
        assert_eq!(read.border, None, "no border is /Border [0 0 0]");

        apply(
            LINKS,
            &mut doc,
            LinkAction::SetTarget {
                id,
                target: LinkTarget::Uri("https://example.com".to_owned()),
            },
        );
        apply(
            LINKS,
            &mut doc,
            LinkAction::SetBorder {
                id,
                border: Some(LinkBorder::new(2.0, Color::Rgb(1.0, 0.0, 0.0))),
            },
        );
        let read = doc.session.links().link(id).expect("a link");
        assert_eq!(
            read.target,
            Some(LinkTarget::Uri("https://example.com".to_owned()))
        );
        let border = read.border.expect("a visible border");
        assert!((border.width - 2.0).abs() < 1e-9);
        assert_eq!(border.color, Color::Rgb(1.0, 0.0, 0.0));
        assert!(border.dash.is_none());
    }
}
