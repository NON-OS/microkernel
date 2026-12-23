// NONOS Operating System (AGPL-3.0-or-later)
//! A width or height bound includes its own value: a page at exactly
//! max-width or min-width is inside the block, as in every other browser.

use crate::browser::css::color::media_query_matches;

#[test]
fn a_bound_holds_at_its_own_value() {
    assert!(media_query_matches("(max-width: 768px)", 768, 720));
    assert!(media_query_matches("(min-width: 768px)", 768, 720));
    assert!(media_query_matches("(max-height: 720px)", 1280, 720));
    assert!(media_query_matches("(min-height: 720px)", 1280, 720));
    assert!(!media_query_matches("(max-width: 768px)", 769, 720));
    assert!(!media_query_matches("(min-width: 768px)", 767, 720));
    assert!(!media_query_matches("(max-height: 720px)", 1280, 721));
    assert!(!media_query_matches("(min-height: 720px)", 1280, 719));
}

#[test]
fn a_range_bound_holds_at_its_own_value() {
    assert!(media_query_matches("(width <= 768px)", 768, 720));
    assert!(media_query_matches("(width >= 768px)", 768, 720));
    assert!(!media_query_matches("(width < 768px)", 768, 720));
    assert!(!media_query_matches("(width > 768px)", 768, 720));
}
