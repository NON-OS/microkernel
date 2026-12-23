// NONOS Operating System (AGPL-3.0-or-later)
//! A scroll offset carried to a new scale keeps its place in CSS px, and is
//! held to the page as laid out now.

use crate::browser::omnibox::rescale;

#[test]
fn a_new_scale_carries_the_offset() {
    assert_eq!(rescale(100, 4, 8, 10_000, 500), 200);
    assert_eq!(rescale(200, 8, 4, 10_000, 500), 100);
}

#[test]
fn a_shorter_page_holds_the_offset_to_its_end() {
    assert_eq!(rescale(5000, 4, 4, 1000, 500), 500);
    assert_eq!(rescale(5000, 4, 8, 1000, 500), 500);
    assert_eq!(rescale(300, 4, 4, 1000, 500), 300);
}
