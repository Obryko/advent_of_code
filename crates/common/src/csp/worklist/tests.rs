use super::*;
use crate::geometry::Point;
use std::fmt::Debug;

fn verify_worklist<T>(mut worklist: impl Worklist<T>, a: T, b: T, c: T)
where
    T: Copy + PartialEq + Debug,
{
    assert!(worklist.is_empty());

    assert!(worklist.push_back(b));
    assert!(worklist.push_back(c));
    assert!(worklist.push_front(a));

    assert!(!worklist.push_front(a));
    assert!(!worklist.push_back(b));

    assert_eq!(worklist.len(), 3);

    assert!(worklist.contains(&a));
    assert!(worklist.contains(&b));
    assert!(worklist.contains(&c));

    assert_eq!(worklist.pop_front(), Some(a));
    assert!(!worklist.contains(&a));

    assert!(worklist.push_back(a));

    assert_eq!(worklist.pop_front(), Some(b));
    assert_eq!(worklist.pop_front(), Some(c));
    assert_eq!(worklist.pop_front(), Some(a));

    assert_eq!(worklist.pop_front(), None);
    assert!(worklist.is_empty());
}

#[test]
fn hash_worklist_should_follow_contract() {
    verify_worklist(HashWorklist::new(), 0, 1, 2);
}

#[test]
fn indexed_worklist_should_follow_contract() {
    verify_worklist(IndexedWorklist::new(3), 0, 1, 2);
}

#[test]
fn grid_worklist_should_follow_contract() {
    verify_worklist(
        GridWorklist::new(3, 3),
        Point::new(0, 0),
        Point::new(1, 1),
        Point::new(2, 2),
    );
}

#[test]
fn grid_should_preserve_rectangular_coordinates() {
    let mut worklist = GridWorklist::new(10, 3);

    let point = Point::new(9, 2);

    worklist.push_back(point);

    assert_eq!(worklist.pop_front(), Some(point));
}

#[test]
fn grid_should_reject_outside_coordinates() {
    let worklist = GridWorklist::new(3, 3);

    assert!(!worklist.contains(&Point::new(-1, 0)));
    assert!(!worklist.contains(&Point::new(3, 0)));
    assert!(!worklist.contains(&Point::new(0, 3)));
}

#[test]
fn indexed_should_reject_unknown_index() {
    let worklist = IndexedWorklist::new(3);

    assert!(!worklist.contains(&3));
}

#[test]
#[should_panic]
fn indexed_should_panic_when_pushing_invalid_index() {
    let mut worklist = IndexedWorklist::new(3);

    worklist.push_back(3);
}

#[test]
fn empty_grid_should_be_supported() {
    let mut worklist = GridWorklist::new(0, 0);

    assert!(worklist.is_empty());
    assert_eq!(worklist.pop_front(), None);
}
