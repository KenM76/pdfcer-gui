//! The parts of a placed drawing a move leaves to the drawing: a part whose
//! own drawing is selected too rides with it, and parts of different
//! drawings are grouped so each drawing gets one engine verb.

use pdfcer_vector::PageObjects;

/// `leaves` without those inside one of the selected page `objects` (moving
/// the drawing moves them already), and how many were dropped.
#[must_use]
pub fn uncarried(
    objects: &PageObjects,
    page_objects: &[usize],
    leaves: Vec<usize>,
) -> (Vec<usize>, usize) {
    let total = leaves.len();
    let kept: Vec<usize> = leaves
        .into_iter()
        .filter(|&i| {
            objects
                .leaves
                .get(i)
                .is_none_or(|leaf| !page_objects.contains(&leaf.paint_order))
        })
        .collect();
    let carried = total - kept.len();
    (kept, carried)
}

/// `items` grouped by the placed drawing the leaf `leaf` names is directly
/// inside, in first-seen order: the engine moves the parts of one drawing per
/// call.
#[must_use]
pub fn by_drawing<T>(
    objects: &PageObjects,
    items: Vec<T>,
    leaf: impl Fn(&T) -> usize,
) -> Vec<Vec<T>> {
    let mut keys = Vec::new();
    let mut groups: Vec<Vec<T>> = Vec::new();
    for m in items {
        let key = objects
            .leaves
            .get(leaf(&m))
            .map(|l| (l.paint_order, l.containment.clone()));
        if let Some(at) = keys.iter().position(|k| *k == key) {
            groups[at].push(m);
        } else {
            keys.push(key);
            groups.push(vec![m]);
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdfcer_vector::Matrix;

    /// `fixtures/parts-beside-objects.pdf`: a page rectangle, drawing Fm0
    /// holding two parts, drawing Fm1 holding one.
    fn fixture() -> PageObjects {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/parts-beside-objects.pdf");
        let doc = pdfcer_model::document::Document::load(&path).expect("the fixture loads");
        let pages = pdfcer_model::page_tree::pages(&doc).expect("a page tree");
        pdfcer_vector::decompose_page(&doc.view(), &pages[0], Matrix::IDENTITY)
            .expect("the page decomposes")
    }

    #[test]
    fn a_part_whose_drawing_is_selected_is_carried() {
        let objects = fixture();
        assert_eq!(objects.leaves.len(), 3);
        let drawing = objects.leaves[0].paint_order;
        let inside: Vec<usize> = (0..3)
            .filter(|&i| objects.leaves[i].paint_order == drawing)
            .collect();
        let (kept, carried) = uncarried(&objects, &[drawing], vec![0, 1, 2]);
        assert_eq!(carried, inside.len());
        assert!(kept.iter().all(|i| !inside.contains(i)), "{kept:?}");
        assert_eq!(kept.len(), 3 - inside.len());
    }

    #[test]
    fn parts_of_two_drawings_are_two_groups_in_first_seen_order() {
        let objects = fixture();
        let moves: Vec<(usize, f64, f64)> = (0..3).rev().map(|i| (i, 1.0, 0.0)).collect();
        let groups = by_drawing(&objects, moves, |m| m.0);
        assert_eq!(groups.len(), 2, "{groups:?}");
        assert_eq!(groups[0][0].0, 2, "the first-seen part leads");
        for group in &groups {
            let first = &objects.leaves[group[0].0];
            assert!(group.iter().all(|m| {
                let leaf = &objects.leaves[m.0];
                leaf.paint_order == first.paint_order && leaf.containment == first.containment
            }));
        }
    }
}
