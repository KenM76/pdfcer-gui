//! When each control can be used. `Err` is the tooltip saying why not.

use pdfcer_align::Reference;

use crate::model::{PanelForm, PanelView, RingSource};
use crate::text;

/// Whether a control is usable.
pub(crate) type Rule = Result<(), &'static str>;

fn need(ok: bool, reason: &'static str) -> Rule {
    if ok { Ok(()) } else { Err(reason) }
}

/// At least two objects.
pub(crate) fn two(view: &PanelView, _: &PanelForm) -> Rule {
    need(view.selected >= 2, text::NEED_TWO)
}

/// Whether a "Match to" choice exists in this document.
pub(crate) fn reference(view: &PanelView, r: Reference) -> Rule {
    match r {
        Reference::Page => need(view.has_page, text::NEED_PAGE),
        Reference::Drawing => need(view.has_drawing, text::NEED_DRAWING),
        _ => Ok(()),
    }
}

/// Edge and centre alignment.
pub(crate) fn align(view: &PanelView, form: &PanelForm) -> Rule {
    reference(view, form.reference)?;
    match form.reference {
        Reference::Page | Reference::Drawing => need(view.selected >= 1, text::NEED_ONE),
        _ => two(view, form),
    }
}

/// Placing beside the match.
pub(crate) fn beside(view: &PanelView, form: &PanelForm) -> Rule {
    two(view, form)?;
    need(form.reference.is_item(), text::NEED_MATCH_OBJECT)
}

/// Moving as one piece.
pub(crate) fn as_group(view: &PanelView, form: &PanelForm) -> Rule {
    need(
        form.reference != Reference::Selection,
        text::NEED_OTHER_MATCH,
    )?;
    align(view, form)
}

/// Lining up text.
pub(crate) fn align_text(view: &PanelView, _: &PanelForm) -> Rule {
    need(view.text_selected >= 1, text::NEED_TEXT)?;
    need(view.text_selected >= 2, text::NEED_TWO_TEXTS)
}

/// Even steps between edges or centres.
pub(crate) fn steps(view: &PanelView, _: &PanelForm) -> Rule {
    need(view.selected >= 3, text::NEED_THREE)
}

/// Equal gaps.
pub(crate) fn gaps(view: &PanelView, form: &PanelForm) -> Rule {
    if form.use_fixed_gap {
        two(view, form)
    } else {
        steps(view, form)
    }
}

/// Even steps between texts.
pub(crate) fn space_text(view: &PanelView, _: &PanelForm) -> Rule {
    need(view.text_selected >= 1, text::NEED_TEXT)?;
    need(view.text_selected >= 3, text::NEED_THREE_TEXTS)
}

/// Shuffling.
pub(crate) fn shuffle(view: &PanelView, form: &PanelForm) -> Rule {
    two(view, form)?;
    need(form.scatter_x || form.scatter_y, text::NEED_DIRECTION)
}

/// Making a ring.
pub(crate) fn ring(view: &PanelView, form: &PanelForm) -> Rule {
    match form.ring.source {
        RingSource::Numbers => {
            need(view.selected >= 1, text::NEED_ONE)?;
            need(form.ring.rx > 0.0 || form.ring.ry > 0.0, text::NEED_SIZE)
        }
        RingSource::SelectedEllipse => need(
            view.selected_ellipses == 1 && view.selected >= 2,
            text::NEED_ELLIPSE,
        ),
    }
}

/// Turning objects to follow the ring.
pub(crate) fn follow(view: &PanelView, _: &PanelForm) -> Rule {
    need(view.can_turn, text::CANNOT_TURN)
}

/// Lining up points.
pub(crate) fn line_up_points(view: &PanelView, _: &PanelForm) -> Rule {
    need(view.points_selected >= 2, text::NEED_TWO_POINTS)
}

/// Spacing out points.
pub(crate) fn space_points(view: &PanelView, _: &PanelForm) -> Rule {
    need(view.points_selected >= 3, text::NEED_THREE_POINTS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(selected: usize) -> PanelView {
        PanelView {
            selected,
            has_page: true,
            ..PanelView::default()
        }
    }

    fn matching(reference: Reference) -> PanelForm {
        PanelForm {
            reference,
            ..PanelForm::default()
        }
    }

    #[test]
    fn align_needs_two_unless_matching_an_area() {
        use Reference::{Drawing, First, Page, Selection};
        assert_eq!(align(&view(1), &matching(Selection)), Err(text::NEED_TWO));
        assert!(align(&view(2), &matching(First)).is_ok());
        assert!(align(&view(1), &matching(Page)).is_ok());
        assert_eq!(align(&view(0), &matching(Page)), Err(text::NEED_ONE));
        assert_eq!(align(&view(5), &matching(Drawing)), Err(text::NEED_DRAWING));
    }

    #[test]
    fn beside_needs_a_match_object() {
        use Reference::{Biggest, First, Page};
        assert_eq!(
            beside(&view(3), &matching(Page)),
            Err(text::NEED_MATCH_OBJECT)
        );
        assert!(beside(&view(2), &matching(Biggest)).is_ok());
        assert_eq!(beside(&view(1), &matching(First)), Err(text::NEED_TWO));
    }

    #[test]
    fn group_needs_something_outside_to_match() {
        assert!(as_group(&view(3), &matching(Reference::Selection)).is_err());
        assert!(as_group(&view(1), &matching(Reference::Page)).is_ok());
        assert!(as_group(&view(1), &matching(Reference::Last)).is_err());
    }

    #[test]
    fn set_gap_needs_two_objects_free_gap_three() {
        let mut form = PanelForm::default();
        assert_eq!(gaps(&view(2), &form), Err(text::NEED_THREE));
        form.use_fixed_gap = true;
        assert!(gaps(&view(2), &form).is_ok());
        assert!(gaps(&view(1), &form).is_err());
    }

    #[test]
    fn text_shuffle_points_and_turning() {
        let mut v = view(3);
        let mut form = PanelForm::default();
        assert_eq!(align_text(&v, &form), Err(text::NEED_TEXT));
        v.text_selected = 2;
        assert!(align_text(&v, &form).is_ok());
        assert_eq!(space_text(&v, &form), Err(text::NEED_THREE_TEXTS));
        assert!(shuffle(&v, &form).is_ok());
        form.scatter_x = false;
        form.scatter_y = false;
        assert_eq!(shuffle(&v, &form), Err(text::NEED_DIRECTION));
        v.points_selected = 2;
        assert!(line_up_points(&v, &form).is_ok());
        assert!(space_points(&v, &form).is_err());
        assert_eq!(follow(&v, &form), Err(text::CANNOT_TURN));
    }

    #[test]
    fn ring_sources() {
        let mut v = view(2);
        let mut form = PanelForm::default();
        assert!(ring(&v, &form).is_ok());
        form.ring.rx = 0.0;
        form.ring.ry = 0.0;
        assert_eq!(ring(&v, &form), Err(text::NEED_SIZE));
        form.ring.source = RingSource::SelectedEllipse;
        assert_eq!(ring(&v, &form), Err(text::NEED_ELLIPSE));
        v.selected_ellipses = 1;
        assert!(ring(&v, &form).is_ok());
        v.selected_ellipses = 2;
        assert!(ring(&v, &form).is_err());
    }
}
