mod common;
use common::*;
use pdfcer_align::*;

#[test]
fn spatial_example() {
    let items = [
        item(50.0, 2.0, 60.0, 12.0),
        item(0.0, 0.0, 10.0, 10.0),
        item(0.0, 30.0, 10.0, 40.0),
    ];
    assert_eq!(spatial_order(&items, Fill::ByRow), [1, 0, 2]);
    assert_eq!(spatial_order(&items, Fill::ByColumn), [1, 2, 0]);
}

#[test]
fn a_row_need_not_be_contiguous() {
    // The tall item reaches the seed's row although a short one with a higher centre does not.
    let items = [
        item(0.0, 0.0, 4.0, 4.0),
        item(0.0, 4.0, 4.0, 8.0),
        item(10.0, -20.0, 20.0, 34.0),
    ];
    assert_eq!(spatial_order(&items, Fill::ByRow), [0, 2, 1]);
}

#[test]
fn spatial_is_a_permutation_with_invalid_last() {
    for items in awkward() {
        for fill in [Fill::ByRow, Fill::ByColumn] {
            let order = spatial_order(&items, fill);
            let mut sorted = order.clone();
            sorted.sort_unstable();
            assert!(sorted.into_iter().eq(0..items.len()));
            let valid = ordered(&items, Order::Spatial, fill).unwrap();
            let (head, tail) = order.split_at(valid.len());
            assert_eq!(valid, head);
            assert!(head.iter().all(|&i| items[i].rect.is_valid()));
            assert!(tail.iter().all(|&i| !items[i].rect.is_valid()));
            assert!(tail.is_sorted());
        }
    }
}

#[test]
fn stacking() {
    let mut items = vec![item(0.0, 0.0, 1.0, 1.0); 4];
    items[1].rect.x0 = f64::NAN;
    let by = |z: &[i64]| ordered(&items, Order::Stacking(z), Fill::ByRow);
    assert_eq!(by(&[5, 0, 5, -1]), Some(vec![3, 0, 2]));
    assert_eq!(by(&[1, 2]), None);
    let selection = ordered(&items, Order::Selection, Fill::ByRow);
    assert_eq!(selection, Some(vec![0, 2, 3]));
}
