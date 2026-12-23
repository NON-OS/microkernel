// NONOS Operating System (AGPL-3.0-or-later)
//! The matchMedia of a script is judged by the stylesheet @media parser at
//! the document viewport (qjs_bridge/media.rs), so a page breakpoints
//! answer as its CSS does rather than false to everything.

use crate::browser::css::color::media_query_matches;

#[test]
fn breakpoints_follow_the_viewport() {
    assert!(media_query_matches("(min-width: 768px)", 1280, 720));
    assert!(!media_query_matches("(min-width: 768px)", 600, 720));
    assert!(media_query_matches("(max-width: 767px)", 600, 720));
    assert!(!media_query_matches("(max-width: 767px)", 1280, 720));
    assert!(media_query_matches("screen and (min-width: 1024px)", 1280, 720));
    assert!(!media_query_matches("print", 1280, 720), "the page is on a screen");
    assert!(media_query_matches("", 1280, 720), "an empty list matches");
}

/// A page asks whether the person turned motion off; the answer is the
/// setting this process follows (nonos_toolkit::animation), not a constant.
#[test]
fn reduced_motion_follows_the_motion_setting() {
    use nonos_toolkit::animation::set_enabled;
    set_enabled(false);
    let off = (
        media_query_matches("(prefers-reduced-motion: reduce)", 1280, 720),
        media_query_matches("(prefers-reduced-motion: no-preference)", 1280, 720),
        media_query_matches("(prefers-reduced-motion)", 1280, 720),
    );
    set_enabled(true);
    let on = (
        media_query_matches("(prefers-reduced-motion: reduce)", 1280, 720),
        media_query_matches("(prefers-reduced-motion: no-preference)", 1280, 720),
        media_query_matches("(prefers-reduced-motion)", 1280, 720),
    );
    assert_eq!(off, (true, false, true), "motion off");
    assert_eq!(on, (false, true, false), "motion on");
}

#[cfg(test)]
#[path = "media_bounds_tests.rs"]
mod bounds;
